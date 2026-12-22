import assert from "node:assert/strict";
import { test } from "node:test";
import { pathToFileURL } from "node:url";

const baselinePath = process.env.DG_BASELINE_ANALYSIS;
assert.ok(baselinePath, "DG_BASELINE_ANALYSIS must name the pinned baseline web/analysis.mjs");
const baseline = await import(pathToFileURL(baselinePath).href);
const candidate = await import(new URL("../web/analysis.mjs", import.meta.url));

const snapshot = {
  title: "Abort provenance fixture",
  rows: 1,
  columns: 1,
  revision: 0,
  cells: [{ thesis: "A", antithesis: "", synthesis: "" }],
};
const baselineLocalReport = await baseline.analyzeGrid(snapshot);
const candidateLocalReport = await candidate.analyzeGrid(snapshot);
const abortError = (message) => Object.assign(new Error(message), { name: "AbortError" });
const makeProvider = (module, fetchImpl, timeoutMs = 1000) =>
  module.createOpenAICompatibleProvider({
    endpoint: "https://provider.invalid/v1",
    model: "test-model",
    timeoutMs,
    fetchImpl,
  });
async function capture(promise) {
  let caught = null;
  try { await promise; } catch (error) { caught = error; }
  assert.ok(caught, "expected provider rejection");
  return { name: caught?.name, message: caught?.message, code: caught?.code ?? null };
}

for (const [label, module] of [["baseline", baseline], ["candidate", candidate]]) {
  const localReport = label === "candidate" ? candidateLocalReport : baselineLocalReport;
  test(label + ": fetch-origin AbortError before deadline is reported as timeout", async () => {
    let signal;
    const provider = makeProvider(module, async (_url, options) => {
      signal = options.signal;
      throw abortError("transport reset during fetch");
    });
    const error = await capture(provider.analyze({ snapshot, localReport }));
    assert.equal(signal.aborted, false, "timer must not have fired");
    assert.deepEqual(error, { name: "Error", message: "AI endpoint timed out", code: null });
  });

  test(label + ": timer-origin fetch AbortError is reported as timeout", async () => {
    let signal;
    const provider = makeProvider(module, (_url, options) => {
      signal = options.signal;
      return new Promise((_resolve, reject) => {
        signal.addEventListener("abort", () => reject(abortError("timer aborted fetch")), { once: true });
      });
    }, 12);
    const error = await capture(provider.analyze({ snapshot, localReport }));
    assert.equal(signal.aborted, true, "timeout timer must have fired");
    assert.deepEqual(error, { name: "Error", message: "AI endpoint timed out", code: null });
  });

  test(label + ": response-body AbortError before deadline is reported as timeout", async () => {
    let signal;
    let bodyMethod = null;
    const provider = makeProvider(module, async (_url, options) => {
      signal = options.signal;
      return {
        ok: true,
        async text() {
          bodyMethod = "text";
          throw abortError("transport reset during body read");
        },
        async json() {
          bodyMethod = "json";
          throw abortError("transport reset during body read");
        },
      };
    });
    const error = await capture(provider.analyze({ snapshot, localReport }));
    assert.equal(signal.aborted, false, "timer must not have fired");
    assert.equal(bodyMethod, label === "candidate" ? "text" : "json",
      "candidate consumes response.text(); baseline consumes response.json()");
    assert.deepEqual(error, { name: "Error", message: "AI endpoint timed out", code: null });
  });

  test(label + ": timer-origin response-body AbortError is reported as timeout", async () => {
    let signal;
    let bodyMethod = null;
    const provider = makeProvider(module, (_url, options) => {
      signal = options.signal;
      return Promise.resolve({
        ok: true,
        text() {
          bodyMethod = "text";
          return new Promise((_resolve, reject) => {
            signal.addEventListener("abort", () => reject(abortError("timer aborted body read")), { once: true });
          });
        },
        json() {
          bodyMethod = "json";
          return new Promise((_resolve, reject) => {
            signal.addEventListener("abort", () => reject(abortError("timer aborted body read")), { once: true });
          });
        },
      });
    }, 12);
    const error = await capture(provider.analyze({ snapshot, localReport }));
    assert.equal(signal.aborted, true, "timeout timer must have fired");
    assert.equal(bodyMethod, label === "candidate" ? "text" : "json");
    assert.deepEqual(error, { name: "Error", message: "AI endpoint timed out", code: null });
  });
}

test("candidate analyzeGrid labels any injected AbortError as timeout, without checking timer provenance", async () => {
  const report = await candidate.analyzeGrid(snapshot, {
    provider: {
      async analyze() {
        throw abortError("upstream transport aborted without timeout");
      },
    },
  });
  assert.equal(report.semanticProvider, null);
  assert.equal(report.engine.mode, "local");
  assert.match(report.providerError, /timeout/);
  assert.doesNotMatch(report.providerError, /connection failure/);
});

test("candidate provider wraps transport AbortError as an ordinary Error but still says timed out", async () => {
  const provider = makeProvider(candidate, async () => {
    throw abortError("upstream transport cancelled before deadline");
  });
  const error = await capture(provider.analyze({ snapshot, localReport: candidateLocalReport }));
  assert.deepEqual(error, { name: "Error", message: "AI endpoint timed out", code: null });
});

test("candidate analyzeGrid collapses provider-origin and timer-origin AbortError to the same generic failure", async () => {
  const scenarios = [
    {
      label: "fetch transport AbortError",
      timeoutMs: 1000,
      fetchImpl: async (_url, options) => {
        scenarios[0].signal = options.signal;
        throw abortError("fetch transport cancellation");
      },
      expectedAborted: false,
    },
    {
      label: "fetch timer AbortError",
      timeoutMs: 12,
      fetchImpl: (_url, options) => {
        scenarios[1].signal = options.signal;
        return new Promise((_resolve, reject) => {
          options.signal.addEventListener("abort", () => reject(abortError("fetch deadline")), { once: true });
        });
      },
      expectedAborted: true,
    },
    {
      label: "response.text transport AbortError",
      timeoutMs: 1000,
      fetchImpl: async (_url, options) => ({
        ok: true,
        text: async () => {
          scenarios[2].signal = options.signal;
          throw abortError("body transport cancellation");
        },
      }),
      expectedAborted: false,
    },
    {
      label: "response.text timer AbortError",
      timeoutMs: 12,
      fetchImpl: async (_url, options) => ({
        ok: true,
        text: () => {
          scenarios[3].signal = options.signal;
          return new Promise((_resolve, reject) => {
            options.signal.addEventListener("abort", () => reject(abortError("body deadline")), { once: true });
          });
        },
      }),
      expectedAborted: true,
    },
  ];
  const observed = [];
  for (const scenario of scenarios) {
    const report = await candidate.analyzeGrid(snapshot, {
      provider: makeProvider(candidate, scenario.fetchImpl, scenario.timeoutMs),
    });
    assert.equal(scenario.signal.aborted, scenario.expectedAborted, scenario.label);
    assert.equal(report.semanticProvider, null);
    assert.equal(report.engine.mode, "local");
    observed.push(report.providerError);
  }
  assert.deepEqual(observed, Array(4).fill("Remote analysis unavailable; local results preserved (invalid response or connection failure)."));
});
