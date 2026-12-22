import assert from "node:assert/strict";
import { test } from "node:test";
import { analyzeGrid, analysisReportToJson, analysisReportToMarkdown, createOpenAICompatibleProvider } from "../web/analysis.mjs";

const snapshot = { title: "Boundary", rows: 1, columns: 1, revision: 7,
  cells: [{ thesis: "Claim", antithesis: "Counterclaim", synthesis: "Qualified claim" }] };
const now = () => "2026-11-20T00:00:00.000Z";
const provider = (fetchImpl) => createOpenAICompatibleProvider({
  endpoint: "https://fake.invalid/v1", model: "fake", fetchImpl,
});
const success = (value) => ({
  ok: true, status: 200, async json() {
    const complete = typeof value === "object" ? {
      summary: "", unsupportedClaims: [], fallacies: [], counterarguments: [],
      evidenceAssessment: [], strengtheningSuggestions: [], ...value,
    } : value;
    return { choices: [{ message: { content: JSON.stringify(complete) } }] };
  },
});
const analyze = (fetchImpl) => analyzeGrid(snapshot, { provider: provider(fetchImpl), now });

async function assertLocalFallback(report, secret) {
  assert.equal(report.engine.mode, "local");
  assert.equal(report.semanticProvider, null);
  assert.match(report.providerError, /local results preserved/);
  for (const output of [analysisReportToJson(report), analysisReportToMarkdown(report)]) {
    assert.doesNotMatch(output, secret);
  }
}

test("HTTP failure keeps the local report without the response body", async () => {
  await assertLocalFallback(await analyze(async () => ({
    ok: false, status: 503, async text() { return "PRIVATE_UI_ONLY_503"; },
  })), /PRIVATE_UI_ONLY_503/);
});

test("rejected network promise does not reach the report", async () => {
  await assertLocalFallback(await analyze(async () => { throw new Error("PRIVATE_PROXY_FAILURE"); }), /PRIVATE_PROXY_FAILURE/);
});

test("callback throwing a primitive does not reach the report", async () => {
  await assertLocalFallback(await analyzeGrid(snapshot, {
    provider: { async analyze() { throw "RAW_CALLBACK_TOKEN"; } }, now,
  }), /RAW_CALLBACK_TOKEN/);
});

test("malformed provider content falls back; later local run remains clean", async () => {
  await assertLocalFallback(await analyze(async () => success("not-an-object")), /not-an-object/);
  const local = await analyzeGrid(snapshot, { now });
  assert.equal(Object.hasOwn(local, "providerError"), false);
});

test("successful provider after failed run does not inherit failure", async () => {
  await analyze(async () => { throw new Error("PRIVATE_FIRST_RUN"); });
  const report = await analyze(async () => success({ summary: "Safe result", counterarguments: ["Alternative"] }));
  assert.equal(report.semanticProvider.summary, "Safe result");
  assert.doesNotMatch(analysisReportToJson(report), /PRIVATE_FIRST_RUN|providerError/);
  assert.doesNotMatch(analysisReportToMarkdown(report), /PRIVATE_FIRST_RUN|providerError/);
});

test("a provider-supplied providerError key is rejected and never exported", async () => {
  await assertLocalFallback(await analyze(async () => success({
    summary: "Allowed", providerError: "PRIVATE_INJECTED_ERROR",
  })), /PRIVATE_INJECTED_ERROR/);
});

test("JSON and Markdown expose accepted provider summary, not failed transport text", async () => {
  const report = await analyze(async () => success({ summary: "VISIBLE_SEMANTIC_SUMMARY" }));
  assert.match(analysisReportToJson(report), /VISIBLE_SEMANTIC_SUMMARY/);
  assert.match(analysisReportToMarkdown(report), /VISIBLE_SEMANTIC_SUMMARY/);
  assert.equal(report.grid.revision, 7);
});
