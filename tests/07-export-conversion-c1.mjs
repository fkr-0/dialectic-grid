import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import vm from "node:vm";

const revisions = ["25b4265", "7f07e44"];
const cases = [
  ["invalid-schema", r => { r.schema = "invalid"; }, true, true],
  ["null-grid", r => { r.grid = null; }, false, true],
  ["missing-engine", r => { delete r.engine; }, false, true],
  ["null-cells", r => { r.cells = null; }, false, true],
  ["malformed-cell", r => { r.cells[0] = null; }, false, true],
  ["missing-layers", r => { r.cells[0].layers = null; }, false, true],
  ["circular-summary", r => { r.semanticProvider = {items: []}; r.semanticProvider.items.push(r.semanticProvider); }, true, true],
  ["circular-unused-field", r => { r.extra = r; }, true, false],
  ["hostile-schema-getter", r => { Object.defineProperty(r, "schema", {get() {throw Error("schema trap");}}); }, true, true],
  ["hostile-grid-getter", r => { Object.defineProperty(r, "grid", {get() {throw Error("grid trap");}}); }, true, true],
  ["hostile-json-nested-getter", r => { Object.defineProperty(r.totals, "averageEvidence", {get() {throw Error("nested trap");}}); }, true, true],
  ["hostile-provider-item", r => { r.semanticProvider = {items: [{get boom() {throw Error("provider trap");}}]}; }, true, true],
];
let total = 0;
for (const revision of revisions) {
  const analysisSource = execFileSync("git", ["show", revision + ":web/analysis.mjs"], {encoding: "utf8"});
  const appSource = execFileSync("git", ["show", revision + ":web/app.mjs"], {encoding: "utf8"});
  const analysis = await import("data:text/javascript;base64," + Buffer.from(analysisSource).toString("base64"));
  const snapshot = {title: "Conversion specimen", rows: 1, columns: 1, revision: 1, cells: [{thesis: "All systems should be verifiable.", antithesis: "Tests may be incomplete.", synthesis: "Coverage should be explicit."}]};
  for (const [name, mutate, jsonFails, markdownFails] of cases) {
    const report = await analysis.analyzeGrid(snapshot, {now: () => "2026-11-21T00:00:00.000Z"});
    mutate(report);
    for (const [format, converter, expectedFailure] of [["json", analysis.analysisReportToJson, jsonFails], ["markdown", analysis.analysisReportToMarkdown, markdownFails]]) {
      let error = null;
      try {converter(report);} catch (caught) {error = caught;}
      assert.equal(Boolean(error), expectedFailure, revision + " " + name + " " + format);
      // Execute the exact source export handler without a browser; status/download are test doubles.
      const handlerName = format === "json" ? "exportAnalysisJson" : "exportAnalysisMarkdown";
      const start = appSource.indexOf("function " + handlerName + "() {");
      const end = appSource.indexOf("\n}", start) + 2;
      assert.ok(start >= 0 && end > start);
      const state = {analysisReport: report, downloadCalls: 0, statusCalls: 0, json: analysis.analysisReportToJson, md: analysis.analysisReportToMarkdown};
      const context = {analysisReport: report, analysisReportToJson: state.json, analysisReportToMarkdown: state.md,
        download: () => {state.downloadCalls++;}, status: () => {state.statusCalls++;}};
      let handlerError = null;
      try {vm.runInNewContext(appSource.slice(start, end) + "\n" + handlerName + "();", context, {timeout: 1000});} catch (caught) {handlerError = caught;}
      assert.equal(Boolean(handlerError), expectedFailure, revision + " handler " + name + " " + format);
      assert.equal(context.analysisReport, report);
      // Successful cases reach both download and success status, failure cases throw before either.
      assert.equal(state.downloadCalls, expectedFailure ? 0 : 1);
      assert.equal(state.statusCalls, expectedFailure ? 0 : 1);
      total++;
    }
  }
  console.log(revision, "cases", cases.length, "conversions", cases.length * 2);
}
console.log("PASS", total);
