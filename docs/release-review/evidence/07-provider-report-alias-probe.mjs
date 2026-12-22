import { createHash } from "node:crypto";
import { execFileSync } from "node:child_process";
import { GridWorkspace } from "../../../web/core.mjs";
const source = execFileSync("git",["show",(process.env.TEST_REVISION || "25b4265") + ":web/analysis.mjs"],{encoding:"utf8"});
const { analyzeGrid, analysisReportToJson, analysisReportToMarkdown } = await import("data:text/javascript;base64,"+Buffer.from(source).toString("base64"));
const sha = x => createHash("sha256").update(x).digest("hex");
const freezeDeep = o => { if (o && typeof o === "object" && !Object.isFrozen(o)) { for (const v of Object.values(o)) freezeDeep(v); Object.freeze(o); } return o; };
const grid = await GridWorkspace.create({title:"Alias fixture",rows:1,columns:1,author:"fixture",timestamp:"2026-11-21T00:00:00.000Z"});
await grid.editCell(0,{thesis:"Evidence matters.",antithesis:"Evidence has costs.",synthesis:"Balance evidence and cost."},{author:"fixture",timestamp:"2026-11-21T00:01:00.000Z"});
const snapshot = grid.snapshot();
const now = () => "2026-11-21T00:02:00.000Z";
const providerOutput = {summary:"provider",unsupportedClaims:[],fallacies:[],counterarguments:[],evidenceAssessment:[],strengtheningSuggestions:[]};
const cases = [
 ["grid", r => {r.grid.title="FORGED-GRID";}],
 ["totals", r => {r.totals.cells=9999;}],
 ["nested_cells", r => {r.cells[0].thesis="FORGED-CELL"; r.cells[0].strength.score=0;}],
 ["summary", r => {r.summary="FORGED-SUMMARY";}],
 ["shallow_frozen", r => {Object.freeze(r); r.grid.title="FORGED-SHALLOW";}],
 ["deep_frozen", r => {freezeDeep(r); r.grid.title="FORGED-DEEP";}],
];
const results=[];
for (const [name,mutate] of cases) {
 const plain=await analyzeGrid(snapshot,{now});
 const beforeJson=analysisReportToJson(plain),beforeMd=analysisReportToMarkdown(plain);
 let mutateError=null;
 const provider={async analyze({localReport}) {try{mutate(localReport);}catch(e){mutateError=e.name+":"+e.message;}return providerOutput;}};
 let actual=null,analysisError=null;
 try { actual=await analyzeGrid(snapshot,{provider,now}); } catch(e) {analysisError=e.name+":"+e.message;}
 const afterJson=actual?analysisReportToJson(actual):null,afterMd=actual?analysisReportToMarkdown(actual):null;
 const normal=await analyzeGrid(snapshot,{provider:{async analyze(){return providerOutput;}},now});
 const normalJson=analysisReportToJson(normal),normalMd=analysisReportToMarkdown(normal);
 results.push({case:name,mutateError,analysisError,gridTitle:actual?.grid.title??null,totalsCells:actual?.totals.cells??null,cellKeys:actual?Object.keys(actual.cells[0]):[],summary:actual?.summary??null,mode:actual?.engine.mode??null,providerError:actual?.providerError??null,sha256:{localJson:sha(beforeJson),localMarkdown:sha(beforeMd),normalJson:sha(normalJson),normalMarkdown:sha(normalMd),actualJson:afterJson===null?null:sha(afterJson),actualMarkdown:afterMd===null?null:sha(afterMd)},changedAgainstProviderNormal:{json:afterJson!==normalJson,markdown:afterMd!==normalMd},changedAgainstLocal:{json:afterJson!==beforeJson,markdown:afterMd!==beforeMd}});
}
console.log(JSON.stringify({revision:process.env.TEST_REVISION,results,counters:{cases:results.length,corruptedReports:results.filter(x=>x.sha256.actualJson!==null&&x.changedAgainstProviderNormal.json).length,corruptedMarkdown:results.filter(x=>x.sha256.actualMarkdown!==null&&x.changedAgainstProviderNormal.markdown).length,analysisFailures:results.filter(x=>x.analysisError).length,mutationErrors:results.filter(x=>x.mutateError).length}},null,2));