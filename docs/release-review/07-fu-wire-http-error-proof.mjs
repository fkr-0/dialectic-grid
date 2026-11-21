import { createOpenAICompatibleProvider } from "../../web/analysis.mjs";

const delay = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
const encoder = new TextEncoder();
const base = { snapshot: {}, localReport: { summary: "", totals: {}, cells: [] } };
const provider = (fetchImpl, timeoutMs = 1000) => createOpenAICompatibleProvider({
  endpoint: "http://127.0.0.1:1", model: "mock", fetchImpl, timeoutMs,
});
async function check(name, chunks, timeoutMs = 1000) {
  let reads = 0, bytes = 0, canceled = false, signalAborted = false;
  const body = new ReadableStream({
    pull(controller) {
      if (reads >= chunks.length) { controller.close(); return; }
      const chunk = chunks[reads++];
      bytes += chunk.byteLength;
      controller.enqueue(chunk);
    },
    cancel() { canceled = true; },
  });
  const fetchImpl = async (_url, { signal }) => {
    signal.addEventListener("abort", () => { signalAborted = true; });
    return new Response(body, { status: 503 });
  };
  const start = Date.now();
  const result = await provider(fetchImpl, timeoutMs).analyze(base).then(
    () => "unexpected success", (e) => e.message,
  );
  console.log(JSON.stringify({ name, chunks: reads, bytes, canceled, signalAborted,
    durationMs: Date.now() - start, error: result, excerptUnits: result.length }));
}
await check("binary-307200", Array.from({ length: 3 }, () => encoder.encode("x".repeat(102400))));
const astral = encoder.encode("🚀".repeat(80000));
await check("astral-320000-split", [astral.subarray(0, 102401),
  astral.subarray(102401, 205003), astral.subarray(205003)]);
let pulls = 0, aborts = 0, cancels = 0;
const never = new ReadableStream({
  pull(controller) {
    pulls++;
    if (pulls === 1) controller.enqueue(encoder.encode("HTTP ERROR 🚀"));
    return new Promise(() => {});
  },
  cancel() { cancels++; },
});
const hangingFetch = async (_url, { signal }) => {
  signal.addEventListener("abort", () => aborts++);
  return new Response(never, { status: 502 });
};
const pending = provider(hangingFetch, 30).analyze(base).then(
  () => "resolved", (e) => "rejected:" + e.message);
const race = await Promise.race([pending, delay(100).then(() => "still-pending-after-100ms")]);
console.log(JSON.stringify({ name: "stalled-body-abort-ignored", pulls, aborts, cancels, race }));
