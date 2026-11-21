import { test } from "node:test";
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { spawnSync } from "node:child_process";

const BASELINE = "25b4265de3afcd0847f22a4fe389b73e6662857a";
const CANDIDATE = "7f07e440acdb1cd5dc9b975ec1f69b23424e27e5";
const SOURCE_PATH = "web/analysis.mjs";

async function loadPinned(revision) {
  const result = spawnSync("git", ["show", `${revision}:${SOURCE_PATH}`], {
    encoding: "utf8",
    maxBuffer: 8 * 1024 * 1024,
  });
  assert.equal(result.status, 0, `git show ${revision}:${SOURCE_PATH}: ${result.stderr}`);
  const source = result.stdout;
  const sha256 = createHash("sha256").update(source).digest("hex");
  const url = `data:text/javascript;base64,${Buffer.from(source).toString("base64")}`;
  return { module: await import(url), sha256 };
}

const [baseline, candidate] = await Promise.all([
  loadPinned(BASELINE),
  loadPinned(CANDIDATE),
]);

assert.equal(baseline.sha256, "9d6b96d5474416766125f3b5e5e25a5873a73a0c125e8086223b1c60afc5466c");
assert.equal(candidate.sha256, "3a2ac5de0c09c6eff436cbce2c9cb14a33b636e84c15d2dc3fa3517054ec57e9");

const snapshot = Object.freeze({
  title: "Descriptor fixture", rows: 1, columns: 1, revision: 0,
  cells: [{ thesis: "A claim", antithesis: "A counterclaim", synthesis: "" }],
});
const localReport = Object.freeze({ summary: "local", totals: {}, cells: [] });
const jsonPayload = { choices: [{ message: { content: JSON.stringify({ result: "ok" }) } }] };

function responseHarness(jsonDescriptor) {
  const trace = {
    textGets: 0,
    textCalls: 0,
    jsonGets: 0,
    jsonCalls: 0,
    getterReceiverIsResponse: null,
    receiverIsResponse: null,
    events: [],
    signal: null,
    originalError: null,
    finalError: null,
  };
  let response;
  const proto = Object.create(null);
  response = Object.create(proto);
  Object.defineProperty(response, "json", {
    configurable: true,
    enumerable: true,
    get: jsonDescriptor(trace, () => response),
  });
  assert.equal(Object.hasOwn(response, "json"), true);
  Object.defineProperty(response, "ok", { value: true, enumerable: true });
  Object.defineProperty(response, "text", {
    configurable: true,
    enumerable: true,
    get() {
      trace.textGets++;
      trace.events.push("get text");
      return "non-callable text property";
    },
  });
  return { response, trace };
}

function inheritedDataHarness() {
  const trace = {
    textGets: 0, textCalls: 0, jsonGets: 0, jsonCalls: 0,
    receiverIsResponse: null, events: [], signal: null,
    originalError: null, finalError: null,
  };
  let response;
  const proto = Object.create(null);
  Object.defineProperty(proto, "json", {
    configurable: true,
    enumerable: true,
    writable: true,
    value: function json() {
      trace.jsonCalls++;
      trace.receiverIsResponse = this === response;
      trace.events.push("call inherited data json");
      return jsonPayload;
    },
  });
  const target = Object.create(proto);
  Object.defineProperty(target, "ok", { value: true, enumerable: true });
  Object.defineProperty(target, "text", {
    configurable: true,
    enumerable: true,
    get() {
      trace.textGets++;
      trace.events.push("get text");
      return "non-callable text property";
    },
  });
  response = new Proxy(target, {
    get(object, property, receiver) {
      if (property === "json") {
        trace.jsonGets++;
        trace.events.push("get inherited json");
      }
      return Reflect.get(object, property, receiver);
    },
  });
  assert.equal(Object.hasOwn(proto, "json"), true);
  assert.equal(Object.hasOwn(target, "json"), false);
  return { response, trace };
}

function accessorCallable(trace, getResponse) {
  return function getJson() {
    trace.jsonGets++;
    trace.getterReceiverIsResponse = this === getResponse();
    trace.events.push("get own json accessor");
    return function json() {
      trace.jsonCalls++;
      trace.receiverIsResponse = this === getResponse();
      trace.events.push("call accessor json");
      return jsonPayload;
    };
  };
}

function accessorNonCallable(trace, getResponse) {
  return function getJson() {
    trace.jsonGets++;
    trace.getterReceiverIsResponse = this === getResponse();
    trace.events.push("get non-callable json accessor");
    return 41;
  };
}

function accessorThrowsAbort(trace, getResponse) {
  return function getJson() {
    trace.jsonGets++;
    trace.getterReceiverIsResponse = this === getResponse();
    trace.events.push("get throwing json accessor");
    const error = new Error("descriptor abort before deadline");
    error.name = "AbortError";
    trace.originalError = { name: error.name, message: error.message };
    throw error;
  };
}

async function execute(mod, descriptor) {
  return executeWithHarness(mod, responseHarness(descriptor));
}

async function executeInherited(mod) {
  return executeWithHarness(mod, inheritedDataHarness());
}

async function executeWithHarness(mod, { response, trace }) {
  const provider = mod.createOpenAICompatibleProvider({
    endpoint: "https://provider.example/v1",
    model: "descriptor-test",
    timeoutMs: 30000,
    fetchImpl: async (_url, options) => {
      trace.events.push("fetch resolved");
      trace.signal = options.signal;
      return response;
    },
  });
  try {
    const value = await provider.analyze({ snapshot, localReport });
    trace.result = value;
  } catch (error) {
    trace.originalError ??= { name: error.name, message: error.message };
    trace.finalError = { name: error.name, message: error.message };
  }
  trace.signalAborted = trace.signal?.aborted ?? null;
  return trace;
}

function compareJsonResolution(candidateTrace, baselineTrace) {
  assert.deepEqual(candidateTrace.result, { result: "ok" });
  assert.deepEqual(baselineTrace.result, { result: "ok" });
  assert.equal(candidateTrace.textGets, 1, "candidate probes non-callable text once to select fallback");
  assert.equal(baselineTrace.textGets, 0, "baseline resolves json() without probing text");
  for (const trace of [candidateTrace, baselineTrace]) {
    assert.equal(trace.jsonGets, 1);
    assert.equal(trace.jsonCalls, 1);
    assert.equal(trace.receiverIsResponse, true, "json() receives response as this");
    assert.equal(trace.signalAborted, false);
  }
}

test("inherited callable json is read once and invoked with the response receiver", async () => {
  const c = await executeInherited(candidate.module);
  const b = await executeInherited(baseline.module);
  compareJsonResolution(c, b);
  assert.deepEqual(c.events, ["fetch resolved", "get text", "get inherited json", "call inherited data json"]);
  assert.deepEqual(b.events, ["fetch resolved", "get inherited json", "call inherited data json"]);
});

test("accessor-returned callable json preserves getter timing and this binding", async () => {
  const c = await execute(candidate.module, accessorCallable);
  const b = await execute(baseline.module, accessorCallable);
  compareJsonResolution(c, b);
  assert.equal(c.getterReceiverIsResponse, true);
  assert.equal(b.getterReceiverIsResponse, true);
  assert.deepEqual(c.events, ["fetch resolved", "get text", "get own json accessor", "call accessor json"]);
  assert.deepEqual(b.events, ["fetch resolved", "get own json accessor", "call accessor json"]);
});

test("accessor-returned non-callable json is fetched once then fails at invocation", async () => {
  const c = await execute(candidate.module, accessorNonCallable);
  const b = await execute(baseline.module, accessorNonCallable);
  for (const trace of [c, b]) {
    assert.equal(trace.jsonGets, 1);
    assert.equal(trace.jsonCalls, 0);
    assert.equal(trace.getterReceiverIsResponse, true);
    assert.equal(trace.finalError?.name, "TypeError");
    assert.equal(trace.finalError?.message, "response.json is not a function");
    assert.deepEqual(trace.originalError, trace.finalError);
    assert.equal(trace.signalAborted, false);
  }
  assert.equal(c.textGets, 1);
  assert.equal(b.textGets, 0);
  assert.deepEqual(c.events, ["fetch resolved", "get text", "get non-callable json accessor"]);
  assert.deepEqual(b.events, ["fetch resolved", "get non-callable json accessor"]);
});

test("pre-deadline AbortError from the json accessor maps identically in candidate fallback and baseline", async () => {
  const c = await execute(candidate.module, accessorThrowsAbort);
  const b = await execute(baseline.module, accessorThrowsAbort);
  for (const trace of [c, b]) {
    assert.deepEqual(trace.originalError, {
      name: "AbortError",
      message: "descriptor abort before deadline",
    });
    assert.deepEqual(trace.finalError, {
      name: "Error",
      message: "AI endpoint timed out",
    });
    assert.equal(trace.jsonGets, 1);
    assert.equal(trace.jsonCalls, 0);
    assert.equal(trace.getterReceiverIsResponse, true);
    assert.equal(trace.signalAborted, false, "the AbortError is not evidence that the timeout signal fired");
  }
  assert.equal(c.textGets, 1);
  assert.equal(b.textGets, 0);
  assert.deepEqual(c.events, ["fetch resolved", "get text", "get throwing json accessor"]);
  assert.deepEqual(b.events, ["fetch resolved", "get throwing json accessor"]);
});
