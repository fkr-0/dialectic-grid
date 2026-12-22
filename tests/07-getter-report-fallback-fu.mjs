import { test } from "node:test";
import assert from "node:assert/strict";

const analysisUrl = process.env.ANALYSIS_MODULE ?? new URL("../web/analysis.mjs", import.meta.url).href;
const { analyzeGrid, createOpenAICompatibleProvider } = await import(analysisUrl);
const legacyBaseline = process.env.EXPECT_LEGACY_REJECTION === "1";

const snapshot = Object.freeze({
  title: "Getter failure preservation fixture",
  rows: 2,
  columns: 2,
  revision: 17,
  cells: [
    {
      thesis: "Everyone knows all policy changes always improve outcomes.",
      antithesis: "Some policy changes create measurable costs.",
      synthesis: "Evaluate outcomes against a declared baseline and population.",
    },
    {
      thesis: "Either the service is safe or every user is at risk.",
      antithesis: "The evidence does not establish that dichotomy.",
      synthesis: "Test specific failure modes and quantify exposure.",
    },
    { thesis: "The change is better because the change is better.", antithesis: "", synthesis: "" },
    { thesis: "A source-backed claim has https://example.invalid/evidence.", antithesis: "", synthesis: "" },
  ],
});

const fixedNow = () => "2026-11-21T00:00:00.000Z";
const localBaseline = () => analyzeGrid(snapshot, { now: fixedNow });

function httpProvider(fetchImpl) {
  return createOpenAICompatibleProvider({
    endpoint: "https://provider.invalid/v1",
    model: "synthetic-test-model",
    fetchImpl,
    timeoutMs: 1000,
  });
}

const scenarios = [
  {
    name: "text getter changes from callable to undefined between type-check and call",
    expected: { fetch: 1, textGet: 2, jsonGet: 0 },
    expectedBaseline: { fetch: 1, textGet: 0, jsonGet: 0 },
    make(calls) {
      return httpProvider(async () => {
        calls.fetch++;
        return Object.defineProperty({ ok: true }, "text", {
          get() {
            calls.textGet++;
            return calls.textGet === 1 ? async () => "{}" : undefined;
          },
        });
      });
    },
  },
  {
    name: "json getter throws after a non-callable text property",
    expected: { fetch: 1, textGet: 1, jsonGet: 1 },
    expectedBaseline: { fetch: 1, textGet: 0, jsonGet: 1 },
    make(calls) {
      return httpProvider(async () => {
        calls.fetch++;
        return Object.defineProperties({ ok: true }, {
          text: { get() { calls.textGet++; return 42; } },
          json: { get() { calls.jsonGet++; throw new Error("PRIVATE_JSON_GETTER_SENTINEL"); } },
        });
      });
    },
  },
  {
    name: "text and json are both non-callable",
    expected: { fetch: 1, textGet: 1, jsonGet: 1 },
    expectedBaseline: { fetch: 1, textGet: 0, jsonGet: 1 },
    make(calls) {
      return httpProvider(async () => {
        calls.fetch++;
        return Object.defineProperties({ ok: true }, {
          text: { get() { calls.textGet++; return 7; } },
          json: { get() { calls.jsonGet++; return null; } },
        });
      });
    },
  },
  {
    name: "text getter throws on access",
    expected: { fetch: 1, textGet: 1, jsonGet: 0 },
    expectedBaseline: { fetch: 1, textGet: 0, jsonGet: 0 },
    make(calls) {
      return httpProvider(async () => {
        calls.fetch++;
        return Object.defineProperty({ ok: true }, "text", {
          get() { calls.textGet++; throw new Error("PRIVATE_TEXT_GETTER_SENTINEL"); },
        });
      });
    },
  },
  {
    name: "text method rejects after accessor reads",
    expected: { fetch: 1, textGet: 2, jsonGet: 0 },
    expectedBaseline: { fetch: 1, textGet: 0, jsonGet: 0 },
    make(calls) {
      return httpProvider(async () => {
        calls.fetch++;
        return Object.defineProperty({ ok: true }, "text", {
          get() { calls.textGet++; return async () => { throw new Error("PRIVATE_TEXT_METHOD_SENTINEL"); }; },
        });
      });
    },
  },
  {
    name: "json method rejects through compatibility fallback",
    expected: { fetch: 1, textGet: 1, jsonGet: 1 },
    expectedBaseline: { fetch: 1, textGet: 0, jsonGet: 1 },
    make(calls) {
      return httpProvider(async () => {
        calls.fetch++;
        return Object.defineProperties({ ok: true }, {
          text: { get() { calls.textGet++; return undefined; } },
          json: { get() { calls.jsonGet++; return async () => { throw new Error("PRIVATE_JSON_METHOD_SENTINEL"); }; } },
        });
      });
    },
  },
  {
    name: "provider analyze getter changes from callable to undefined",
    expected: { analyzeGet: 2, analyzeCall: 0 },
    make(calls) {
      return Object.defineProperty({}, "analyze", {
        get() {
          calls.analyzeGet++;
          return calls.analyzeGet === 1 ? async () => { calls.analyzeCall++; return {}; } : undefined;
        },
      });
    },
  },
  {
    name: "provider analyze getter throws",
    expected: { analyzeGet: 1, analyzeCall: 0 },
    make(calls) {
      return Object.defineProperty({}, "analyze", {
        get() { calls.analyzeGet++; throw new Error("PRIVATE_ANALYZE_GETTER_SENTINEL"); },
      });
    },
  },
  {
    name: "provider analyze method rejects",
    expected: { analyzeCall: 1 },
    make(calls) {
      return { async analyze() { calls.analyzeCall++; throw new Error("PRIVATE_ANALYZE_METHOD_SENTINEL"); } };
    },
  },
];

function assertPreservedReport(report, local) {
  assert.deepEqual(report.grid, local.grid, "grid metadata must match local-only analysis");
  assert.deepEqual(report.totals, local.totals, "totals must match local-only analysis");
  assert.deepEqual(report.cells, local.cells, "cell findings must match local-only analysis");
  assert.equal(report.summary, local.summary, "summary must match local-only analysis");
  assert.equal(report.generatedAt, local.generatedAt);
  assert.equal(report.engine.name, local.engine.name);
  assert.equal(report.engine.version, local.engine.version);
  assert.equal(report.engine.mode, "local");
  assert.equal(report.semanticProvider, null);
  assert.match(report.providerError, /^Remote analysis unavailable; local results preserved \(invalid response or connection failure\)\.$/);
  assert.doesNotMatch(JSON.stringify(report), /PRIVATE_(?:JSON|TEXT|ANALYZE)_(?:GETTER|METHOD)_SENTINEL/);
  assert.ok(report.grid.populatedCells > 0);
  assert.ok(report.cells.some((cell) => cell.fallacies.length > 0));
}

for (const scenario of scenarios) {
  test(`${legacyBaseline ? "baseline" : "candidate"}: ${scenario.name}`, async () => {
    const calls = {
      fetch: 0, textGet: 0, jsonGet: 0, analyzeGet: 0, analyzeCall: 0,
    };
    const provider = scenario.make(calls);
    if (legacyBaseline) {
      await assert.rejects(() => analyzeGrid(snapshot, { provider, now: fixedNow }));
    } else {
      const [report, local] = await Promise.all([
        analyzeGrid(snapshot, { provider, now: fixedNow }),
        localBaseline(),
      ]);
      assertPreservedReport(report, local);
    }
    const expectedCounts = legacyBaseline ? (scenario.expectedBaseline ?? scenario.expected) : scenario.expected;
    for (const [key, value] of Object.entries(expectedCounts)) {
      assert.equal(calls[key], value, `${key} accessor/method call count`);
    }
  });
}

test(`${legacyBaseline ? "baseline" : "candidate"}: a rejection object's throwing name getter is not protected by the catch`, async () => {
  const thrown = Object.defineProperty({}, "name", {
    get() { throw new Error("PRIVATE_ERROR_NAME_GETTER_SENTINEL"); },
  });
  const provider = { async analyze() { throw thrown; } };
  // Candidate currently re-enters the catch through error?.name; the baseline
  // simply propagates the provider rejection. This is a documented open edge.
  await assert.rejects(() => analyzeGrid(snapshot, { provider, now: fixedNow }));
});
