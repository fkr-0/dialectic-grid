import test from "node:test";
import assert from "node:assert/strict";
import { createOpenAICompatibleProvider } from "../../web/analysis.mjs";

const snapshot = { title: "concurrent abort race", rows: 1, columns: 1, revision: 1,
  cells: [{ thesis: "A thesis", antithesis: "A counterpoint", synthesis: "A synthesis" }] };
const localReport = { summary: "offline", totals: {}, cells: [] };
const envelope = (summary) => ({ choices: [{ message: { content: JSON.stringify({ summary }) } }] });
const deferred = () => {
  let resolve, reject;
  const promise = new Promise((yes, no) => { resolve = yes; reject = no; });
  return { promise, resolve, reject };
};
const tick = () => new Promise((resolve) => setImmediate(resolve));

function setup(timeoutMs = 100) {
  const calls = [];
  const provider = createOpenAICompatibleProvider({
    endpoint: "https://invalid.example/v1", model: "offline", timeoutMs,
    fetchImpl(_url, { signal }) {
      const add = signal.addEventListener.bind(signal);
      const remove = signal.removeEventListener.bind(signal);
      const tracked = { adds: 0, removes: 0, active: new Set(), aborts: 0 };
      signal.addEventListener = (type, fn, options) => {
        if (type === "abort") { tracked.adds++; tracked.active.add(fn); }
        return add(type, fn, options);
      };
      signal.removeEventListener = (type, fn, options) => {
        if (type === "abort") { tracked.removes++; tracked.active.delete(fn); }
        return remove(type, fn, options);
      };
      const fetch = deferred();
      const call = { signal, tracked, fetch, detach: null };
      calls.push(call);
      return fetch.promise;
    },
  });
  function listen(call, onAbort = () => {}) {
    const fn = () => { call.tracked.aborts++; onAbort(); };
    call.signal.addEventListener("abort", fn);
    call.detach = () => call.signal.removeEventListener("abort", fn);
  }
  return { calls, listen, analyze: () => provider.analyze({ snapshot, localReport }) };
}

async function observe(promises) {
  const unhandled = [];
  const handler = (error) => unhandled.push(error);
  process.on("unhandledRejection", handler);
  try {
    const settled = await Promise.allSettled(promises);
    await tick();
    assert.deepEqual(unhandled, [], "no unhandled rejection");
    return settled;
  } finally {
    process.off("unhandledRejection", handler);
  }
}

function balance(calls) {
  for (const call of calls) {
    assert.equal(call.tracked.adds, 1, "one synthetic transport subscription");
    assert.equal(call.tracked.removes, 1, "transport detached exactly once");
    assert.equal(call.tracked.active.size, 0);
  }
}

test("four concurrent fetches: settle independently before deadline, late failure isolated", async () => {
  const h = setup(500);
  const promises = Array.from({ length: 4 }, () => h.analyze());
  assert.equal(new Set(h.calls.map((call) => call.signal)).size, 4);
  h.calls.forEach((call) => h.listen(call));
  const body = deferred();
  h.calls[0].fetch.resolve({ ok: true, json: () => body.promise });
  h.calls[1].fetch.reject(Error("fetch-B"));
  h.calls[2].fetch.resolve({ ok: false, status: 503, text: async () => "down-C" });
  h.calls[3].fetch.resolve({ ok: true, json: async () => envelope("D") });
  body.resolve(envelope("A"));
  const result = await observe(promises);
  assert.deepEqual(result.map((x) => x.status), ["fulfilled", "rejected", "rejected", "fulfilled"]);
  assert.deepEqual([result[0].value.summary, result[3].value.summary], ["A", "D"]);
  assert.match(result[1].reason.message, /fetch-B/);
  assert.match(result[2].reason.message, /HTTP 503.*down-C/);
  assert.ok(h.calls.every((call) => !call.signal.aborted));
  h.calls.forEach((call) => call.detach());
  balance(h.calls);
});

test("timeout during JSON body: abort is per-signal; late JSON rejection is handled", async () => {
  const h = setup(15);
  const pending = [deferred(), deferred(), deferred()];
  const requests = Array.from({ length: 3 }, () => h.analyze());
  h.calls.forEach((call, i) => {
    h.listen(call);
    call.fetch.resolve({ ok: true, json: () => pending[i].promise });
  });
  // Body 0 settles before timer; bodies 1 and 2 deliberately remain pending.
  pending[0].resolve(envelope("early"));
  const first = await requests[0];
  assert.equal(first.summary, "early");
  await new Promise((resolve) => setTimeout(resolve, 30));
  assert.equal(h.calls[0].signal.aborted, false);
  assert.equal(h.calls[1].signal.aborted, true);
  assert.equal(h.calls[2].signal.aborted, true);
  assert.equal(h.calls[1].tracked.aborts, 1);
  assert.equal(h.calls[2].tracked.aborts, 1);
  // Abort does not settle injected non-cooperative json(); explicitly settle the test.
  pending[1].reject(new DOMException("late-abort", "AbortError"));
  pending[2].reject(Error("late-json"));
  const outcomes = await observe([requests[1], requests[2]]);
  assert.deepEqual(outcomes.map((x) => x.status), ["rejected", "rejected"]);
  assert.match(outcomes[0].reason.message, /timed out/);
  assert.match(outcomes[1].reason.message, /late-json/);
  h.calls.forEach((call) => call.detach());
  balance(h.calls);
});

test("timeout during HTTP text: late AbortError and independent successful JSON", async () => {
  const h = setup(15);
  const body = deferred();
  const [a, b] = [h.analyze(), h.analyze()];
  h.calls.forEach((call) => h.listen(call));
  h.calls[0].fetch.resolve({ ok: false, status: 400, text: () => body.promise });
  h.calls[1].fetch.resolve({ ok: true, json: async () => envelope("healthy") });
  assert.equal((await b).summary, "healthy");
  await new Promise((resolve) => setTimeout(resolve, 30));
  assert.equal(h.calls[0].signal.aborted, true);
  assert.equal(h.calls[1].signal.aborted, false);
  body.reject(new DOMException("late-text", "AbortError"));
  const [outcome] = await observe([a]);
  // HTTP diagnostic text errors are intentionally swallowed by production code.
  assert.match(outcome.reason.message, /HTTP 400/);
  h.calls.forEach((call) => call.detach());
  balance(h.calls);
});

test("transport abort rejection versus late fetch resolution: distinct semantics", async () => {
  const h = setup(10);
  const requests = [h.analyze(), h.analyze()];
  const outcomes = Promise.allSettled(requests); // attach rejection handlers before timers fire
  const [abortAware, ignoring] = h.calls;
  h.listen(abortAware, () => abortAware.fetch.reject(new DOMException("abort", "AbortError")));
  h.listen(ignoring);
  await new Promise((resolve) => setTimeout(resolve, 25));
  assert.equal(abortAware.signal.aborted, true);
  assert.equal(ignoring.signal.aborted, true);
  // Fetch that ignores abort is not forced to settle; provide late resolution.
  ignoring.fetch.resolve({ ok: true, json: async () => envelope("late-success") });
  const settled = await outcomes;
  await tick();
  assert.match(settled[0].reason.message, /timed out/);
  assert.equal(settled[1].value.summary, "late-success");
  h.calls.forEach((call) => call.detach());
  balance(h.calls);
});
