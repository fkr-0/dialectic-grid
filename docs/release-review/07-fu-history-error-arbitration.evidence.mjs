// Host-only deterministic extraction harness; does not modify implementation source.
import { readFileSync } from "node:fs";
import vm from "node:vm";
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
const source = readFileSync(new URL("../../web/app.mjs", import.meta.url), "utf8");
const start = source.indexOf("async function runAnalysis() {");
const end = source.indexOf("function cellLabel(", start);
assert(start > 0 && end > start);
const body = source.slice(start, end);
const deferred = () => {
  let resolve, reject;
  const promise = new Promise((yes, no) => { resolve = yes; reject = no; });
  return { promise, resolve, reject };
};
function state(ctx, control, downloads) {
  return {
    kind: control.status.kind, message: control.status.message,
    runDisabled: control.run.disabled,
    jsonDisabled: control.json.disabled, markdownDisabled: control.md.disabled,
    sink: vm.runInContext("analysisReport?.id ?? null", ctx),
    exports: [...downloads],
  };
}
const results = [];
for (const direction of ["local-to-api", "api-to-local"]) {
 for (const first of ["reject", "resolve"]) {
  for (const seed of [false, true]) {
   const controls = { run: { disabled: false }, json: { disabled: true }, md: { disabled: true }, status: { kind: "", message: "" } };
   const downloads = [], queue = [];
   const context = {
     analysisReport: seed ? { id: "PREVIOUS", engine: { mode: "local" } } : null,
     workspace: { snapshot: () => ({ revision: 0 }) },
     $: (selector) => ({ "#run-analysis": controls.run, "#export-analysis-json": controls.json, "#export-analysis-markdown": controls.md })[selector],
     analysisProvider: () => null,
     analyzeGrid: () => { const d = deferred(); queue.push(d); return d.promise; },
     renderAnalysis: () => { const has = vm.runInContext("Boolean(analysisReport)", ctx); controls.json.disabled = !has; controls.md.disabled = !has; },
     status: (message, kind = "info") => { controls.status = { message, kind }; },
     download: (name, bytes, type) => downloads.push({ name, bytes, type }),
     analysisReportToJson: (report) => JSON.stringify({ report: report.id }),
     analysisReportToMarkdown: (report) => "# report: " + report.id,
   };
   const ctx = vm.createContext(context);
   vm.runInContext(body, ctx);
   vm.runInContext("renderAnalysis()", ctx);
   const firstMode = direction === "local-to-api" ? "local" : "hybrid-api";
   const secondMode = direction === "local-to-api" ? "hybrid-api" : "local";
   const a = vm.runInContext("runAnalysis()", ctx);
   const b = vm.runInContext("runAnalysis()", ctx);
   assert.equal(queue.length, 2);
   if (first === "reject") {
     queue[0].reject(new Error("first failed"));
     await a;
     const middle = state(ctx, controls, downloads);
     queue[1].resolve({ id: "SECOND-" + secondMode, engine: { mode: secondMode } });
     await b;
     const beforeExport = state(ctx, controls, downloads);
     vm.runInContext("exportAnalysisJson(); exportAnalysisMarkdown()", ctx);
     const final = state(ctx, controls, downloads);
     assert.equal(middle.kind, "error"); assert.equal(middle.runDisabled, false);
     assert.equal(final.kind, "good"); assert.equal(final.sink, "SECOND-" + secondMode);
     results.push({ direction, first, seed, middle, beforeExport, final });
   } else {
     queue[0].resolve({ id: "FIRST-" + firstMode, engine: { mode: firstMode } });
     await a;
     const middle = state(ctx, controls, downloads);
     queue[1].reject(new Error("second failed"));
     await b;
     const beforeExport = state(ctx, controls, downloads);
     vm.runInContext("exportAnalysisJson(); exportAnalysisMarkdown()", ctx);
     const final = state(ctx, controls, downloads);
     assert.equal(middle.kind, "good"); assert.equal(middle.runDisabled, false);
     assert.equal(beforeExport.kind, "error"); assert.equal(beforeExport.sink, "FIRST-" + firstMode);
     assert.equal(final.kind, "good"); assert.equal(final.sink, "FIRST-" + firstMode);
     assert.match(final.message, /exported/);
     results.push({ direction, first, seed, middle, beforeExport, final });
   }
  }
 }
}
console.log(JSON.stringify({ cases: results.length, sourceSha256: createHash("sha256").update(source).digest("hex"), results }, null, 2));
