import { test } from "node:test";
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { createOpenAICompatibleProvider as createBaselineProvider } from "../web/analysis.mjs";

const SOURCE_ROOT = "/home/user/code/dialectic-grid";
const CANDIDATE_SHA = "7f07e440acdb1cd5dc9b975ec1f69b23424e27e5";
const BASELINE_SHA = "25b4265de3afcd0847f22a4fe389b73e6662857a";
const BASELINE_PATH = fileURLToPath(new URL("../web/analysis.mjs", import.meta.url));
const baselineSource = readFileSync(BASELINE_PATH);
const candidateSource = execFileSync("git", [
  "-C", SOURCE_ROOT, "show", CANDIDATE_SHA + ":web/analysis.mjs",
], { encoding: "utf8" });
const sha256 = (value) => createHash("sha256").update(value).digest("hex");

assert.equal(sha256(baselineSource), "9d6b96d5474416766125f3b5e5e25a5873a73a0c125e8086223b1c60afc5466c");
assert.equal(sha256(candidateSource), "3a2ac5de0c09c6eff436cbce2c9cb14a33b636e84c15d2dc3fa3517054ec57e9");

const candidateModule = await import(
  "data:text/javascript;base64," + Buffer.from(candidateSource).toString("base64")
);
const snapshot = Object.freeze({
  title: "Partial stream provenance fixture",
  rows: 1,
  columns: 1,
  revision: 0,
  cells: [{ thesis: "A complete source is required.", antithesis: "Transport may fail.", synthesis: "" }],
});
const localReport = { summary: "local", totals: {}, cells: [] };
const contentObject = {
  summary: "bounded advisory",
  unsupportedClaims: [],
  fallacies: [],
  counterarguments: [],
  evidenceAssessment: [],
  strengtheningSuggestions: [],
};
const completeBody = Buffer.from(JSON.stringify({
  choices: [{ message: { content: JSON.stringify(contentObject) } }],
}));

function errorTuple(error) {
  if (!error) return null;
  return {
    name: error.name ?? null,
    message: error.message ?? String(error),
    constructor: error.constructor?.name ?? null,
    code: error.code ?? null,
  };
}

function makeHarness(module, method, chunks, { timeoutMs = 5000, closeAfterChunks = false } = {}) {
  const observation = {
    chunkCount: 0,
    eof: false,
    bodyPath: null,
    originalErrorTuple: null,
    providerErrorTuple: null,
    signalAbortedAtFailure: null,
    consumedBytePrefixHex: "",
    consumedBytePrefixUtf8: "",
  };
  let streamController;
  let nextChunk = 0;
  const consumedChunks = [];
  let resolvePrefixConsumed;
  const prefixConsumed = new Promise((resolve) => { resolvePrefixConsumed = resolve; });
  let prefixConsumedOnce = false;
  let signal;

  const fetchImpl = async (_url, init) => {
    signal = init.signal;
    const stream = new ReadableStream({
      start(controller) { streamController = controller; },
      pull(controller) {
        // With the default high-water mark of one, the next pull is demand from
        // the body consumer and proves the previously enqueued chunk was read.
        if (nextChunk > consumedChunks.length) consumedChunks.push(chunks[nextChunk - 1]);
        if (nextChunk < chunks.length) {
          controller.enqueue(chunks[nextChunk]);
          observation.chunkCount += 1;
          nextChunk += 1;
          return;
        }
        const prefix = Buffer.concat(consumedChunks);
        observation.consumedBytePrefixHex = prefix.toString("hex");
        observation.consumedBytePrefixUtf8 = prefix.toString("utf8");
        if (!prefixConsumedOnce) {
          prefixConsumedOnce = true;
          resolvePrefixConsumed();
        }
        if (closeAfterChunks) {
          controller.close();
          observation.eof = true;
          return;
        }
        return new Promise(() => {});
      },
    });
    const response = new Response(stream, { status: 200 });
    const nativeMethod = response[method].bind(response);
    response[method] = async (...args) => {
      observation.bodyPath = method;
      try {
        return await nativeMethod(...args);
      } catch (error) {
        observation.originalErrorTuple = errorTuple(error);
        observation.signalAbortedAtFailure = signal.aborted;
        const prefix = Buffer.concat(consumedChunks);
        observation.consumedBytePrefixHex = prefix.toString("hex");
        observation.consumedBytePrefixUtf8 = prefix.toString("utf8");
        throw error;
      }
    };
    signal.addEventListener("abort", () => {
      // The deadline case uses the provider's AbortController signal and its
      // actual timeout. No test-side timer or hand-thrown timeout is involved.
      try { streamController.error(signal.reason); } catch { /* already closed */ }
    }, { once: true });
    return response;
  };

  const provider = module.createOpenAICompatibleProvider({
    endpoint: "https://provider.example/v1",
    model: "fixture",
    fetchImpl,
    timeoutMs,
  });
  const pending = provider.analyze({ snapshot, localReport }).then(
    (value) => ({ value }),
    (error) => {
      observation.providerErrorTuple = errorTuple(error);
      return { error };
    },
  );

  return {
    pending,
    observation,
    prefixConsumed,
    failTransport(reason) {
      try { streamController.error(reason); } catch { /* already closed */ }
    },
    get signal() { return signal; },
  };
}

function assertAbortObservation(t, harness, { method, chunks, signalAborted }) {
  const { observation: seen } = harness;
  assert.equal(seen.bodyPath, method);
  assert.equal(seen.chunkCount, chunks.length);
  assert.equal(seen.eof, false);
  assert.equal(seen.signalAbortedAtFailure, signalAborted);
  assert.equal(seen.consumedBytePrefixHex, Buffer.concat(chunks).toString("hex"));
  assert.equal(Buffer.from(seen.consumedBytePrefixHex, "hex").toString("utf8"), seen.consumedBytePrefixUtf8);
  assert.equal(seen.originalErrorTuple.name, "AbortError");
  assert.equal(seen.originalErrorTuple.constructor, "DOMException");
  assert.equal(seen.providerErrorTuple.name, "Error");
  assert.equal(seen.providerErrorTuple.message, "AI endpoint timed out");
  t.diagnostic(JSON.stringify(seen));
}

const partialJsonPrefix = Buffer.from('{"choices":[{"message":{"content":"incomplete');
const preDeadlineTransportAbort = () => new DOMException("transport reset after prefix", "AbortError");

test("baseline response.json preserves a partial JSON prefix before pre-deadline AbortError", async (t) => {
  const chunks = [partialJsonPrefix];
  const harness = makeHarness({ createOpenAICompatibleProvider: createBaselineProvider }, "json", chunks);
  await harness.prefixConsumed;
  assert.equal(harness.signal.aborted, false);
  harness.failTransport(preDeadlineTransportAbort());
  const result = await harness.pending;
  assert.equal(result.error?.message, "AI endpoint timed out");
  assertAbortObservation(t, harness, { method: "json", chunks, signalAborted: false });
});

test("candidate response.text preserves partial bytes before pre-deadline AbortError", async (t) => {
  const chunks = [partialJsonPrefix];
  const harness = makeHarness(candidateModule, "text", chunks);
  await harness.prefixConsumed;
  assert.equal(harness.signal.aborted, false);
  harness.failTransport(preDeadlineTransportAbort());
  const result = await harness.pending;
  assert.equal(result.error?.message, "AI endpoint timed out");
  assertAbortObservation(t, harness, { method: "text", chunks, signalAborted: false });
});

test("baseline response.json maps a real deadline AbortError after a partial chunk", async (t) => {
  const chunks = [partialJsonPrefix];
  const harness = makeHarness({ createOpenAICompatibleProvider: createBaselineProvider }, "json", chunks, { timeoutMs: 80 });
  const result = await harness.pending;
  await harness.prefixConsumed;
  assert.equal(result.error?.message, "AI endpoint timed out");
  assert.equal(harness.signal.aborted, true);
  assertAbortObservation(t, harness, { method: "json", chunks, signalAborted: true });
});

test("candidate response.text maps a real deadline AbortError after a partial chunk", async (t) => {
  const chunks = [partialJsonPrefix];
  const harness = makeHarness(candidateModule, "text", chunks, { timeoutMs: 80 });
  const result = await harness.pending;
  await harness.prefixConsumed;
  assert.equal(result.error?.message, "AI endpoint timed out");
  assert.equal(harness.signal.aborted, true);
  assertAbortObservation(t, harness, { method: "text", chunks, signalAborted: true });
});

test("candidate response.text handles a UTF-8 code point split across chunks before transport abort", async (t) => {
  const bytes = Buffer.from('{"choices":[{"message":{"content":"café');
  const marker = Buffer.from("é");
  const splitAt = bytes.indexOf(marker) + 1;
  const chunks = [bytes.subarray(0, splitAt), bytes.subarray(splitAt)];
  assert.equal(chunks[0].at(-1), 0xc3);
  assert.equal(chunks[1][0], 0xa9);
  const harness = makeHarness(candidateModule, "text", chunks);
  await harness.prefixConsumed;
  assert.equal(harness.signal.aborted, false);
  harness.failTransport(preDeadlineTransportAbort());
  const result = await harness.pending;
  assert.equal(result.error?.message, "AI endpoint timed out");
  assertAbortObservation(t, harness, { method: "text", chunks, signalAborted: false });
  assert.equal(harness.observation.chunkCount, 2);
  assert.ok(harness.observation.consumedBytePrefixUtf8.endsWith("café"));
});

test("complete response reaches EOF and both body paths return equivalent JSON", async (t) => {
  const rows = [];
  for (const [label, module, method] of [
    ["baseline", { createOpenAICompatibleProvider: createBaselineProvider }, "json"],
    ["candidate", candidateModule, "text"],
  ]) {
    const harness = makeHarness(module, method, [completeBody], { closeAfterChunks: true });
    const result = await harness.pending;
    assert.equal(result.error, undefined, label);
    assert.deepEqual(result.value, contentObject, label);
    assert.equal(harness.observation.bodyPath, method, label);
    assert.equal(harness.observation.chunkCount, 1, label);
    assert.equal(harness.observation.eof, true, label);
    assert.equal(harness.observation.signalAbortedAtFailure, null, label);
    assert.equal(harness.observation.consumedBytePrefixHex, completeBody.toString("hex"), label);
    rows.push({ label, ...harness.observation });
  }
  t.diagnostic(JSON.stringify(rows));
});
