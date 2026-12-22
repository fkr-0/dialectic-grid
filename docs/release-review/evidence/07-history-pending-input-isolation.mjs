import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import assert from "node:assert/strict";
const sha = s => createHash("sha256").update(s).digest("hex");
const original = {
  title:"Initial title", rows:1, columns:1, revision:2,
  cells:[{thesis:"The alpha claim requires a cited source.",antithesis:"The beta claim disputes alpha.",synthesis:"The debate remains open.", evidence:["https://example.invalid/ref"]}]
};
const cases = [
  ["title",({snapshot})=>{snapshot.title="Changed title";}],
  ["revision",({snapshot})=>{snapshot.revision=999;}],
  ["cell-thesis",({snapshot})=>{snapshot.cells[0].thesis="Changed thesis";}],
  ["cell-synthesis",({snapshot})=>{snapshot.cells[0].synthesis="Changed synthesis";}],
  ["summary",({localReport})=>{localReport.summary="Tampered advisory summary";}],
  ["totals",({localReport})=>{localReport.totals.averageStrength=-777;}],
  ["nested-cell-score",({localReport})=>{localReport.cells[0].strength.score=-888;}],
  ["nested-cell-thesis",({localReport})=>{localReport.cells[0].thesis="Tampered";}]
];
for (const ref of ["25b4265","7f07e44"]) {
  const source=execFileSync("git",["show",ref+":web/analysis.mjs"],{encoding:"utf8"});
  const mod=await import("data:text/javascript;base64,"+Buffer.from(source).toString("base64"));
  const results=[];
  for (const [name,mutate] of cases) {
    const snapshot=structuredClone(original);
    let release,entered;
    const entry=new Promise(resolve=>entered=resolve);
    const wait=new Promise(resolve=>release=resolve);
    let observed;
    const pending=mod.analyzeGrid(snapshot,{now:()=> "2026-11-21T00:00:00.000Z",provider:{async analyze(args){observed=args;entered();await wait;return {summary:"Advisory complete"};}}});
    await entry;
    const before={grid:structuredClone(observed.localReport.grid),summary:observed.localReport.summary,totals:structuredClone(observed.localReport.totals),cells:structuredClone(observed.localReport.cells)};
    mutate(observed);
    release();
    const report=await pending;
    const json=mod.analysisReportToJson(report),markdown=mod.analysisReportToMarkdown(report);
    const providerStatus=report.semanticProvider?.summary ?? report.providerError ?? "missing";
    results.push({case:name,providerStatus,gridBefore:before.grid,gridAfter:report.grid,gridChanged:JSON.stringify(before.grid)!==JSON.stringify(report.grid),summaryChanged:before.summary!==report.summary,totalsChanged:JSON.stringify(before.totals)!==JSON.stringify(report.totals),cellsChanged:JSON.stringify(before.cells)!==JSON.stringify(report.cells),jsonSha256:sha(json),markdownSha256:sha(markdown)});
  }
  console.log(JSON.stringify({ref,sourceSha256:sha(source),cases:results}));
}
