import { test } from "node:test";
import assert from "node:assert/strict";
import { analyzeGrid, assessEvidence, detectFallacies, createOpenAICompatibleProvider } from "../web/analysis.mjs";

const snapshot = Object.freeze({
  title: "Adversarial advisory corpus", rows: 1, columns: 1, revision: 0,
  cells: [{ thesis: "Everyone knows all solutions are perfect.", antithesis: "The claim needs testing.", synthesis: "" }],
});
const complete = {
  summary: "Possible limitation", unsupportedClaims: [], fallacies: [],
  counterarguments: [], evidenceAssessment: [], strengtheningSuggestions: [],
};
const fakeProvider = (content, status = 200) => createOpenAICompatibleProvider({
  endpoint: "https://example.invalid/v1", model: "fake", apiKey: "synthetic",
  fetchImpl: async () => ({
    ok: status === 200, status,
    text: async () => status === 200
      ? JSON.stringify({ choices: [{ message: { content } }] })
      : "secret diagnostic must never reach report",
  }),
});

test("adversarial lexical corpus records known false positives and missed semantics", () => {
  const corpus = [
    { text: "Either the switch is on or it is off.", code: "false-dilemma", expected: true, falsePositive: true },
    { text: "Everyone must wear helmets.", code: "hasty-generalization", expected: true, falsePositive: true },
    { text: "You are an idiot, therefore the premise is wrong.", code: "ad-hominem", expected: true },
    { text: "The source is poorly designed.", code: "ad-hominem", expected: false },
    { text: "The association does not establish causality.", code: "post-hoc", expected: false },
  ];
  let falsePositives = 0;
  for (const row of corpus) {
    const detected = detectFallacies(row.text).some((finding) => finding.code === row.code);
    assert.equal(detected, row.expected, row.text);
    if (detected && row.falsePositive) falsePositives++;
  }
  assert.equal(falsePositives, 2);
  assert.ok(assessEvidence("https://example.invalid/fabricated 2025 n=100").score >
    assessEvidence("No evidence was provided.").score,
  "traceability cues are not verification");
});

test("remote malformed, forged and oversized objects preserve local report", async () => {
  const variants = [
    "prefix " + JSON.stringify(complete),
    JSON.stringify({ ...complete, authority: "verified truth" }),
    JSON.stringify({ ...complete, fallacies: null }),
    JSON.stringify({ ...complete, summary: 17 }),
    JSON.stringify({ summary: "incomplete" }),
    "x".repeat(300000),
    "",
  ];
  for (const variant of variants) {
    const report = await analyzeGrid(snapshot, { provider: fakeProvider(variant), now: () => "fixed" });
    assert.equal(report.engine.mode, "local");
    assert.equal(report.semanticProvider, null);
    assert.match(report.providerError, /local results preserved/);
    assert.equal(report.grid.revision, 0);
    assert.ok(report.cells[0].fallacies.length);
  }
});

test("transient failure does not leak response details and local-only mode makes no request", async () => {
  const report = await analyzeGrid(snapshot, { provider: fakeProvider("", 503) });
  assert.doesNotMatch(JSON.stringify(report), /secret diagnostic/);
  assert.ok(report.providerError.length < 160);
  const local = await analyzeGrid(snapshot);
  assert.equal(local.engine.mode, "local");
  assert.equal(local.semanticProvider, null);
});

test("endpoint boundary excludes credential-bearing URLs and non-loopback HTTP", () => {
  for (const endpoint of [
    "http://example.invalid/v1", "https://user:pass@example.invalid/v1",
    "https://example.invalid/v1?token=secret", "file:///tmp/provider",
  ]) {
    assert.throws(() => createOpenAICompatibleProvider({ endpoint, model: "fake" }));
  }
  assert.doesNotThrow(() => createOpenAICompatibleProvider({ endpoint: "http://localhost:8080/v1", model: "fake" }));
});

test("valid remote advisory supplements unchanged local cells, including unusual Unicode", async () => {
  const report = await analyzeGrid(snapshot, { provider: fakeProvider(JSON.stringify({
    ...complete, summary: "Δ 😀 \u202e advisory",
  })) });
  const local = await analyzeGrid(snapshot);
  assert.equal(report.engine.mode, "hybrid-api");
  assert.equal(report.semanticProvider.summary.includes("Δ"), true);
  assert.deepEqual(report.cells, local.cells);
});
