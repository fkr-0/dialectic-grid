import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { test } from "node:test";

import { createOpenAICompatibleProvider as baselineProvider } from "../web/analysis.mjs";

const BASELINE_SHA = "25b4265de3afcd0847f22a4fe389b73e6662857a";
const CANDIDATE_SHA = "7f07e440acdb1cd5dc9b975ec1f69b23424e27e5";
const candidateSource = execFileSync("git", ["show", `${CANDIDATE_SHA}:web/analysis.mjs`], { encoding: "utf8" });
const candidate = await import("data:text/javascript;base64," + Buffer.from(candidateSource).toString("base64"));
const sample = {
  snapshot: { title: "abort body", rows: 1, columns: 1, revision: 0, cells: [] },
  localReport: { summary: "local", totals: {}, cells: [] },
};

function abortError(message) {
  return new DOMException(message, "AbortError");
}

function tuple(error) {
  return { name: error?.name ?? typeof error, message: String(error?.message ?? error) };
}

function responseFor(method, consumer, counters) {
  return {
    ok: true,
    status: 200,
    [method]: (...args) => {
      counters[method] += 1;
      return consumer(...args);
    },
  };
}

async function runProvider(factory, responseFactory, timeoutMs = 1000) {
  let signal;
  let fetchResolved = false;
  const counters = { text: 0, json: 0 };
  const provider = factory({
    endpoint: "http://127.0.0.1:1234/v1",
    model: "fixture",
    timeoutMs,
    fetchImpl: async (_url, options) => {
      signal = options.signal;
      const response = responseFactory(signal, counters);
      fetchResolved = true;
      return response;
    },
  });
  let thrown;
  try {
    await provider.analyze(sample);
  } catch (error) {
    thrown = error;
  }
  return {
    error: tuple(thrown),
    fetchResolved,
    bodyCalls: { ...counters },
    signalAborted: signal?.aborted ?? null,
  };
}

function report(t, label, result) {
  t.diagnostic(`${label}: ${JSON.stringify(result)}`);
}

async function makeTransportCase(factory, method) {
  let bodySignalAborted = null;
  let bodyError = null;
  const result = await runProvider(factory, (signal, counters) => responseFor(method, async () => {
    bodySignalAborted = signal.aborted;
    bodyError = abortError("body transport cancelled");
    throw bodyError;
  }, counters));
  return { ...result, bodyPath: `response.${method}()`, bodyError: tuple(bodyError), bodySignalAborted };
}

async function makeTimerCase(factory, method) {
  let bodySignalAborted = null;
  let bodyError = null;
  let bodyEntered = false;
  const result = await runProvider(factory, (signal, counters) => responseFor(method, () => {
    bodyEntered = true;
    return new Promise((_resolve, reject) => {
      const rejectOnAbort = () => {
        bodySignalAborted = signal.aborted;
        bodyError = abortError("body read rejected after deadline abort");
        reject(bodyError);
      };
      if (signal.aborted) rejectOnAbort();
      else signal.addEventListener("abort", rejectOnAbort, { once: true });
    });
  }, counters), 25);
  return { ...result, bodyPath: `response.${method}()`, bodyEntered, bodyError: tuple(bodyError), bodySignalAborted };
}

test("candidate response.text transport AbortError is observed before deadline", async (t) => {
  const result = await makeTransportCase(candidate.createOpenAICompatibleProvider, "text");
  report(t, "candidate text transport", result);
  assert.equal(result.fetchResolved, true);
  assert.equal(result.bodyCalls.text, 1);
  assert.equal(result.bodyCalls.json, 0);
  assert.deepEqual(result.bodyError, { name: "AbortError", message: "body transport cancelled" });
  assert.equal(result.bodySignalAborted, false);
  assert.deepEqual(result.error, { name: "Error", message: "AI endpoint timed out" });
  assert.equal(result.signalAborted, false);
});

test("candidate response.text waits until real deadline abort then rejects", async (t) => {
  const result = await makeTimerCase(candidate.createOpenAICompatibleProvider, "text");
  report(t, "candidate text timer", result);
  assert.equal(result.fetchResolved, true);
  assert.equal(result.bodyEntered, true);
  assert.equal(result.bodyCalls.text, 1);
  assert.equal(result.bodyCalls.json, 0);
  assert.deepEqual(result.bodyError, { name: "AbortError", message: "body read rejected after deadline abort" });
  assert.equal(result.bodySignalAborted, true);
  assert.deepEqual(result.error, { name: "Error", message: "AI endpoint timed out" });
  assert.equal(result.signalAborted, true);
});

test("candidate json-only compatibility fallback body AbortError is pre-deadline", async (t) => {
  const result = await makeTransportCase(candidate.createOpenAICompatibleProvider, "json");
  report(t, "candidate json fallback transport", result);
  assert.equal(result.fetchResolved, true);
  assert.equal(result.bodyPath, "response.json()");
  assert.equal(result.bodyCalls.text, 0);
  assert.equal(result.bodyCalls.json, 1);
  assert.deepEqual(result.bodyError, { name: "AbortError", message: "body transport cancelled" });
  assert.equal(result.bodySignalAborted, false);
  assert.deepEqual(result.error, { name: "Error", message: "AI endpoint timed out" });
  assert.equal(result.signalAborted, false);
});

test("baseline response.json transport AbortError is observed before deadline", async (t) => {
  const result = await makeTransportCase(baselineProvider, "json");
  report(t, "baseline json transport", result);
  assert.equal(result.fetchResolved, true);
  assert.equal(result.bodyCalls.text, 0);
  assert.equal(result.bodyCalls.json, 1);
  assert.deepEqual(result.bodyError, { name: "AbortError", message: "body transport cancelled" });
  assert.equal(result.bodySignalAborted, false);
  assert.deepEqual(result.error, { name: "Error", message: "AI endpoint timed out" });
  assert.equal(result.signalAborted, false);
});

test("baseline response.json waits until real deadline abort then rejects", async (t) => {
  const result = await makeTimerCase(baselineProvider, "json");
  report(t, "baseline json timer", result);
  assert.equal(result.fetchResolved, true);
  assert.equal(result.bodyEntered, true);
  assert.equal(result.bodyCalls.text, 0);
  assert.equal(result.bodyCalls.json, 1);
  assert.deepEqual(result.bodyError, { name: "AbortError", message: "body read rejected after deadline abort" });
  assert.equal(result.bodySignalAborted, true);
  assert.deepEqual(result.error, { name: "Error", message: "AI endpoint timed out" });
  assert.equal(result.signalAborted, true);
});

test("candidate non-AbortError text-body rejection remains a non-timeout error", async (t) => {
  const result = await runProvider(candidate.createOpenAICompatibleProvider, (signal, counters) => responseFor("text", async () => {
    assert.equal(signal.aborted, false);
    throw new TypeError("body stream reset");
  }, counters));
  report(t, "candidate non-AbortError control", { ...result, bodyPath: "response.text()" });
  assert.equal(result.fetchResolved, true);
  assert.equal(result.bodyCalls.text, 1);
  assert.deepEqual(result.error, { name: "TypeError", message: "body stream reset" });
  assert.equal(result.signalAborted, false);
});
