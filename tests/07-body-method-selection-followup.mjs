import { test } from "node:test";
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { pathToFileURL } from "node:url";

const BASELINE = "25b4265de3afcd0847f22a4fe389b73e6662857a";
const CANDIDATE = "7f07e440acdb1cd5dc9b975ec1f69b23424e27e5";
const snapshot = {
  title: "body method selection fixture",
  rows: 1,
  columns: 1,
  revision: 0,
  cells: [{ thesis: "The claim is testable.", antithesis: "A counterexample may exist.", synthesis: "" }],
};
const localReport = { summary: "local fixture", totals: {}, cells: [] };
const validPayload = {
  choices: [{ message: { content: JSON.stringify({
    summary: "advisory",
    unsupportedClaims: [],
    fallacies: [],
    counterarguments: [],
    evidenceAssessment: [],
    strengtheningSuggestions: [],
  }) } }],
};
const validRaw = JSON.stringify(validPayload);

function loadPinnedModule(commit) {
  const source = execFileSync("git", ["show", commit + ":web/analysis.mjs"], { encoding: "utf8" });
  const dir = mkdtempSync(join(tmpdir(), "dg07-body-method-"));
  const path = join(dir, "analysis.mjs");
  writeFileSync(path, source);
  return {
    source,
    sha256: createHash("sha256").update(source).digest("hex"),
    module: import(pathToFileURL(path).href),
    cleanup: () => rmSync(dir, { recursive: true, force: true }),
  };
}

const baselinePin = loadPinnedModule(BASELINE);
const candidatePin = loadPinnedModule(CANDIDATE);
const [baselineModule, candidateModule] = await Promise.all([baselinePin.module, candidatePin.module]);

console.log("PINNED_MODULE_HASHES " + JSON.stringify({
  baseline: { commit: BASELINE, path: "web/analysis.mjs", sha256: baselinePin.sha256 },
  candidate: { commit: CANDIDATE, path: "web/analysis.mjs", sha256: candidatePin.sha256 },
}));

function abortError(message = "synthetic pre-deadline abort") {
  const error = new Error(message);
  error.name = "AbortError";
  return error;
}

function observedResponse(target, counts) {
  return new Proxy(target, {
    get(object, property, receiver) {
      if (property === "text") counts.textGets += 1;
      if (property === "json") counts.jsonGets += 1;
      return Reflect.get(object, property, receiver);
    },
  });
}

function counters() {
  return { textGets: 0, jsonGets: 0, textCalls: 0, jsonCalls: 0 };
}

function providerFor(module, response, timeoutMs = 90, onSignal = () => {}) {
  let signal;
  const provider = module.createOpenAICompatibleProvider({
    endpoint: "https://provider.invalid/v1",
    model: "fixture",
    timeoutMs,
    fetchImpl: async (_url, options) => {
      signal = options.signal;
      onSignal(signal);
      return response;
    },
  });
  return {
    provider,
    signal: () => signal,
    async capture() {
      let originalError = null;
      try {
        const result = await provider.analyze({ snapshot, localReport });
        return { result, originalError, finalError: null };
      } catch (error) {
        originalError = error;
        return { result: null, originalError, finalError: error };
      }
    },
  };
}

function tuple(error) {
  return error ? { name: error.name, message: error.message } : null;
}

function observation({ label, branch, counts, signal, originalError, finalError }) {
  return {
    label,
    branch,
    counts: { ...counts },
    signalAborted: signal ? signal.aborted : null,
    originalError: tuple(originalError),
    finalError: tuple(finalError),
  };
}

const observations = [];

test("candidate: absent text falls back to json()", async () => {
  const counts = counters();
  const response = observedResponse({
    ok: true,
    json() { counts.jsonCalls += 1; return validPayload; },
  }, counts);
  const run = providerFor(candidateModule, response);
  const outcome = await run.capture();
  assert.equal(outcome.finalError, null);
  assert.equal(counts.textGets, 1);
  assert.equal(counts.jsonGets, 1);
  assert.equal(counts.textCalls, 0);
  assert.equal(counts.jsonCalls, 1);
  observations.push(observation({ label: "candidate absent text", branch: "typeof text undefined -> json fallback -> success", counts, signal: run.signal(), ...outcome }));
});

test("candidate: non-function text falls back to json()", async () => {
  const counts = counters();
  const response = observedResponse({
    ok: true,
    text: "present but non-callable",
    json() { counts.jsonCalls += 1; return validPayload; },
  }, counts);
  const run = providerFor(candidateModule, response);
  const outcome = await run.capture();
  assert.equal(outcome.finalError, null);
  assert.equal(counts.textGets, 1);
  assert.equal(counts.jsonGets, 1);
  assert.equal(counts.textCalls, 0);
  assert.equal(counts.jsonCalls, 1);
  observations.push(observation({ label: "candidate non-function text", branch: "typeof text non-function -> json fallback -> success", counts, signal: run.signal(), ...outcome }));
});

test("candidate: inherited callable text is selected and json is untouched", async () => {
  const counts = counters();
  const prototype = {
    text() { counts.textCalls += 1; return validRaw; },
  };
  const response = observedResponse(Object.assign(Object.create(prototype), {
    ok: true,
    json() { counts.jsonCalls += 1; return validPayload; },
  }), counts);
  const run = providerFor(candidateModule, response);
  const outcome = await run.capture();
  assert.equal(outcome.finalError, null);
  assert.equal(counts.textGets, 2); // method selection and invocation each read the accessor
  assert.equal(counts.jsonGets, 0);
  assert.equal(counts.textCalls, 1);
  assert.equal(counts.jsonCalls, 0);
  observations.push(observation({ label: "candidate inherited text", branch: "inherited callable text selected -> success", counts, signal: run.signal(), ...outcome }));
});

test("candidate: text accessor AbortError before deadline is mapped to timeout although signal is not aborted", async () => {
  const counts = counters();
  const response = observedResponse({
    ok: true,
    get text() { const error = abortError("getter AbortError before deadline"); counts.originalError = error; throw error; },
    json() { counts.jsonCalls += 1; return validPayload; },
  }, counts);
  const run = providerFor(candidateModule, response);
  const outcome = await run.capture();
  outcome.originalError = counts.originalError;
  assert.equal(counts.textGets, 1);
  assert.equal(counts.jsonGets, 0);
  assert.equal(counts.textCalls, 0);
  assert.equal(counts.jsonCalls, 0);
  assert.equal(run.signal().aborted, false);
  assert.equal(outcome.originalError.name, "AbortError");
  assert.deepEqual(tuple(outcome.finalError), { name: "Error", message: "AI endpoint timed out" });
  observations.push(observation({ label: "candidate accessor AbortError pre-deadline", branch: "text property getter throws before selection; catch labels it timeout (misclassified)", counts, signal: run.signal(), ...outcome }));
});

test("candidate: callable text throwing AbortError synchronously before deadline is mapped to timeout", async () => {
  const counts = counters();
  const response = observedResponse({
    ok: true,
    text() { counts.textCalls += 1; const error = abortError("text call AbortError before deadline"); counts.originalError = error; throw error; },
    json() { counts.jsonCalls += 1; return validPayload; },
  }, counts);
  const run = providerFor(candidateModule, response);
  const outcome = await run.capture();
  outcome.originalError = counts.originalError;
  assert.equal(counts.textGets, 2); // once for typeof selection, once for invocation
  assert.equal(counts.jsonGets, 0);
  assert.equal(counts.textCalls, 1);
  assert.equal(counts.jsonCalls, 0);
  assert.equal(run.signal().aborted, false);
  assert.equal(outcome.originalError.name, "AbortError");
  assert.deepEqual(tuple(outcome.finalError), { name: "Error", message: "AI endpoint timed out" });
  observations.push(observation({ label: "candidate synchronous text AbortError pre-deadline", branch: "callable text selected; synchronous throw; catch labels it timeout (misclassified provenance)", counts, signal: run.signal(), ...outcome }));
});

test("candidate: selected text pending until the actual deadline is aborted by the timer", async () => {
  const counts = counters();
  let started = false;
  let currentSignal;
  const response = observedResponse({
    ok: true,
    text() {
      counts.textCalls += 1;
      started = true;
      return new Promise((_resolve, reject) => {
        // The promise settles only in response to the actual controller deadline.
        // A generous timeout avoids relying on a brittle wall-clock equality.
        currentSignal.addEventListener("abort", () => { const error = abortError("deadline-triggered AbortError"); counts.originalError = error; reject(error); }, { once: true });
      });
    },
    json() { counts.jsonCalls += 1; return validPayload; },
  }, counts);
  const run = providerFor(candidateModule, response, 45, (signal) => { currentSignal = signal; });
  const outcome = await run.capture();
  outcome.originalError = counts.originalError;
  assert.equal(started, true);
  assert.equal(counts.textGets, 2);
  assert.equal(counts.jsonGets, 0);
  assert.equal(counts.textCalls, 1);
  assert.equal(counts.jsonCalls, 0);
  assert.equal(run.signal().aborted, true);
  assert.equal(outcome.originalError.name, "AbortError");
  assert.deepEqual(tuple(outcome.finalError), { name: "Error", message: "AI endpoint timed out" });
  observations.push(observation({ label: "candidate actual deadline", branch: "callable text selected; pending read rejected by timer abort; timeout classification is genuine", counts, signal: run.signal(), ...outcome }));
});

test("baseline: json is resolved unconditionally even when text is callable", async () => {
  const counts = counters();
  const response = observedResponse({
    ok: true,
    text() { counts.textCalls += 1; return validRaw; },
    json() { counts.jsonCalls += 1; return validPayload; },
  }, counts);
  const run = providerFor(baselineModule, response);
  const outcome = await run.capture();
  assert.equal(outcome.finalError, null);
  assert.equal(counts.textGets, 0);
  assert.equal(counts.jsonGets, 1);
  assert.equal(counts.textCalls, 0);
  assert.equal(counts.jsonCalls, 1);
  observations.push(observation({ label: "baseline json resolution control", branch: "baseline bypasses text lookup and unconditionally selects json -> success", counts, signal: run.signal(), ...outcome }));
});

test("evidence summary: all observations and pinned module hashes are emitted", () => {
  assert.equal(observations.length, 7);
  console.log("BODY_METHOD_OBSERVATIONS " + JSON.stringify(observations));
  assert.match(candidatePin.sha256, /^[a-f0-9]{64}$/);
  assert.match(baselinePin.sha256, /^[a-f0-9]{64}$/);
});

test.after(() => {
  baselinePin.cleanup();
  candidatePin.cleanup();
});
