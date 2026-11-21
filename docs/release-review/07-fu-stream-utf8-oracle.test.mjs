import { test } from "node:test";
import assert from "node:assert/strict";

// Independent, host-only oracle for the prospective reader in
// 07-fu-json-stream-seam.test.mjs. No production source is imported or edited.
const CAP = 262144;
const abortError = () => Object.assign(Error("aborted"), { name: "AbortError" });

// Verbatim behavioral model of the sibling fixture's boundedReader.
// Keep shortcomings observable; this is deliberately NOT a proposed repair.
async function boundedReader(response, { limit = CAP, signal } = {}) {
  if (!response.body?.getReader) throw Error("unmetered transport");
  const reader = response.body.getReader(); let total = 0; const parts = [];
  const abort = () => { void reader.cancel().catch(() => {}); };
  signal?.addEventListener("abort", abort, { once: true });
  try {
    while (true) {
      if (signal?.aborted) throw abortError();
      const pending = reader.read();
      const step = signal ? await Promise.race([pending, new Promise((_, reject) => {
        if (signal.aborted) reject(abortError());
        else signal.addEventListener("abort", () => reject(abortError()), { once: true });
      })]) : await pending;
      if (step.done) break;
      if (!(step.value instanceof Uint8Array)) throw Error("invalid chunk");
      total += step.value.byteLength;
      if (total > limit) throw Error("too large");
      parts.push(step.value);
    }
    const bytes = new Uint8Array(total); let off = 0;
    for (const p of parts) { bytes.set(p, off); off += p.byteLength; }
    return new TextDecoder("utf-8", { fatal: true }).decode(bytes);
  } finally {
    signal?.removeEventListener("abort", abort);
    if (total > limit || signal?.aborted)
      await Promise.resolve(reader.cancel()).catch(() => {});
  }
}
function source(chunks, { failAt = -1, cancel = async () => {}, never = false } = {}) {
  let index = 0, reads = 0, cancels = 0;
  return { body: { getReader: () => ({
    read: () => { reads++; if (reads === failAt) throw Error("read failed");
      if (index < chunks.length) return Promise.resolve({ done: false, value: chunks[index++] });
      return never ? new Promise(() => {}) : Promise.resolve({ done: true }); },
    cancel: () => { cancels++; return cancel(); }
  }) }, get reads() { return reads; }, get cancels() { return cancels; } };
}
const bytes = n => new Uint8Array(n).fill(0x20);
const settleWithin = (promise, ms = 35) => Promise.race([
  promise.then(() => "fulfilled", () => "rejected"),
  new Promise(resolve => setTimeout(() => resolve("pending"), ms))
]);
test("wire byte threshold: zero, one, 262144 inclusive, 262145 rejected", async () => {
  for (const n of [0, 1, CAP]) {
    const s = source([bytes(n)]);
    assert.equal((await boundedReader(s)).length, n);
    assert.equal(s.cancels, 0);
  }
  const s = source([bytes(CAP), bytes(1)]);
  await assert.rejects(boundedReader(s), /too large/);
  assert.equal(s.reads, 2); assert.equal(s.cancels, 1);
});
test("UTF-8 every split of astral and multi-codepoint sequences", async () => {
  const wire = new TextEncoder().encode("A😀é中Z");
  for (let split = 0; split <= wire.length; split++) {
    assert.equal(await boundedReader(source([wire.slice(0, split), wire.slice(split)])), "A😀é中Z");
  }
  for (let split = 0; split <= wire.length; split++)
    for (let split2 = split; split2 <= wire.length; split2++)
      assert.equal(await boundedReader(source([wire.slice(0, split), wire.slice(split, split2), wire.slice(split2)])), "A😀é中Z");
});
test("invalid and overlong UTF-8 are rejected without replacement decoding", async () => {
  for (const v of [[0xc0, 0xaf], [0xe0, 0x80, 0xaf], [0xf0, 0x80, 0x80, 0xaf], [0xed, 0xa0, 0x80], [0xf4, 0x90, 0x80, 0x80], [0xf0, 0x9f]]) {
    await assert.rejects(boundedReader(source([Uint8Array.from(v)])), TypeError);
  }
});
test("non-Uint8Array chunks and thrown reads reject but are not cancelled", async () => {
  for (const chunk of ["x", [65], new DataView(new ArrayBuffer(1)), null, new ArrayBuffer(1)]) {
    const s = source([chunk]);
    await assert.rejects(boundedReader(s), /invalid chunk/);
    assert.equal(s.cancels, 0, "PROTOTYPE GAP: no cancel on invalid chunk");
  }
  const s = source([], { failAt: 1 });
  await assert.rejects(boundedReader(s), /read failed/);
  assert.equal(s.cancels, 0, "PROTOTYPE GAP: no cancel on read error");
});
test("huge single chunk causes bounded rejection and exactly one cancel", async () => {
  const s = source([bytes(2 * CAP + 3)]);
  await assert.rejects(boundedReader(s), /too large/);
  assert.equal(s.reads, 1); assert.equal(s.cancels, 1);
});
test("zero-length reads: finite sequence passes, endless sequence does not settle", async () => {
  assert.equal(await boundedReader(source(Array.from({ length: 100 }, () => bytes(0)))), "");
  let reads = 0;
  const s = { body: { getReader: () => ({
    read: () => { reads++; return new Promise(resolve => setImmediate(() => resolve({ done: false, value: bytes(0) }))); },
    cancel: async () => {}
  }) } };
  const ctrl = new AbortController();
  const pending = boundedReader(s, { signal: ctrl.signal });
  setTimeout(() => ctrl.abort(), 12);
  assert.equal(await settleWithin(pending), "rejected");
  assert.ok(reads > 1);
});
test("never-settling cancel leaves oversize rejection indefinitely pending", async () => {
  const s = source([bytes(CAP + 1)], { cancel: () => new Promise(() => {}) });
  assert.equal(await settleWithin(boundedReader(s)), "pending");
  assert.equal(s.cancels, 1);
});
test("no signal: never-settling read remains pending (deadline is caller obligation)", async () => {
  assert.equal(await settleWithin(boundedReader(source([], { never: true }))), "pending");
});
test("abort with slow cancel: rejection hangs in finally", async () => {
  const ctrl = new AbortController();
  const s = source([], { never: true, cancel: () => new Promise(() => {}) });
  const pending = boundedReader(s, { signal: ctrl.signal });
  setTimeout(() => ctrl.abort(), 5);
  assert.equal(await settleWithin(pending), "pending");
  assert.equal(s.cancels, 2, "abort callback and finally both request cancellation");
});
test("per-read abort listener accumulates, then abort fans out", async () => {
  const ctrl = new AbortController();
  let adds = 0, removes = 0;
  const add = ctrl.signal.addEventListener.bind(ctrl.signal);
  const remove = ctrl.signal.removeEventListener.bind(ctrl.signal);
  ctrl.signal.addEventListener = (...args) => { adds++; return add(...args); };
  ctrl.signal.removeEventListener = (...args) => { removes++; return remove(...args); };
  await boundedReader(source(Array.from({ length: 13 }, () => bytes(0))), { signal: ctrl.signal });
  assert.equal(adds, 15); // 1 outer + 14 per read (including done)
  assert.equal(removes, 1); // only outer listener removed
});
