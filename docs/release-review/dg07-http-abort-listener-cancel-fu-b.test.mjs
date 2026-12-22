import test from "node:test";
import assert from "node:assert/strict";
import { createOpenAICompatibleProvider } from "../../web/analysis.mjs";

// Test-only reference contract. Deliberately NOT imported by application code.
// Cancellation is fire-and-observe: never await a hostile cancel() promise.
function boundedRead(body, { signal, deadlineMs = 12, maxBytes = 32 } = {}) {
  const metrics = { cancelCalls: 0, readCalls: 0, acquired: false };
  const task = (async () => {
    if (signal?.aborted) throw new Error("aborted");
    let reader;
    let timer;
    let listener;
    let stop;
    const stopped = new Promise((_, reject) => { stop = reject; });
    const abort = (reason) => {
      stop(new Error(reason));
      if (reader && metrics.cancelCalls++ === 0) {
        try { Promise.resolve(reader.cancel(reason)).catch(() => {}); }
        catch { /* synchronous cancel failure is intentionally contained */ }
      }
    };
    try {
      // No await between the precheck and installation of abort listener.
      if (signal) {
        listener = () => abort("aborted");
        signal.addEventListener("abort", listener, { once: true });
        if (signal.aborted) { abort("aborted"); throw new Error("aborted"); }
      }
      timer = setTimeout(() => abort("deadline"), deadlineMs);
      if (signal?.aborted) throw new Error("aborted");
      reader = body.getReader();
      metrics.acquired = true;
      if (signal?.aborted) { abort("aborted"); throw new Error("aborted"); }
      const chunks = [];
      let total = 0;
      while (total < maxBytes) {
        const next = await Promise.race([Promise.resolve().then(() => {
          metrics.readCalls++;
          return reader.read();
        }), stopped]);
        if (next.done) break;
        const bytes = next.value;
        if (!(bytes instanceof Uint8Array)) throw new Error("non-byte chunk");
        const take = Math.min(bytes.byteLength, maxBytes - total);
        chunks.push(bytes.subarray(0, take));
        total += take;
      }
      if (total === maxBytes) {
        if (metrics.cancelCalls++ === 0) {
          try { Promise.resolve(reader.cancel("byte-limit")).catch(() => {}); }
          catch { /* containment */ }
        }
      }
      return Buffer.concat(chunks).toString("utf8");
    } finally {
      if (timer !== undefined) clearTimeout(timer);
      if (listener) signal.removeEventListener("abort", listener);
      try { reader?.releaseLock(); } catch { /* pending read may hold lock */ }
    }
  })();
  return { task, metrics };
}

function trackedSignal(initial = false) {
  const controller = new AbortController();
  const counts = { add: 0, remove: 0 };
  const signal = controller.signal;
  const add = signal.addEventListener.bind(signal);
  const remove = signal.removeEventListener.bind(signal);
  signal.addEventListener = (...args) => { if (args[0] === "abort") counts.add++; return add(...args); };
  signal.removeEventListener = (...args) => { if (args[0] === "abort") counts.remove++; return remove(...args); };
  if (initial) controller.abort();
  return { controller, signal, counts };
}
const bytes = (s) => new TextEncoder().encode(s);
const never = () => new Promise(() => {});
const watchdog = (p, ms = 120) => Promise.race([
  p.then(() => "resolved", (e) => e.message),
  new Promise((_, reject) => setTimeout(() => reject(new Error("WATCHDOG")), ms)),
]);
function hostileReader({ cancel = () => {}, read = never } = {}) {
  const stats = { acquired: 0, released: 0 };
  return {
    stats,
    body: { getReader() { stats.acquired++; return {
      read, cancel, releaseLock() { stats.released++; },
    }; } },
  };
}

test("reference: pre-aborted signal does not acquire reader or register listener", async () => {
  const { signal, counts } = trackedSignal(true);
  const fixture = hostileReader();
  assert.equal(await watchdog(boundedRead(fixture.body, { signal }).task), "aborted");
  assert.equal(fixture.stats.acquired, 0);
  assert.deepEqual(counts, { add: 0, remove: 0 });
});

for (const [name, cancel] of [
  ["synchronous throw", () => { throw Error("cancel throw"); }],
  ["asynchronous reject", () => Promise.reject(Error("cancel reject"))],
  ["never-settling cancel", never],
]) {
  test("reference: pending read + " + name + " settles and cleans listener", async () => {
    const { controller, signal, counts } = trackedSignal();
    let cancelCalls = 0;
    const fixture = hostileReader({ cancel: () => { cancelCalls++; return cancel(); } });
    const { task, metrics } = boundedRead(fixture.body, { signal, deadlineMs: 50 });
    controller.abort();
    assert.equal(await watchdog(task), "aborted");
    assert.equal(cancelCalls, 1);
    assert.equal(metrics.cancelCalls, 1);
    assert.deepEqual(counts, { add: 1, remove: 1 });
  });
}

test("reference: uncooperative read times out with exactly one cancel", async () => {
  const { signal, counts } = trackedSignal();
  let cancels = 0;
  const fixture = hostileReader({ cancel: () => { cancels++; return never(); } });
  const result = await watchdog(boundedRead(fixture.body, { signal, deadlineMs: 5 }).task);
  assert.equal(result, "deadline");
  assert.equal(cancels, 1);
  assert.deepEqual(counts, { add: 1, remove: 1 });
});

test("reference: late chunk after abort never becomes accepted output", async () => {
  let finishRead;
  const read = () => new Promise((resolve) => { finishRead = resolve; });
  const { signal, controller, counts } = trackedSignal();
  const fixture = hostileReader({ read });
  const { task } = boundedRead(fixture.body, { signal });
  await Promise.resolve();
  await Promise.resolve();
  controller.abort();
  assert.equal(await watchdog(task), "aborted");
  if (finishRead) finishRead({ done: false, value: bytes("SECRET") });
  await Promise.resolve();
  assert.deepEqual(counts, { add: 1, remove: 1 });
});

test("reference: completed finite read does not cancel and removes listener", async () => {
  const { signal, counts } = trackedSignal();
  let n = 0;
  let cancels = 0;
  const fixture = hostileReader({
    read: () => ++n === 1 ? { done: false, value: bytes("ok") } : { done: true },
    cancel: () => { cancels++; },
  });
  const { task } = boundedRead(fixture.body, { signal, maxBytes: 20 });
  assert.equal(await watchdog(task), "resolved");
  assert.equal(await task, "ok");
  assert.equal(cancels, 0);
  assert.deepEqual(counts, { add: 1, remove: 1 });
});

test("reference: byte-budget stop cancels exactly once", async () => {
  let cancels = 0;
  const fixture = hostileReader({
    read: () => ({ done: false, value: bytes("oversize") }),
    cancel: () => { cancels++; },
  });
  const { task } = boundedRead(fixture.body, { maxBytes: 3 });
  assert.equal(await watchdog(task), "resolved");
  assert.equal(await task, "ove");
  assert.equal(cancels, 1);
});

test("current app: abort-unaware error text remains pending after timeout", async () => {
  let release;
  const text = () => new Promise((resolve) => { release = resolve; });
  let observedSignal;
  const provider = createOpenAICompatibleProvider({
    endpoint: "https://invalid.example/v1", model: "offline", timeoutMs: 5,
    fetchImpl: async (_url, request) => {
      observedSignal = request.signal;
      return { ok: false, status: 503, text };
    },
  });
  const input = { snapshot: { title: "fixture", rows: 1, columns: 1, revision: 0,
    cells: [{ thesis: "", antithesis: "", synthesis: "" }] }, localReport: { cells: [] } };
  let settled = false;
  const pending = provider.analyze(input).finally(() => { settled = true; });
  await new Promise((resolve) => setTimeout(resolve, 25));
  assert.equal(observedSignal.aborted, true);
  assert.equal(settled, false);
  release("late");
  await assert.rejects(pending, /HTTP 503/);
});
