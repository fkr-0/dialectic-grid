import { test, after } from "node:test";
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { execFileSync } from "node:child_process";

const BASELINE_SHA = "25b4265de3afcd0847f22a4fe389b73e6662857a";
const CANDIDATE_SHA = "7f07e440acdb1cd5dc9b975ec1f69b23424e27e5";
const evidence = [];

function readModule(sha) {
  const source = execFileSync("git", ["show", `${sha}:web/analysis.mjs`], {
    cwd: process.cwd(),
    encoding: "utf8",
    maxBuffer: 4 * 1024 * 1024,
  });
  const sha256 = createHash("sha256").update(source).digest("hex");
  const url = `data:text/javascript;base64,${Buffer.from(source).toString("base64")}`;
  return import(url).then((module) => ({ module, sha256 }));
}

// Load immutable source blobs directly from the pinned Git objects.
const [candidateSource, baselineSource] = await Promise.all([
  readModule(CANDIDATE_SHA),
  readModule(BASELINE_SHA),
]);

const scenarios = {
  candidate: { label: "candidate response.text()", source: candidateSource },
  baseline: { label: "baseline response.json()", source: baselineSource },
};
const outerBody = JSON.stringify({
  choices: [{ message: { content: JSON.stringify({ summary: "native Response consumed" }) } }],
});
const localInput = {
  snapshot: { title: "reader lifecycle fixture", rows: 0, columns: 0, revision: 0, cells: [] },
  localReport: { summary: "local fixture", totals: {}, cells: [] },
};

function tuple(error) {
  return [error?.name ?? typeof error, error?.message ?? String(error)];
}

async function run(mode, scenario) {
  const entry = scenarios[mode];
  const observations = [];
  const provider = entry.source.module.createOpenAICompatibleProvider({
    endpoint: "https://provider.invalid/v1",
    model: "native-reader-fixture",
    timeoutMs: scenario === "deadline" ? 25 : 1000,
    // The adapter returns a local WHATWG Response and never invokes fetch.
    fetchImpl: async (_url, init) => {
      const signal = init.signal;
      const record = {
        mode,
        reader: entry.label,
        moduleSha256: entry.source.sha256,
        beforeConsumption: null,
        atPull: null,
        atError: null,
        afterSettlement: null,
        methods: { text: 0, json: 0 },
        cancelCalls: [],
        providerError: null,
        result: null,
        signalAtError: null,
      };
      observations.push(record);
      let response;
      const stream = new ReadableStream({
        start(controller) {
          if (scenario === "deadline") {
            signal.addEventListener("abort", () => {
              record.signalAtError = signal.aborted;
              record.atError = {
                error: tuple(signal.reason),
                bodyUsed: response.bodyUsed,
                locked: response.body.locked,
              };
              // Erroring an already-locked body is distinct from calling cancel().
              controller.error(signal.reason);
            }, { once: true });
          }
        },
        pull(controller) {
          record.atPull ??= { bodyUsed: response.bodyUsed, locked: response.body.locked };
          if (scenario === "transport-abort") {
            const error = new DOMException("local stream transport reset", "AbortError");
            queueMicrotask(() => {
              record.signalAtError = signal.aborted;
              record.atError = {
                error: tuple(error),
                bodyUsed: response.bodyUsed,
                locked: response.body.locked,
              };
              controller.error(error);
            });
          } else if (scenario === "success") {
            controller.enqueue(new TextEncoder().encode(outerBody));
            controller.close();
          }
          // "deadline" deliberately remains pending until the provider timer aborts.
        },
        cancel(reason) {
          record.cancelCalls.push(reason === undefined ? null : tuple(reason));
        },
      }, { highWaterMark: 0 });
      response = new Response(stream, { status: 200, headers: { "content-type": "application/json" } });
      record.beforeConsumption = { bodyUsed: response.bodyUsed, locked: response.body.locked };
      record.response = response;

      // Count method selection while invoking the original native Response methods.
      for (const method of ["text", "json"]) {
        const nativeMethod = response[method].bind(response);
        response[method] = (...args) => {
          record.methods[method] += 1;
          return nativeMethod(...args);
        };
      }
      return response;
    },
  });

  try {
    const result = await provider.analyze(localInput);
    if (observations[0]) observations[0].result = result;
  } catch (error) {
    if (observations[0]) observations[0].providerError = tuple(error);
    else throw error;
  }
  await new Promise((resolve) => setImmediate(resolve));
  const record = observations[0];
  assert.ok(record, "local provider adapter must be invoked");
  record.afterSettlement = {
    bodyUsed: record.response.bodyUsed,
    locked: record.response.body.locked,
  };
  delete record.response;
  record.scenario = scenario;
  evidence.push(record);
  return record;
}

for (const [mode, { label }] of Object.entries(scenarios)) {
  test(`${label}: pre-deadline stream AbortError remains distinguishable by signal state`, async () => {
    const row = await run(mode, "transport-abort");
    assert.deepEqual(row.beforeConsumption, { bodyUsed: false, locked: false });
    assert.deepEqual(row.atPull, { bodyUsed: true, locked: true });
    assert.deepEqual(row.atError, {
      error: ["AbortError", "local stream transport reset"],
      bodyUsed: true,
      locked: true,
    });
    assert.equal(row.signalAtError, false);
    assert.deepEqual(row.providerError, ["Error", "AI endpoint timed out"]);
    assert.deepEqual(row.afterSettlement, { bodyUsed: true, locked: true });
    assert.deepEqual(row.cancelCalls, []);
    assert.deepEqual(row.methods, mode === "candidate"
      ? { text: 1, json: 0 }
      : { text: 0, json: 1 });
  });

  test(`${label}: provider deadline abort errors the pending body reader`, async () => {
    const row = await run(mode, "deadline");
    assert.deepEqual(row.beforeConsumption, { bodyUsed: false, locked: false });
    assert.deepEqual(row.atPull, { bodyUsed: true, locked: true });
    assert.equal(row.signalAtError, true);
    assert.equal(row.atError?.bodyUsed, true);
    assert.equal(row.atError?.locked, true);
    assert.deepEqual(row.atError?.error, ["AbortError", "This operation was aborted"]);
    assert.deepEqual(row.providerError, ["Error", "AI endpoint timed out"]);
    assert.deepEqual(row.afterSettlement, { bodyUsed: true, locked: true });
    assert.deepEqual(row.cancelCalls, []);
    assert.deepEqual(row.methods, mode === "candidate"
      ? { text: 1, json: 0 }
      : { text: 0, json: 1 });
  });

  test(`${label}: successful full body consumption records the persistent reader lock`, async () => {
    const row = await run(mode, "success");
    assert.deepEqual(row.beforeConsumption, { bodyUsed: false, locked: false });
    assert.deepEqual(row.atPull, { bodyUsed: true, locked: true });
    assert.deepEqual(row.result, { summary: "native Response consumed" });
    assert.equal(row.providerError, null);
    assert.deepEqual(row.afterSettlement, { bodyUsed: true, locked: true });
    assert.deepEqual(row.cancelCalls, []);
    assert.deepEqual(row.methods, mode === "candidate"
      ? { text: 1, json: 0 }
      : { text: 0, json: 1 });
  });
}

after(() => {
  console.log("BODY_READER_LIFECYCLE_EVIDENCE " + JSON.stringify({
    node: process.version,
    baseline: { sha: BASELINE_SHA, moduleSha256: baselineSource.sha256, reader: "Response.json()" },
    candidate: { sha: CANDIDATE_SHA, moduleSha256: candidateSource.sha256, reader: "Response.text()" },
    evidence,
  }));
});
