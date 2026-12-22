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
    return { choices: [{ message: { content: JSON.stringify(value) } }] };
  },
});
const analyze = (fetchImpl) => analyzeGrid(snapshot, { provider: provider(fetchImpl), now });

test("HTTP rejection is a rejection and cannot serialize a partial report", async () => {
  let report;
  await assert.rejects(async () => { report = await analyze(async () => ({
    ok: false, status: 503, async text() { return "PRIVATE_UI_ONLY_503"; },
  })); }, /HTTP 503: PRIVATE_UI_ONLY_503/);
  assert.equal(report, undefined);
  assert.throws(() => analysisReportToJson(report), /unsupported analysis report/);
  assert.throws(() => analysisReportToMarkdown(report), /unsupported analysis report/);
});

test("rejected network promise preserves error text only in rejection", async () => {
  await assert.rejects(analyze(async () => { throw new Error("PRIVATE_PROXY_FAILURE"); }), /PRIVATE_PROXY_FAILURE/);
  const local = await analyzeGrid(snapshot, { now });
  for (const output of [analysisReportToJson(local), analysisReportToMarkdown(local)]) {
    assert.doesNotMatch(output, /PRIVATE_PROXY_FAILURE|providerError/);
  }
});

test("callback throwing primitive fails without providerError report", async () => {
  await assert.rejects(analyzeGrid(snapshot, {
    provider: { async analyze() { throw "RAW_CALLBACK_TOKEN"; } }, now,
  }), (error) => error === "RAW_CALLBACK_TOKEN");
  const local = await analyzeGrid(snapshot, { now });
  assert.equal(Object.hasOwn(local, "providerError"), false);
});

test("malformed provider content rejects; later local run remains clean", async () => {
  await assert.rejects(analyze(async () => success("not-an-object")), /invalid analysis object/);
  const local = await analyzeGrid(snapshot, { now });
  assert.equal(local.engine.mode, "local");
  assert.equal(local.semanticProvider, null);
  assert.deepEqual(Object.keys(JSON.parse(analysisReportToJson(local))).includes("providerError"), false);
});

test("successful provider after failed run does not inherit failure", async () => {
  await assert.rejects(analyze(async () => { throw new Error("PRIVATE_FIRST_RUN"); }), /PRIVATE_FIRST_RUN/);
  const report = await analyze(async () => success({ summary: "Safe result", counterarguments: ["Alternative"] }));
  assert.equal(report.semanticProvider.summary, "Safe result");
  assert.doesNotMatch(analysisReportToJson(report), /PRIVATE_FIRST_RUN|providerError/);
  assert.doesNotMatch(analysisReportToMarkdown(report), /PRIVATE_FIRST_RUN|providerError/);
});

test("provider-supplied providerError key is excluded from both exports", async () => {
  const report = await analyze(async () => success({
    summary: "Allowed", providerError: "PRIVATE_INJECTED_ERROR", fallacies: [],
  }));
  assert.equal(Object.hasOwn(report.semanticProvider, "providerError"), false);
  assert.doesNotMatch(analysisReportToJson(report), /PRIVATE_INJECTED_ERROR|providerError/);
  assert.doesNotMatch(analysisReportToMarkdown(report), /PRIVATE_INJECTED_ERROR|providerError/);
});

test("JSON and Markdown expose accepted provider summary, not failed transport text", async () => {
  const report = await analyze(async () => success({ summary: "VISIBLE_SEMANTIC_SUMMARY" }));
  assert.match(analysisReportToJson(report), /VISIBLE_SEMANTIC_SUMMARY/);
  assert.match(analysisReportToMarkdown(report), /VISIBLE_SEMANTIC_SUMMARY/);
  assert.equal(report.grid.revision, 7);
});
