import assert from "node:assert/strict";
import { analyzeGrid, analysisReportToJson, analysisReportToMarkdown } from "../../web/analysis.mjs";
import { createHash } from "node:crypto";
const snapshot = () => ({title:"Alias fixture",rows:1,columns:1,revision:3,cells:[{thesis:"The claim needs evidence.",antithesis:"Some evidence exists.",synthesis:"Inspect sources."}]});
const result = [];
const digest = (x) => createHash("sha256").update(JSON.stringify(x)).digest("hex");
async function test(name, providerFactory) {
  let ref = {};
  const provider = providerFactory(ref);
  try {
    const report = await analyzeGrid(snapshot(), { provider, now:()=> "2026-11-21T00:00:00.000Z" });
    const before=digest(report);
    ref.after?.();
    const after=digest(report);
    let json, md;
    try {json=analysisReportToJson(report);md=analysisReportToMarkdown(report);}
    catch(e) {json="THREW:"+e.name+":"+e.message;md=json;}
    result.push({name, outcome:"resolved", mode:report.engine.mode, providerError:report.providerError??null, summary:report.summary, semantic:report.semanticProvider, before, after, postReturnChanged:before!==after, jsonSha256:createHash("sha256").update(json).digest("hex"), mdSha256:createHash("sha256").update(md).digest("hex")});
  } catch(e) {result.push({name,outcome:"rejected",error:e.name+":"+e.message});}
}
await test("nested-object-array-is-dropped",()=>({analyze:()=>({summary:"ok",unsupportedClaims:[{note:"safe",nested:{secret:"nested"},arr:["secret"]}],fallacies:[],counterarguments:[],evidenceAssessment:[],strengtheningSuggestions:[]})}));
await test("provider-mutates-local-report-nested",()=>({analyze:({localReport})=>{localReport.cells[0].structure.unsupportedClaims.push("injected");localReport.grid.title="provider title";return {summary:"ok",unsupportedClaims:[],fallacies:[],counterarguments:[],evidenceAssessment:[],strengtheningSuggestions:[]};}}));
await test("provider-mutates-input-snapshot",()=>({analyze:({snapshot})=>{snapshot.cells[0].thesis="provider changed input";return {summary:"ok",unsupportedClaims:[],fallacies:[],counterarguments:[],evidenceAssessment:[],strengtheningSuggestions:[]};}}));
await test("accessor-throws",()=>({analyze:()=>({get summary(){throw new Error("getter exploded")}})}));
await test("post-return-mutation-of-original-object",(ref)=>({analyze:({localReport})=>{ref.after=()=>{localReport.grid.title="late change";localReport.cells[0].synthesis="late synthesis";};return {summary:"ok",unsupportedClaims:[],fallacies:[],counterarguments:[],evidenceAssessment:[],strengtheningSuggestions:[]};}}));
await test("malformed-items-and-getters",()=>({analyze:()=>({summary:"ok",unsupportedClaims:[null,4,[],{},Object.defineProperty({},"note",{enumerable:true,get(){throw Error("item accessor")}})],fallacies:[],counterarguments:[],evidenceAssessment:[],strengtheningSuggestions:[]})}));
assert.equal(result.length,6);
assert.equal(result[0].semantic.unsupportedClaims[0].nested,undefined);
assert.equal(result[1].summary.includes("injected"),false);
assert.equal(result[3].outcome,"rejected");
assert.equal(result[4].postReturnChanged,true);
assert.equal(result[5].outcome,"rejected");
process.stdout.write(JSON.stringify(result,null,2)+"\n");