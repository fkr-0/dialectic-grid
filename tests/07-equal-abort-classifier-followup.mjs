import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { test } from "node:test";

const CANDIDATE = "7f07e440acdb1cd5dc9b975ec1f69b23424e27e5";
const EXPECTED_MODULE_SHA256 = "3a2ac5de0c09c6eff436cbce2c9cb14a33b636e84c15d2dc3fa3517054ec57e9";
const EXPECTED_ERROR = {
  timeout: "Remote analysis unavailable; local results preserved (timeout).",
  generic: "Remote analysis unavailable; local results preserved (invalid response or connection failure).",
};
const temp = mkdtempSync(join(tmpdir(), "dg07-abort-classifier-"));
const source = execFileSync("git", ["show", CANDIDATE + ":web/analysis.mjs"], { encoding: "utf8" });
assert.equal(createHash("sha256").update(source).digest("hex"), EXPECTED_MODULE_SHA256);
const modulePath = join(temp, "analysis.mjs");
writeFileSync(modulePath, source);
const { analyzeGrid, createOpenAICompatibleProvider } = await import(pathToFileURL(modulePath).href);

const snapshot = {
  title: "Classifier seam fixture",
  rows: 1,
  columns: 1,
  revision: 3,
  cells: [{
    thesis: "A measurable claim should identify its evidence.",
    antithesis: "The available sample may be incomplete.",
    synthesis: "Treat the conclusion as provisional pending a representative sample.",
  }],
};
const NOW = "2026-11-21T19:00:00.000Z";

function abortError(message = "transport aborted") {
  const error = new Error(message);
  error.name = "AbortError";
  return error;
}
function typedTimeoutError() {
  const error = new Error("provider deadline elapsed");
  error.name = "TimeoutError";
  error.code = "ETIMEDOUT";
  return error;
}
function assertLocalFallback(report, expectedError) {
  assert.equal(report.engine.mode, "local");
  assert.equal(report.semanticProvider, null);
  assert.equal(report.providerError, expectedError);
  assert.equal(report.generatedAt, NOW);
  assert.equal(report.grid.title, snapshot.title);
  assert.equal(report.grid.revision, snapshot.revision);
  assert.equal(report.totals.cells, 1);
  assert.equal(report.totals.populatedCells, 1);
  assert.equal(report.cells.length, 1);
  assert.deepEqual(report.cells[0].coordinate, { row: 1, column: 1 });
  assert.ok(report.summary.length > 0);
  assert.ok(report.cells[0].structure);
}
async function analyzeWith(provider) {
  return analyzeGrid(snapshot, { provider, now: () => NOW });
}

test("direct custom-provider AbortError without a deadline is currently labelled timeout", async () => {
  const original = abortError();
  let observed;
  const report = await analyzeWith({ async analyze() { observed = original; throw original; } });
  assert.equal(observed.name, "AbortError");
  assert.equal(observed.message, "transport aborted");
  assertLocalFallback(report, EXPECTED_ERROR.timeout);
  process.stdout.write("EVIDENCE direct AbortError object=" + JSON.stringify({ name: original.name, message: original.message }) + " providerError=" + JSON.stringify(report.providerError) + "\n");
});

test("custom typed TimeoutError is not recognized by the current classifier", async () => {
  const original = typedTimeoutError();
  let observed;
  const report = await analyzeWith({ async analyze() { observed = original; throw original; } });
  assert.deepEqual({ name: observed.name, message: observed.message, code: observed.code }, {
    name: "TimeoutError", message: "provider deadline elapsed", code: "ETIMEDOUT",
  });
  assertLocalFallback(report, EXPECTED_ERROR.generic);
  process.stdout.write("EVIDENCE typed timeout object=" + JSON.stringify({ name: original.name, message: original.message, code: original.code }) + " providerError=" + JSON.stringify(report.providerError) + "\n");
});

test("ordinary network Error is preserved as generic connection failure", async () => {
  const original = new Error("ECONNRESET: socket hang up");
  let observed;
  const report = await analyzeWith({ async analyze() { observed = original; throw original; } });
  assert.equal(observed.name, "Error");
  assert.equal(observed.message, "ECONNRESET: socket hang up");
  assertLocalFallback(report, EXPECTED_ERROR.generic);
  process.stdout.write("EVIDENCE network error object=" + JSON.stringify({ name: original.name, message: original.message }) + " providerError=" + JSON.stringify(report.providerError) + "\n");
});

test("OpenAI-compatible provider deadline AbortError is transformed and loses deadline provenance", async () => {
  let observedSignal;
  let innerAbort;
  const provider = createOpenAICompatibleProvider({
    endpoint: "https://provider.invalid/v1",
    model: "classifier-fixture",
    timeoutMs: 5,
    fetchImpl: (_url, options) => new Promise((_resolve, reject) => {
      observedSignal = options.signal;
      options.signal.addEventListener("abort", () => {
        innerAbort = abortError("deadline caused abort");
        reject(innerAbort);
      }, { once: true });
    }),
  });
  let caught;
  const report = await analyzeWith({
    async analyze(args) {
      try { return await provider.analyze(args); }
      catch (error) { caught = error; throw error; }
    },
  });
  assert.equal(observedSignal.aborted, true);
  assert.equal(innerAbort.name, "AbortError");
  assert.equal(innerAbort.message, "deadline caused abort");
  assert.equal(caught.name, "Error");
  assert.equal(caught.message, "AI endpoint timed out");
  assertLocalFallback(report, EXPECTED_ERROR.generic);
  process.stdout.write("EVIDENCE wrapper deadline objects=" + JSON.stringify({ inner: { name: innerAbort.name, message: innerAbort.message }, wrapper: { name: caught.name, message: caught.message }, signalAborted: observedSignal.aborted }) + " providerError=" + JSON.stringify(report.providerError) + "\n");
});

test("OpenAI-compatible transport AbortError before deadline becomes indistinguishable from deadline", async () => {
  let observedSignal;
  const original = abortError("upstream transport cancelled");
  const provider = createOpenAICompatibleProvider({
    endpoint: "https://provider.invalid/v1",
    model: "classifier-fixture",
    timeoutMs: 120000,
    fetchImpl: async (_url, options) => { observedSignal = options.signal; throw original; },
  });
  let caught;
  const report = await analyzeWith({
    async analyze(args) {
      try { return await provider.analyze(args); }
      catch (error) { caught = error; throw error; }
    },
  });
  assert.equal(original.name, "AbortError");
  assert.equal(original.message, "upstream transport cancelled");
  assert.equal(observedSignal.aborted, false);
  assert.equal(caught.name, "Error");
  assert.equal(caught.message, "AI endpoint timed out");
  assertLocalFallback(report, EXPECTED_ERROR.generic);
  process.stdout.write("EVIDENCE wrapper transport abort objects=" + JSON.stringify({ inner: { name: original.name, message: original.message }, wrapper: { name: caught.name, message: caught.message }, signalAborted: observedSignal.aborted }) + " providerError=" + JSON.stringify(report.providerError) + "\n");
});

test.after(() => rmSync(temp, { recursive: true, force: true }));
