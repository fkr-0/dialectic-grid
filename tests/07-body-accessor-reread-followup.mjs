import test from "node:test";
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { execFileSync } from "node:child_process";
import { mkdtemp, writeFile, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { pathToFileURL } from "node:url";

const BASELINE = "25b4265de3afcd0847f22a4fe389b73e6662857a";
const CANDIDATE = "7f07e440acdb1cd5dc9b975ec1f69b23424e27e5";
const EXPECTED = {
  baseline: "9d6b96d5474416766125f3b5e5e25a5873a73a0c125e8086223b1c60afc5466c",
  candidate: "3a2ac5de0c09c6eff436cbce2c9cb14a33b636e84c15d2dc3fa3517054ec57e9",
};
const RESPONSE_BODY = JSON.stringify({ choices: [{ message: { content: "{}" } }] });
const root = new URL("../", import.meta.url);

async function loadPinnedModules() {
  const dir = await mkdtemp(join(tmpdir(), "dg07-body-accessor-"));
  try {
    const source = {};
    for (const [label, commit] of [["baseline", BASELINE], ["candidate", CANDIDATE]]) {
      const bytes = execFileSync("git", ["show", `${commit}:web/analysis.mjs`], { cwd: root });
      const digest = createHash("sha256").update(bytes).digest("hex");
      assert.equal(digest, EXPECTED[label], `${label} source SHA-256 changed`);
      const path = join(dir, `${label}-analysis.mjs`);
      await writeFile(path, bytes);
      source[label] = await import(pathToFileURL(path).href);
    }
    return source;
  } finally {
    // The imported module bytes are cached by Node; removing the temporary
    // materialization leaves the only durable additions as this test/report pair.
    await rm(dir, { recursive: true, force: true });
  }
}

const modulesPromise = loadPinnedModules();

function createResponse({ getText, json } = {}) {
  let textGets = 0;
  const calls = [];
  const response = {
    ok: true,
    json() {
      calls.push({ method: "json", thisValue: this, args: [] });
      return json ? json() : Promise.resolve(JSON.parse(RESPONSE_BODY));
    },
  };
  Object.defineProperty(response, "text", {
    configurable: false,
    enumerable: true,
    get() {
      textGets += 1;
      return getText ? getText(textGets, response, calls) : undefined;
    },
  });
  return { response, calls, get textGets() { return textGets; } };
}

async function runProvider(module, response) {
  let signal;
  const provider = module.createOpenAICompatibleProvider({
    endpoint: "http://127.0.0.1:4317/v1",
    model: "accessor-reread-test",
    timeoutMs: 5000,
    fetchImpl: async (_url, options) => {
      signal = options.signal;
      return response;
    },
  });
  try {
    const value = await provider.analyze({ snapshot: {}, localReport: { summary: "control", totals: {}, cells: [] } });
    return { value, signal, rejection: null };
  } catch (rejection) {
    return { value: null, signal, rejection };
  }
}

test("candidate stable getter control: two reads, same callable invoked once with response receiver", async () => {
  const { candidate } = await modulesPromise;
  const fn = function () {
    thisSeen.push(this);
    argsSeen.push([...arguments]);
    return Promise.resolve(RESPONSE_BODY);
  };
  const thisSeen = [];
  const argsSeen = [];
  const shaped = createResponse({ getText: () => fn });
  const outcome = await runProvider(candidate, shaped.response);

  assert.deepEqual(outcome.value, {});
  assert.equal(shaped.textGets, 2);
  assert.equal(thisSeen.length, 1);
  assert.equal(thisSeen[0], shaped.response);
  assert.deepEqual(argsSeen, [[]]);
  assert.equal(shaped.calls.length, 0);
  assert.equal(outcome.signal.aborted, false);
  assert.equal(outcome.rejection, null);
});

test("candidate second getter result wins: first callable is never invoked", async () => {
  const { candidate } = await modulesPromise;
  let firstCalls = 0;
  let secondThis;
  let secondCalls = 0;
  const first = () => { firstCalls += 1; return Promise.resolve("wrong"); };
  const second = function () {
    secondThis = this;
    secondCalls += 1;
    return Promise.resolve(RESPONSE_BODY);
  };
  const shaped = createResponse({ getText: (n) => n === 1 ? first : second });
  const outcome = await runProvider(candidate, shaped.response);

  assert.deepEqual(outcome.value, {});
  assert.equal(shaped.textGets, 2);
  assert.equal(firstCalls, 0);
  assert.equal(secondCalls, 1);
  assert.equal(secondThis, shaped.response);
  assert.equal(outcome.signal.aborted, false);
  assert.equal(outcome.rejection, null);
});

test("candidate second read returning a non-function throws at invocation, not first read", async () => {
  const { candidate } = await modulesPromise;
  let firstCalls = 0;
  const first = () => { firstCalls += 1; return Promise.resolve(RESPONSE_BODY); };
  const shaped = createResponse({ getText: (n) => n === 1 ? first : 23 });
  const outcome = await runProvider(candidate, shaped.response);

  assert.equal(shaped.textGets, 2);
  assert.equal(firstCalls, 0);
  assert.equal(outcome.rejection?.name, "TypeError");
  assert.equal(outcome.rejection?.message, "response.text is not a function");
  assert.equal(outcome.signal.aborted, false);
});

test("candidate second read returning undefined throws at invocation", async () => {
  const { candidate } = await modulesPromise;
  let firstCalls = 0;
  const first = () => { firstCalls += 1; return Promise.resolve(RESPONSE_BODY); };
  const shaped = createResponse({ getText: (n) => n === 1 ? first : undefined });
  const outcome = await runProvider(candidate, shaped.response);

  assert.equal(shaped.textGets, 2);
  assert.equal(firstCalls, 0);
  assert.equal(outcome.rejection?.name, "TypeError");
  assert.equal(outcome.rejection?.message, "response.text is not a function");
  assert.equal(outcome.signal.aborted, false);
});

test("candidate second-read getter throw propagates as the original error", async () => {
  const { candidate } = await modulesPromise;
  const secondReadError = new Error("second accessor read exploded");
  const shaped = createResponse({
    getText: (n) => {
      if (n === 1) return () => Promise.resolve(RESPONSE_BODY);
      throw secondReadError;
    },
  });
  const outcome = await runProvider(candidate, shaped.response);

  assert.equal(shaped.textGets, 2);
  assert.equal(outcome.rejection, secondReadError);
  assert.deepEqual(
    { name: outcome.rejection.name, message: outcome.rejection.message },
    { name: "Error", message: "second accessor read exploded" },
  );
  assert.equal(outcome.signal.aborted, false);
});

test("baseline success path does not read text and uses json()", async () => {
  const { baseline } = await modulesPromise;
  let jsonCalls = 0;
  const shaped = createResponse({
    getText: () => { throw new Error("baseline must not read text"); },
    json: () => {
      jsonCalls += 1;
      return Promise.resolve(JSON.parse(RESPONSE_BODY));
    },
  });
  const outcome = await runProvider(baseline, shaped.response);

  assert.deepEqual(outcome.value, {});
  assert.equal(shaped.textGets, 0);
  assert.equal(jsonCalls, 1);
  assert.equal(shaped.calls.length, 1);
  assert.equal(shaped.calls[0].method, "json");
  assert.equal(shaped.calls[0].thisValue, shaped.response);
  assert.equal(outcome.signal.aborted, false);
  assert.equal(outcome.rejection, null);
});
