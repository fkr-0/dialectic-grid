import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import vm from "node:vm";
// Extract actual unchanged handler and export functions; browserless fake elements.
const source = readFileSync(new URL("../../../web/app.mjs", import.meta.url), "utf8");
const start = source.indexOf("function analysisList(items, emptyText) {");
const end = source.indexOf("\nfunction cellLabel(", start);
assert(start >= 0 && end > start);
const handlers = source.slice(start, end);
const results = [];
const makeReport = (id, mode) => ({ id, summary: id, engine: { mode }, cells: [] });
for (const direction of ["hybrid-local", "local-hybrid"])
for (const completion of ["older-first", "newer-first"])
for (const prior of [false, true]) {
  const tasks = [], downloads = [], statuses = [];
  const button = { disabled: false }, jsonButton = { disabled: !prior }, mdButton = { disabled: !prior };
  const elements = {
    "#run-analysis": button, "#export-analysis-json": jsonButton, "#export-analysis-markdown": mdButton,
    "#analysis-summary": { textContent: "" },
    "#analysis-cells": { replaceChildren() {}, append() {} },
    "#analysis-semantic": { replaceChildren() {}, append() {} },
  };
  let number = 0, provider = direction === "hybrid-local" ? "fake" : null;
  const context = vm.createContext({
    analysisReport: prior ? makeReport("prior", "local") : null,
    $: selector => elements[selector],
    workspace: { snapshot: () => ({ sequence: ++number }) },
    analysisProvider: () => provider,
    analyzeGrid: (snapshot, options) => new Promise(resolve => tasks.push({ resolve, snapshot, options })),
    analysisReportToJson: report => JSON.stringify(report),
    analysisReportToMarkdown: report => "report:" + report.id,
    download: (...args) => downloads.push(args),
    status: (...args) => statuses.push(args),
    document: { createElement: () => ({ append() {}, textContent: "", className: "" }) },
  });
  vm.runInContext(handlers + "\nthis.handlers = { runAnalysis, exportAnalysisJson, exportAnalysisMarkdown };", context);
  const olderTask = context.handlers.runAnalysis();
  assert.equal(button.disabled, true);
  provider = direction === "hybrid-local" ? null : "fake";
  // Direct handler invocation, NOT evidence of a real user click on disabled button.
  const newerTask = context.handlers.runAnalysis();
  assert.equal(tasks.length, 2);
  const older = makeReport("older", direction === "hybrid-local" ? "hybrid-api" : "local");
  const newer = makeReport("newer", direction === "local-hybrid" ? "hybrid-api" : "local");
  const firstIndex = completion === "older-first" ? 0 : 1;
  tasks[firstIndex].resolve(firstIndex ? newer : older);
  await (firstIndex ? newerTask : olderTask);
  const midway = { report: context.analysisReport.id, buttonDisabled: button.disabled };
  tasks[1 - firstIndex].resolve(firstIndex ? older : newer);
  await (firstIndex ? olderTask : newerTask);
  context.handlers.exportAnalysisJson();
  context.handlers.exportAnalysisMarkdown();
  const observed = {
    case: direction + "/" + completion + "/prior=" + prior,
    requests: tasks.map(x => ({ sequence: x.snapshot.sequence, hybrid: !!x.options.provider })),
    midway, finalReport: context.analysisReport.id, finalMode: context.analysisReport.engine.mode,
    newestRetained: context.analysisReport === newer,
    olderRetained: context.analysisReport === older,
    exportButtonsEnabled: !jsonButton.disabled && !mdButton.disabled,
    buttonDisabledAtEnd: button.disabled,
    jsonExportId: JSON.parse(downloads[0][1]).id,
    markdownExport: downloads[1][1],
    lastStatus: statuses.at(-1)[0],
  };
  assert.equal(midway.buttonDisabled, false);
  assert.equal(observed.finalReport, completion === "older-first" ? "newer" : "older");
  assert.equal(observed.jsonExportId, observed.finalReport);
  assert.equal(observed.markdownExport, "report:" + observed.finalReport);
  assert.equal(observed.exportButtonsEnabled, true);
  results.push(observed);
}
console.log(JSON.stringify({ cases: results.length, results }, null, 2));
