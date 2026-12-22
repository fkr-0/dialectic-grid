import test from "node:test";
import assert from "node:assert/strict";
import { createOpenAICompatibleProvider } from "../../web/analysis.mjs";

// Isolated reference oracle; no production function exports this reader lifecycle.
const never = () => new Promise(() => {});
function signalFixture({ onAdd, preAborted = false } = {}) {
  const controller = new AbortController();
  const signal = controller.signal;
  const counts = { add: 0, remove: 0 };
  const nativeAdd = signal.addEventListener.bind(signal);
  const nativeRemove = signal.removeEventListener.bind(signal);
  signal.addEventListener = (name, cb, options) => {
    if (name === "abort") counts.add++;
    const result = nativeAdd(name, cb, options);
    if (name === "abort") onAdd?.(controller);
    return result;
  };
  signal.removeEventListener = (name, cb) => {
    if (name === "abort") counts.remove++;
    return nativeRemove(name, cb);
  };
  if (preAborted) controller.abort();
  return { controller, signal, counts };
}
function readerFixture({ onAcquire, onRead, cancelImpl } = {}) {
  const metrics = { acquisitions: 0, reads: 0, cancels: 0, releases: 0 };
  return {
    metrics,
    body: { getReader() {
      metrics.acquisitions++;
      onAcquire?.();
      return {
        read() { metrics.reads++; return onRead?.() ?? never(); },
        cancel() { metrics.cancels++; return cancelImpl?.() ?? undefined; },
        releaseLock() { metrics.releases++; },
      };
    } },
  };
}
function referenceRead(body, signal) {
  let reader, listener, cancelled = false;
  let fail;
  const stopped = new Promise((_, reject) => { fail = reject; });
  // Pre-read abort can reject before Promise.race attaches its consumer.
  stopped.catch(() => {});
  const cancel = () => {
    fail(Error("aborted"));
    if (reader && !cancelled) {
      cancelled = true;
      try { Promise.resolve(reader.cancel()).catch(() => {}); } catch {}
    }
  };
  return (async () => {
    if (signal.aborted) throw Error("aborted");
    try {
      listener = cancel;
      signal.addEventListener("abort", listener, { once: true });
      if (signal.aborted) throw Error("aborted");
      reader = body.getReader();
      if (signal.aborted) { cancel(); throw Error("aborted"); }
      const result = await Promise.race([Promise.resolve().then(() => reader.read()), stopped]);
      return result.done ? "" : new TextDecoder().decode(result.value);
    } finally {
      if (listener) signal.removeEventListener("abort", listener);
      try { reader?.releaseLock(); } catch {}
    }
  })();
}
const result = (promise) => promise.then(() => "resolved", e => e.message);
const input = { snapshot: { title: "race", rows: 1, columns: 1, revision: 0,
  cells: [{ thesis: "", antithesis: "", synthesis: "" }] }, localReport: { cells: [] } };

test("oracle 1: pre-abort skips listener registration and reader acquisition", async () => {
  const s = signalFixture({ preAborted: true }), r = readerFixture();
  assert.equal(await result(referenceRead(r.body, s.signal)), "aborted");
  assert.deepEqual(s.counts, { add: 0, remove: 0 });
  assert.equal(r.metrics.acquisitions, 0);
});

test("oracle 2: synchronous abort from addEventListener is observed by post-add check", async () => {
  const s = signalFixture({ onAdd: c => c.abort() }), r = readerFixture();
  assert.equal(await result(referenceRead(r.body, s.signal)), "aborted");
  assert.equal(r.metrics.acquisitions, 0);
  assert.deepEqual(s.counts, { add: 1, remove: 1 });
});

test("oracle 3: reentrant getReader abort cancels acquired reader only once", async () => {
  const s = signalFixture();
  const r = readerFixture({ onAcquire: () => s.controller.abort() });
  assert.equal(await result(referenceRead(r.body, s.signal)), "aborted");
  assert.deepEqual(r.metrics, { acquisitions: 1, reads: 0, cancels: 1, releases: 1 });
  assert.deepEqual(s.counts, { add: 1, remove: 1 });
});

test("oracle 4: abort after read issuance rejects and balances listener", async () => {
  const s = signalFixture();
  let entered;
  const r = readerFixture({ onRead: () => { entered = true; s.controller.abort(); return never(); } });
  assert.equal(await result(referenceRead(r.body, s.signal)), "aborted");
  assert.equal(entered, true);
  assert.equal(r.metrics.cancels, 1);
  assert.deepEqual(s.counts, { add: 1, remove: 1 });
});

test("oracle 5: repeated abort and hostile rejected cancel never duplicate cancellation", async () => {
  const s = signalFixture();
  const r = readerFixture({ onRead: () => { s.controller.abort(); s.controller.abort(); return never(); },
    cancelImpl: () => Promise.reject(Error("hostile cancel")) });
  assert.equal(await result(referenceRead(r.body, s.signal)), "aborted");
  assert.equal(r.metrics.cancels, 1);
  assert.deepEqual(s.counts, { add: 1, remove: 1 });
});

test("oracle 6: normal complete read removes listener without cancellation", async () => {
  const s = signalFixture();
  const r = readerFixture({ onRead: () => ({ done: false, value: new TextEncoder().encode("ok") }) });
  assert.equal(await referenceRead(r.body, s.signal), "ok");
  assert.equal(r.metrics.cancels, 0);
  assert.deepEqual(s.counts, { add: 1, remove: 1 });
});

test("oracle 7: pre-read abort from reader acquisition does not issue read", async () => {
  const s = signalFixture();
  const r = readerFixture({ onAcquire: () => s.controller.abort(),
    onRead: () => { throw Error("read must not execute"); } });
  assert.equal(await result(referenceRead(r.body, s.signal)), "aborted");
  assert.equal(r.metrics.reads, 0);
});

test("pinned production: timeout does not settle abort-unaware HTTP error body", async () => {
  let resolveText;
  let observedSignal;
  const provider = createOpenAICompatibleProvider({
    endpoint: "https://invalid.example/v1", model: "offline", timeoutMs: 5,
    fetchImpl: async (_url, request) => {
      observedSignal = request.signal;
      return { ok: false, status: 503, text: () => new Promise(resolve => { resolveText = resolve; }) };
    },
  });
  let settled = false;
  const pending = provider.analyze(input).finally(() => { settled = true; });
  await new Promise(resolve => setTimeout(resolve, 20));
  assert.equal(observedSignal.aborted, true);
  assert.equal(settled, false);
  resolveText("late");
  await assert.rejects(pending, /HTTP 503/);
});
