// tests/07-body-async-abort-provenance-followup.mjs
// Deterministic asynchronous response-body rejection provenance probes.
// Imports both implementation snapshots directly from their pinned Git objects.

import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { execFileSync } from "node:child_process";
import { mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import test from "node:test";

const BASELINE_COMMIT = "25b4265de3afcd0847f22a4fe389b73e6662857a";
const CANDIDATE_COMMIT = "7f07e440acdb1cd5dc9b975ec1f69b23424e27e5";
const MODULE_PATH = "web/analysis.mjs";
const EXPECTED_SHA256 = {
  baseline: "9d6b96d5474416766125f3b5e5e25a5873a73a0c125e8086223b1c60afc5466c",
  candidate: "3a2ac5de0c09c6eff436cbce2c9cb14a33b636e84c15d2dc3fa3517054ec57e9",
};

function gitObject(commit, path) {
  return execFileSync("git", ["show", commit + ":" + path], {
    encoding: "utf8",
    stdio: ["ignore", "pipe", "pipe"],
  });
}

async function importPinnedModules() {
  const directory = await mkdtemp(join(tmpdir(), "dg07-body-async-abort-"));
  const loaded = {};
  try {
    for (const [name, commit] of Object.entries({
      baseline: BASELINE_COMMIT,
      candidate: CANDIDATE_COMMIT,
    })) {
      const source = gitObject(commit, MODULE_PATH);
      const sha256 = createHash("sha256").update(source).digest("hex");
      assert.equal(sha256, EXPECTED_SHA256[name], name + " Git-object SHA-256 changed");
      const filename = join(directory, name + "-analysis.mjs");
      await writeFile(filename, source, "utf8");
      loaded[name] = {
        module: await import(pathToFileURL(filename).href),
        sha256,
        sourceRef: commit + ":" + MODULE_PATH,
      };
    }
    return loaded;
  } finally {
    // Imported ESM modules remain usable after unlinking their source file.
    // Keep the directory until each test module is loaded, then remove it below.
    loaded.cleanup = () => rm(directory, { recursive: true, force: true });
  }
}

const pinned = await importPinnedModules();

const snapshot = {
  title: "Async body AbortError provenance",
  rows: 1,
  columns: 1,
  revision: 1,
  cells: [{
    thesis: "A deterministic body read is under test.",
    antithesis: "The promise rejects before the configured deadline.",
    synthesis: "The signal must remain un-aborted at rejection time.",
  }],
};
const localReport = {
  summary: "Local report fixture.",
  totals: { cells: 1 },
  cells: [{ coordinate: { row: 1, column: 1 }, strength: {}, structure: {}, fallacies: [] }],
};

function errorTuple(error) {
  return {
    name: error?.name ?? null,
    message: error?.message ?? String(error),
    constructor: error?.constructor?.name ?? null,
  };
}

async function runBodyRejection({ implementation, method, error }) {
  const propertyGets = { text: 0, json: 0 };
  const calls = { text: 0, json: 0 };
  let signal;
  let signalAbortedAtRejection = null;
  let rejectionSource = null;

  const rejectOnNextMicrotask = (selectedMethod) => new Promise((resolve, reject) => {
    queueMicrotask(() => {
      rejectionSource = "queueMicrotask from response." + selectedMethod + "()";
      signalAbortedAtRejection = signal?.aborted ?? null;
      reject(error);
    });
  });

  const response = { ok: true };
  Object.defineProperty(response, "text", {
    configurable: true,
    get() {
      propertyGets.text += 1;
      if (method === "text") {
        return () => {
          calls.text += 1;
          return rejectOnNextMicrotask("text");
        };
      }
      return undefined;
    },
  });
  Object.defineProperty(response, "json", {
    configurable: true,
    get() {
      propertyGets.json += 1;
      return () => {
        calls.json += 1;
        return rejectOnNextMicrotask("json");
      };
    },
  });

  const provider = implementation.createOpenAICompatibleProvider({
    endpoint: "https://provider.invalid/v1",
    model: "abort-provenance-test",
    timeoutMs: 60000,
    fetchImpl: async (_url, options) => {
      signal = options.signal;
      return response;
    },
  });

  let finalError;
  try {
    await provider.analyze({ snapshot, localReport });
    assert.fail("provider unexpectedly resolved");
  } catch (caught) {
    finalError = caught;
  }

  return {
    propertyGets,
    calls,
    signalAborted: signal.aborted,
    signalAbortedAtRejection,
    rejectionSource,
    originalError: errorTuple(error),
    finalError: errorTuple(finalError),
    originalErrorReferencePreserved: finalError === error,
    finalErrorObject: finalError,
  };
}

function diagnostic(t, observation) {
  const { finalErrorObject, ...publicObservation } = observation;
  t.diagnostic(JSON.stringify(publicObservation));
}

test("candidate selected text() async AbortError rejects before deadline with signal still live", async (t) => {
  const original = Object.assign(new Error("synthetic text stream abort"), { name: "AbortError" });
  const result = await runBodyRejection({
    implementation: pinned.candidate.module,
    method: "text",
    error: original,
  });

  assert.deepEqual(result.propertyGets, { text: 2, json: 0 });
  assert.deepEqual(result.calls, { text: 1, json: 0 });
  assert.equal(result.signalAbortedAtRejection, false);
  assert.equal(result.signalAborted, false);
  assert.equal(result.rejectionSource, "queueMicrotask from response.text()");
  assert.deepEqual(result.originalError, {
    name: "AbortError",
    message: "synthetic text stream abort",
    constructor: "Error",
  });
  assert.deepEqual(result.finalError, {
    name: "Error",
    message: "AI endpoint timed out",
    constructor: "Error",
  });
  assert.equal(result.originalErrorReferencePreserved, false);
  diagnostic(t, result);
});

test("candidate json() fallback async AbortError rejects before deadline with signal still live", async (t) => {
  const original = Object.assign(new Error("synthetic fallback JSON abort"), { name: "AbortError" });
  const result = await runBodyRejection({
    implementation: pinned.candidate.module,
    method: "json",
    error: original,
  });

  assert.deepEqual(result.propertyGets, { text: 1, json: 1 });
  assert.deepEqual(result.calls, { text: 0, json: 1 });
  assert.equal(result.signalAbortedAtRejection, false);
  assert.equal(result.signalAborted, false);
  assert.equal(result.rejectionSource, "queueMicrotask from response.json()");
  assert.deepEqual(result.originalError, {
    name: "AbortError",
    message: "synthetic fallback JSON abort",
    constructor: "Error",
  });
  assert.deepEqual(result.finalError, {
    name: "Error",
    message: "AI endpoint timed out",
    constructor: "Error",
  });
  assert.equal(result.originalErrorReferencePreserved, false);
  diagnostic(t, result);
});

test("baseline json() async AbortError control also maps by error name before deadline", async (t) => {
  const original = Object.assign(new Error("baseline synthetic JSON abort"), { name: "AbortError" });
  const result = await runBodyRejection({
    implementation: pinned.baseline.module,
    method: "json",
    error: original,
  });

  assert.deepEqual(result.propertyGets, { text: 0, json: 1 });
  assert.deepEqual(result.calls, { text: 0, json: 1 });
  assert.equal(result.signalAbortedAtRejection, false);
  assert.equal(result.signalAborted, false);
  assert.equal(result.rejectionSource, "queueMicrotask from response.json()");
  assert.deepEqual(result.originalError, {
    name: "AbortError",
    message: "baseline synthetic JSON abort",
    constructor: "Error",
  });
  assert.deepEqual(result.finalError, {
    name: "Error",
    message: "AI endpoint timed out",
    constructor: "Error",
  });
  assert.equal(result.originalErrorReferencePreserved, false);
  diagnostic(t, result);
});

test("candidate non-AbortError async body rejection is preserved unchanged", async (t) => {
  const original = new TypeError("synthetic body decoder failure");
  const result = await runBodyRejection({
    implementation: pinned.candidate.module,
    method: "text",
    error: original,
  });

  assert.deepEqual(result.propertyGets, { text: 2, json: 0 });
  assert.deepEqual(result.calls, { text: 1, json: 0 });
  assert.equal(result.signalAbortedAtRejection, false);
  assert.equal(result.signalAborted, false);
  assert.equal(result.rejectionSource, "queueMicrotask from response.text()");
  assert.deepEqual(result.originalError, {
    name: "TypeError",
    message: "synthetic body decoder failure",
    constructor: "TypeError",
  });
  assert.deepEqual(result.finalError, result.originalError);
  assert.equal(result.originalErrorReferencePreserved, true);
  diagnostic(t, result);
});

test("pinned module provenance matches the recorded Git-object refs and hashes", (t) => {
  assert.equal(pinned.baseline.sourceRef, BASELINE_COMMIT + ":" + MODULE_PATH);
  assert.equal(pinned.candidate.sourceRef, CANDIDATE_COMMIT + ":" + MODULE_PATH);
  assert.equal(pinned.baseline.sha256, EXPECTED_SHA256.baseline);
  assert.equal(pinned.candidate.sha256, EXPECTED_SHA256.candidate);
  t.diagnostic(JSON.stringify({
    baseline: { sourceRef: pinned.baseline.sourceRef, sha256: pinned.baseline.sha256 },
    candidate: { sourceRef: pinned.candidate.sourceRef, sha256: pinned.candidate.sha256 },
  }));
});

await pinned.cleanup();
