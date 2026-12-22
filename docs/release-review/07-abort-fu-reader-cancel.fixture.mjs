// Node >=18; no network, deterministic timing thresholds only where specified.
import assert from "node:assert/strict";
import { performance } from "node:perf_hooks";
import { createOpenAICompatibleProvider } from "../../web/analysis.mjs";

const delay = (ms) => new Promise(resolve => setTimeout(resolve, ms));
const state = [];
function streamResponse({ abortAware, lateReject = false }) {
  let controller, reader, signal, pending, released = false;
  const body = new ReadableStream({
    start(c) { controller = c; state.push("stream:start"); },
    cancel(reason) { state.push("stream:cancel:" + String(reason)); },
  });
  const response = {
    ok: false, status: 429,
    async text() {
      reader = body.getReader();
      try {
        state.push("read:begin");
        pending = reader.read();
        const result = await pending;
        state.push("read:settled:" + result.done);
        return result.done ? "" : new TextDecoder().decode(result.value);
      } finally {
        reader.releaseLock();
        released = true;
        state.push("reader:released");
      }
    }
  };
  return {
    response,
    attach(s) {
      signal = s;
      signal.addEventListener("abort", () => {
        state.push("signal:abort");
        if (abortAware) {
          if (lateReject) setTimeout(() => {
            state.push("producer:late-error");
            try { controller.error(new DOMException("aborted", "AbortError")); }
            catch { state.push("producer:error-after-close"); }
          }, 15);
          else { controller.error(new DOMException("aborted", "AbortError")); state.push("producer:error"); }
        }
      }, { once: true });
    },
    async cleanup() {
      if (!released) {
        // Cancel outstanding read before releasing the lock: releaseLock while
        // read() is pending rejects that read promise with TypeError.
        state.push("cleanup:cancel-start");
        await reader.cancel("fixture-cleanup");
        state.push("cleanup:cancel-done");
      }
      await pending?.catch(() => {});
      if (lateReject) await delay(25);
    },
    get released() { return released; },
  };
}
async function exercise({ abortAware, lateReject = false }) {
  state.length = 0;
  const transport = streamResponse({ abortAware, lateReject });
  const provider = createOpenAICompatibleProvider({
    endpoint:"http://127.0.0.1:1", model:"fixture", timeoutMs:20,
    fetchImpl: async (_url, { signal }) => { transport.attach(signal); return transport.response; },
  });
  const t0 = performance.now();
  let settled = false;
  const attempt = provider.analyze({ snapshot:{}, localReport:{summary:"",totals:{},cells:[]} })
    .then(() => { settled = true; return "resolved"; }, error => { settled = true; return error.message; });
  await delay(65);
  const beforeCleanup = { settled, elapsedMs:Math.round(performance.now()-t0), trace:[...state] };
  if (abortAware) {
    assert.equal(settled,true);
    assert.equal(await attempt,"AI endpoint failed with HTTP 429"); // inner catch swallows AbortError
    assert.equal(transport.released,true);
    assert(state.includes("reader:released"));
  } else {
    assert.equal(settled,false,"abort-ignoring body must remain pending after timeout");
    assert.equal(transport.released,false);
    assert(state.includes("signal:abort"));
    await transport.cleanup();
    assert.equal(await attempt,"AI endpoint failed with HTTP 429");
    assert.equal(transport.released,true);
  }
  await transport.cleanup();
  return { beforeCleanup, final:[...state] };
}
for (const scenario of [
  { abortAware:true },
  { abortAware:true, lateReject:true },
  { abortAware:false },
]) {
  const result = await exercise(scenario);
  console.log(JSON.stringify({ scenario, ...result }));
}
// Direct releaseLock with a pending read must reject read with TypeError;
// that rejection must be observed, never left as an unhandled rejection.
const held = new ReadableStream({start(){}});
const reader = held.getReader();
const pending = reader.read();
reader.releaseLock();
await assert.rejects(pending, TypeError);
console.log("PASS pending releaseLock rejection observed");
