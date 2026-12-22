import { test } from "node:test";
import assert from "node:assert/strict";
import { createOpenAICompatibleProvider } from "../web/analysis.mjs";

const snapshot = { title: "timeout race fixture", rows: 1, columns: 1, revision: 0,
  cells: [{ thesis: "The claim needs evidence.", antithesis: "Alternative causes remain.", synthesis: "" }] };
const localReport = { summary: "local", totals: {}, cells: [] };
const advisory = { summary: "Advisory only", unsupportedClaims: [], fallacies: [], counterarguments: [], evidenceAssessment: [], strengtheningSuggestions: [] };
const responseText = JSON.stringify({ choices: [{ message: { content: JSON.stringify(advisory) } }] });
const delay = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
const observe = (promise, ms = 45) => Promise.race([promise.then(() => "fulfilled", () => "rejected"), delay(ms).then(() => "still-pending")]);
const makeProvider = (fetchImpl, timeoutMs = 8) => createOpenAICompatibleProvider({ endpoint: "https://example.invalid/v1", model: "fixture", timeoutMs, fetchImpl });
function raceDeadline(operation, timeoutMs, onTimeout = () => {}) {
  let timer;
  const deadline = new Promise((_resolve, reject) => {
    timer = setTimeout(() => {
      try { onTimeout(); } finally { reject(Object.assign(new Error("deadline elapsed"), { name: "TimeoutError" })); }
    }, timeoutMs);
  });
  return Promise.race([operation, deadline]).finally(() => clearTimeout(timer));
}

test("fetch promise that ignores its AbortSignal is not bounded by configured timeout", async () => {
  let observedSignal;
  const provider = makeProvider((_url, options) => { observedSignal = options.signal; return new Promise(() => {}); });
  const outcome = await observe(provider.analyze({ snapshot, localReport }), 45);
  assert.equal(observedSignal?.aborted, true);
  assert.equal(outcome, "still-pending", "await fetchImpl is not raced against the deadline");
});

test("a deadline race bounds an abort-ignoring fetch without waiting for it", async () => {
  let aborted = false;
  const neverFetch = new Promise(() => {});
  const started = Date.now();
  await assert.rejects(raceDeadline(neverFetch, 8, () => { aborted = true; }), { name: "TimeoutError" });
  assert.equal(aborted, true);
  assert.ok(Date.now() - started < 35, "deadline wins promptly against a never-settling fetch");
});

test("a deadline race observes a late fetch rejection after timeout", async () => {
  const unhandled = [];
  const onUnhandled = (reason) => unhandled.push(reason);
  process.on("unhandledRejection", onUnhandled);
  try {
    const lateFetch = new Promise((_resolve, reject) => setTimeout(() => reject(new Error("late raced fetch rejection")), 25));
    await assert.rejects(raceDeadline(lateFetch, 6), { name: "TimeoutError" });
    await delay(35);
    assert.deepEqual(unhandled, [], "Promise.race retains a rejection handler for the losing fetch");
  } finally { process.off("unhandledRejection", onUnhandled); }
});

test("late fetch rejection is observed only when fetch eventually rejects, not at timeout", async () => {
  let observedSignal;
  const started = Date.now();
  const provider = makeProvider((_url, options) => {
    observedSignal = options.signal;
    return new Promise((_resolve, reject) => setTimeout(() => reject(new Error("late transport rejection")), 38));
  }, 8);
  await assert.rejects(provider.analyze({ snapshot, localReport }), /late transport rejection/);
  assert.equal(observedSignal?.aborted, true);
  assert.ok(Date.now() - started >= 30, "settlement follows the late rejection rather than the 8ms deadline");
});

test("analyze ignores a caller AbortSignal and owns only an internal timeout signal", async () => {
  const caller = new AbortController();
  let internalSignal;
  let finishFetch;
  const provider = makeProvider((_url, options) => {
    internalSignal = options.signal;
    return new Promise((resolve) => { finishFetch = resolve; });
  }, 100);
  const pending = provider.analyze({ snapshot, localReport, signal: caller.signal });
  caller.abort(new Error("caller cancelled"));
  await delay(0);
  assert.equal(caller.signal.aborted, true);
  assert.equal(internalSignal?.aborted, false, "caller cancellation is not forwarded");
  finishFetch({ ok: true, status: 200, text: async () => responseText });
  assert.deepEqual(await pending, advisory);
});

function neverSettlingCancelStream() {
  let cancelCalls = 0;
  const stream = new ReadableStream({
    pull() { return new Promise(() => {}); },
    cancel() { cancelCalls += 1; return new Promise(() => {}); },
  });
  return { stream, get cancelCalls() { return cancelCalls; } };
}
function abortPromise(signal) {
  if (signal.aborted) return Promise.reject(Object.assign(new Error("aborted"), { name: "AbortError" }));
  return new Promise((_resolve, reject) => signal.addEventListener("abort",
    () => reject(Object.assign(new Error("aborted"), { name: "AbortError" })), { once: true }));
}
// Mirrors the archived prototype's await-cancel/no-release cleanup.
async function prototypeReadWithAwaitedCancel(reader, signal) {
  try { await Promise.race([reader.read(), abortPromise(signal)]); }
  finally { if (signal.aborted) await Promise.resolve(reader.cancel()).catch(() => {}); }
}
// Test-only safe contrast: request cancellation, consume its rejection, then unlock synchronously.
async function boundedReadWithDetachedCancel(reader, signal) {
  try { await Promise.race([reader.read(), abortPromise(signal)]); }
  finally {
    if (signal.aborted) {
      try { Promise.resolve(reader.cancel()).catch(() => {}); } catch { /* preserve unlock */ }
    }
    reader.releaseLock();
  }
}

test("awaiting cancel() that never settles strands the read promise and reader lock", async () => {
  const fixture = neverSettlingCancelStream();
  const { stream } = fixture;
  const reader = stream.getReader();
  const controller = new AbortController();
  const pending = prototypeReadWithAwaitedCancel(reader, controller.signal);
  controller.abort();
  assert.equal(await observe(pending, 35), "still-pending");
  assert.equal(fixture.cancelCalls, 1);
  assert.equal(stream.locked, true);
});

test("detached cancel plus synchronous releaseLock settles despite never-settling cancel()", async () => {
  const fixture = neverSettlingCancelStream();
  const { stream } = fixture;
  const reader = stream.getReader();
  const controller = new AbortController();
  const pending = boundedReadWithDetachedCancel(reader, controller.signal);
  controller.abort();
  await assert.rejects(pending, { name: "AbortError" });
  assert.equal(fixture.cancelCalls, 1);
  assert.equal(stream.locked, false);
});

test("late read rejection after abort is handled without unhandledRejection", async () => {
  const unhandled = [];
  const onUnhandled = (reason) => unhandled.push(reason);
  process.on("unhandledRejection", onUnhandled);
  try {
    const controller = new AbortController();
    const lateRead = new Promise((_resolve, reject) => setTimeout(() => reject(new Error("late body read rejection")), 28));
    const result = Promise.race([lateRead, abortPromise(controller.signal)]);
    controller.abort();
    await assert.rejects(result, { name: "AbortError" });
    await delay(40);
    assert.deepEqual(unhandled, []);
  } finally { process.off("unhandledRejection", onUnhandled); }
});

test("late cancel rejection is consumed when cancellation is detached", async () => {
  const unhandled = [];
  const onUnhandled = (reason) => unhandled.push(reason);
  process.on("unhandledRejection", onUnhandled);
  try {
    let cancelCalls = 0;
    const stream = new ReadableStream({
      pull() { return new Promise(() => {}); },
      cancel() { cancelCalls += 1; return new Promise((_resolve, reject) => setTimeout(() => reject(new Error("late cancel rejection")), 20)); },
    });
    const reader = stream.getReader();
    const controller = new AbortController();
    const pending = boundedReadWithDetachedCancel(reader, controller.signal);
    controller.abort();
    await assert.rejects(pending, { name: "AbortError" });
    await delay(35);
    assert.equal(cancelCalls, 1);
    assert.equal(stream.locked, false);
    assert.deepEqual(unhandled, []);
  } finally { process.off("unhandledRejection", onUnhandled); }
});
