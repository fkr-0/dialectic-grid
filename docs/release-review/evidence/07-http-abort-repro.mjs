import assert from "node:assert/strict";
import { performance } from "node:perf_hooks";
import { createOpenAICompatibleProvider } from "../../../web/analysis.mjs";

const snapshot = { title: "Probe", rows: 1, columns: 1, revision: 0, cells: [{ thesis: "", antithesis: "", synthesis: "" }] };
const localReport = { summary: "", totals: {}, cells: [] };
const delay = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
const never = () => new Promise(() => {});
const abortError = () => Object.assign(new Error("aborted"), { name: "AbortError" });
const results = [];
async function check(label, transport, expectation) {
  let signal, onAbort = 0, cancelCalls = 0, readCalls = 0;
  const start = performance.now();
  const provider = createOpenAICompatibleProvider({
    endpoint: "http://127.0.0.1:17317", model: "fake", timeoutMs: 30,
    fetchImpl: (_url, init) => {
      signal = init.signal;
      signal.addEventListener("abort", () => onAbort++, { once: true });
      return transport(init.signal, { cancelled: () => cancelCalls++, read: () => readCalls++ });
    },
  });
  const invocation = provider.analyze({ snapshot, localReport }).then(
    () => ({ state: "resolved" }),
    (error) => ({ state: "rejected", message: error.message }),
  );
  const result = await Promise.race([invocation, delay(110).then(() => ({ state: "pending" }))]);
  const elapsed = Math.round(performance.now() - start);
  // An observed abort is expected at ~30ms; pending at 110ms indicates lack of deadline enforcement.
  results.push({ label, elapsedMs: elapsed, state: result.state, message: result.message ?? null,
    aborted: signal?.aborted ?? null, abortEvents: onAbort, cancelCalls, readCalls });
  assert.equal(result.state, expectation);
}
await check("fetch-never-resolves-ignores-abort", () => never(), "pending");
await check("fetch-respects-abort", (signal) => new Promise((_resolve, reject) =>
  signal.addEventListener("abort", () => reject(abortError()), { once: true })), "rejected");
await check("http-429-text-pending-ignores-abort", async () => ({ ok: false, status: 429, text: () => never() }), "pending");
await check("http-429-text-respects-abort", async (signal) => ({
  ok: false, status: 429,
  text: () => new Promise((_resolve, reject) => signal.addEventListener("abort", () => reject(abortError()), { once: true })),
}), "rejected");
await check("http-429-text-rejects-before-timeout", async () => ({
  ok: false, status: 429, text: async () => { throw new Error("reader failure"); },
}), "rejected");
await check("http-429-reader-read-pending", async (_signal, counters) => ({
  ok: false, status: 429,
  body: { getReader: () => ({ read: () => { counters.read(); return never(); }, cancel: () => { counters.cancelled(); return Promise.resolve(); } }) },
  text: () => never(),
}), "pending");
await check("http-429-text-immediate", async () => ({ ok: false, status: 429, text: async () => "visible failure body" }), "rejected");
console.log(JSON.stringify(results, null, 2));
