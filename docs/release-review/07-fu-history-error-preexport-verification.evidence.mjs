import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import vm from "node:vm";
import { analyzeGrid, analysisReportToJson, analysisReportToMarkdown } from "../../web/analysis.mjs";
import { execFileSync } from "node:child_process";

const sha = (value) => createHash("sha256").update(value).digest("hex");
const sourceAt = (rev) => execFileSync("git", ["show", rev + ":web/app.mjs"], { encoding: "utf8" });
const extract = (source, name, next) => {
  const start = source.indexOf("function " + name + "(");
  assert(start >= 0, name);
  const end = source.indexOf("\nfunction " + next + "(", start);
  assert(end > start, next);
  return source.slice(source.slice(start - 6, start) === "async " ? start - 6 : start, end);
};
function deferred() {
  let resolve, reject;
  const promise = new Promise((a, b) => { resolve = a; reject = b; });
  return { promise, resolve, reject };
}
const snapshot = { title: "Pre-export verification", rows: 1, columns: 1, revision: 3,
  cells: [{ thesis: "A 2025 survey [1] finds 61% support transit.", antithesis: "Costs may outweigh benefit.", synthesis: "Pilot and measure costs." }] };
const local = await analyzeGrid(snapshot, { now: () => "2026-11-21T18:00:00.000Z" });
const hybrid = await analyzeGrid(snapshot, {
  now: () => "2026-11-21T18:00:00.000Z",
  provider: { analyze: async () => ({ summary: "Verified semantic supplement", fallacies: [] }) }
});
assert.equal(local.engine.mode, "local");
assert.equal(hybrid.engine.mode, "hybrid-api");
const evidence = [];
for (const [revision, rev] of [["baseline", "25b4265"], ["candidate", "7f07e44"]]) {
  const src = sourceAt(rev);
  const run = extract(src, "runAnalysis", "exportAnalysisJson");
  const json = extract(src, "exportAnalysisJson", "exportAnalysisMarkdown");
  const markdown = extract(src, "exportAnalysisMarkdown", "cellLabel");
  const render = src.match(/\$\("#export-analysis-json"\)\.disabled = !analysisReport;\s*\$\("#export-analysis-markdown"\)\.disabled = !analysisReport;/)?.[0];
  assert(render);
  for (const [first, failedSecond] of [["local", "hybrid"], ["hybrid", "local"]]) {
    const firstReport = first === "local" ? local : hybrid;
    const q1 = deferred(), q2 = deferred();
    const queue = [q1.promise, q2.promise];
    const buttons = { "#run-analysis": { disabled: false }, "#export-analysis-json": { disabled: true }, "#export-analysis-markdown": { disabled: true } };
    const statuses = [], downloads = [];
    const context = vm.createContext({
      analysisReport: null, workspace: { snapshot: () => snapshot },
      analyzeGrid: () => queue.shift(), analysisProvider: () => null,
      $: (key) => buttons[key], status: (message, kind = "info") => statuses.push({ message, kind }),
      renderAnalysis: null, download: (name, bytes, mime) => downloads.push({ name, bytes, mime }),
      analysisReportToJson, analysisReportToMarkdown
    });
    context.renderAnalysis = () => vm.runInContext(render, context);
    vm.runInContext(run + "\n" + json + "\n" + markdown, context);
    const initial = vm.runInContext("runAnalysis()", context);
    assert.equal(buttons["#run-analysis"].disabled, true);
    q1.resolve(firstReport);
    await initial;
    assert.equal(buttons["#export-analysis-json"].disabled, false);
    assert.equal(buttons["#export-analysis-markdown"].disabled, false);
    const pre = vm.runInContext("({ kind: analysisReport.engine.mode, title: analysisReport.grid.title })", context);
    const pending = vm.runInContext("runAnalysis()", context);
    assert.equal(buttons["#run-analysis"].disabled, true);
    q2.reject(new Error("forced " + failedSecond + " analysis error"));
    await pending;
    assert.equal(buttons["#run-analysis"].disabled, false);
    assert.equal(buttons["#export-analysis-json"].disabled, false);
    assert.equal(buttons["#export-analysis-markdown"].disabled, false);
    const failureStatus = statuses.at(-1);
    assert.equal(failureStatus.kind, "error");
    assert.match(failureStatus.message, /forced .* analysis error/);
    assert.equal(vm.runInContext("analysisReport", context), firstReport);
    vm.runInContext("exportAnalysisJson(); exportAnalysisMarkdown()", context);
    assert.equal(downloads.length, 2);
    assert.equal(downloads[0].bytes, analysisReportToJson(firstReport));
    assert.equal(downloads[1].bytes, analysisReportToMarkdown(firstReport));
    assert.equal(statuses.at(-1).kind, "good");
    evidence.push({ revision, rev, first, failedSecond, pre, error: failureStatus,
      controlsAfterFailure: { jsonDisabled: buttons["#export-analysis-json"].disabled, markdownDisabled: buttons["#export-analysis-markdown"].disabled },
      afterExportStatus: statuses.at(-1), jsonSha256: sha(downloads[0].bytes), markdownSha256: sha(downloads[1].bytes),
      jsonBytes: Buffer.byteLength(downloads[0].bytes), markdownBytes: Buffer.byteLength(downloads[1].bytes),
      extractionSha256: sha(run + "\n" + json + "\n" + markdown), reportIdentityRetained: true });
  }
}
console.log(JSON.stringify({ cases: evidence, localSha256: sha(analysisReportToJson(local)), hybridSha256: sha(analysisReportToJson(hybrid)) }, null, 2));
