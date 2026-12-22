import test from "node:test";
import assert from "node:assert/strict";
import { createOpenAICompatibleProvider } from "../../web/analysis.mjs";

// All requests are injected: no network or provider credentials.
const snapshot = { title: "listener oracle", rows: 1, columns: 1, revision: 1,
  cells: [{ thesis: "A thesis", antithesis: "A challenge", synthesis: "A synthesis" }] };
const localReport = { summary: "offline", cells: [{ coordinate: "A1", strength: {}, structure: {}, fallacies: [] }] };
const envelope = { choices: [{ message: { content: '{"summary":"offline"}' } }] };
const defer = () => { let resolve, reject; const promise = new Promise((a, b) => { resolve = a; reject = b; }); return { promise, resolve, reject }; };

function instrument(signal) {
  const add = signal.addEventListener.bind(signal);
  const remove = signal.removeEventListener.bind(signal);
  const counts = { adds: 0, removes: 0, active: new Set(), duplicateAdds: 0, foreignRemoves: 0 };
  signal.addEventListener = (type, handler, options) => {
    if (type === "abort") {
      counts.adds++;
      if (counts.active.has(handler)) counts.duplicateAdds++;
      counts.active.add(handler);
    }
    return add(type, handler, options);
  };
  signal.removeEventListener = (type, handler, options) => {
    if (type === "abort") {
      counts.removes++;
      if (!counts.active.delete(handler)) counts.foreignRemoves++;
    }
    return remove(type, handler, options);
  };
  return counts;
}

function harness(fetchScenario, timeoutMs = 1000) {
  const captured = [];
  const provider = createOpenAICompatibleProvider({
    endpoint: "https://invalid.example/v1", model: "offline",
    timeoutMs,
    fetchImpl: async (_url, options) => {
      const metrics = instrument(options.signal);
      captured.push({ signal: options.signal, metrics });
      return fetchScenario(options.signal, metrics);
    },
  });
  return { captured, analyze: () => provider.analyze({ snapshot, localReport }) };
}

function transportListener(signal, metrics, action) {
  // A synthetic Fetch-layer listener: its lifecycle is intentionally separate
  // from the application, and cannot be ascribed to web/analysis.mjs.
  const handler = () => action?.();
  signal.addEventListener("abort", handler);
  return () => signal.removeEventListener("abort", handler);
}

test("success has no application-owned listeners; synthetic transport cleans up", async () => {
  const h = harness(async (signal, metrics) => {
    const detach = transportListener(signal, metrics);
    detach();
    return { ok: true, json: async () => envelope };
  });
  assert.deepEqual(await h.analyze(), { summary: "offline" });
  assert.deepEqual([h.captured[0].metrics.adds, h.captured[0].metrics.removes, h.captured[0].metrics.active.size], [1, 1, 0]);
});

test("HTTP error and response text rejection leave no application listener", async () => {
  for (const text of [async () => "failure", async () => { throw Error("text failed"); }]) {
    const h = harness(async (signal, metrics) => {
      const detach = transportListener(signal, metrics);
      detach();
      return { ok: false, status: 503, text };
    });
    await assert.rejects(h.analyze(), /HTTP 503/);
    assert.equal(h.captured[0].metrics.active.size, 0);
    assert.equal(h.captured[0].metrics.adds, h.captured[0].metrics.removes);
  }
});

test("JSON rejection and fetch rejection leave no application listener", async () => {
  const cases = [
    async () => ({ ok: true, json: async () => { throw Error("bad JSON"); } }),
    async () => { throw Error("fetch failed"); },
  ];
  for (const scenario of cases) {
    const h = harness(scenario);
    await assert.rejects(h.analyze());
    assert.deepEqual([h.captured[0].metrics.adds, h.captured[0].metrics.removes], [0, 0]);
  }
});

test("timeout before fetch resolves aborts signal but cannot force fetch settlement", async () => {
  const pending = defer();
  const h = harness(async (signal, metrics) => {
    transportListener(signal, metrics, () => pending.reject(new DOMException("aborted", "AbortError")));
    return pending.promise;
  }, 5);
  await assert.rejects(h.analyze(), /timed out/);
  assert.equal(h.captured[0].signal.aborted, true);
  // Deliberately uncoupled transport cleanup: app has no reference to this handler.
  assert.deepEqual([h.captured[0].metrics.adds, h.captured[0].metrics.removes, h.captured[0].metrics.active.size], [1, 0, 1]);
});

test("concurrent success/failure preserve isolated controllers and transport accounting", async () => {
  const pending = [defer(), defer(), defer()];
  let index = 0;
  const h = harness(async (signal, metrics) => {
    const i = index++;
    const detach = transportListener(signal, metrics);
    return pending[i].promise.finally(detach);
  });
  const requests = Array.from({ length: 3 }, () => h.analyze());
  assert.equal(h.captured.length, 3);
  assert.equal(new Set(h.captured.map(x => x.signal)).size, 3);
  pending[1].reject(Error("network"));
  pending[2].resolve({ ok: false, status: 400, text: async () => "invalid" });
  pending[0].resolve({ ok: true, json: async () => envelope });
  const outcomes = await Promise.allSettled(requests);
  assert.deepEqual(outcomes.map(x => x.status), ["fulfilled", "rejected", "rejected"]);
  for (const { metrics } of h.captured) {
    assert.equal(metrics.adds, 1);
    assert.equal(metrics.removes, 1);
    assert.equal(metrics.active.size, 0);
    assert.equal(metrics.duplicateAdds, 0);
    assert.equal(metrics.foreignRemoves, 0);
  }
});
