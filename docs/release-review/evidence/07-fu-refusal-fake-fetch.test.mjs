import { test } from "node:test";
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
const ref = process.env.DG_ANALYSIS_REF || "25b4265";
const source = execFileSync("git",["show",ref+":web/analysis.mjs"],{encoding:"utf8"});
const { createOpenAICompatibleProvider, analyzeGrid } = await import("data:text/javascript;base64,"+Buffer.from(source).toString("base64"));

const snapshot = {title:"Refusal qualification",rows:1,columns:1,revision:1,cells:[{thesis:"All outcomes are good.",antithesis:"Not all outcomes are good.",synthesis:"Assess outcomes independently."}]};
const good = JSON.stringify({summary:"REMOTE_ACCEPTED",unsupportedClaims:[],fallacies:[],counterarguments:[],evidenceAssessment:[],strengtheningSuggestions:[]});
const J = (content, messageExtra={},choiceExtra={}) => ({choices:[{...choiceExtra,message:{role:"assistant",content,...messageExtra}}]});
const cases = [
 ["plain text part",J([{type:"text",text:good}]),true],
 ["refusal then JSON",J([{type:"refusal",refusal:"I cannot comply"},{type:"text",text:good}]),false],
 ["JSON then refusal",J([{type:"text",text:good},{type:"refusal",refusal:"I cannot comply"}]),false],
 ["message refusal plus JSON",J(good,{refusal:"I cannot comply"}),false],
 ["tool_calls plus JSON",J(good,{tool_calls:[{id:"call_1",type:"function",function:{name:"do_work",arguments:"{}"}}]}),false],
 ["finish_reason tool_calls plus JSON",J(good,{}, {finish_reason:"tool_calls"}),false],
 ["image then JSON",J([{type:"image_url",image_url:{url:"data:image/png;base64,AAAA"}},{type:"text",text:good}]),false],
 ["JSON then image",J([{type:"text",text:good},{type:"image_url",image_url:{url:"data:image/png;base64,AAAA"}}]),false],
 ["tool then refusal then JSON",J([{type:"tool_call",id:"call_1"},{type:"refusal",refusal:"Cannot"},{type:"text",text:good}]),false],
 ["JSON then tool then refusal",J([{type:"text",text:good},{type:"tool_call",id:"call_1"},{type:"refusal",refusal:"Cannot"}]),false],
 ["unknown part with JSON",J([{type:"audio",audio:"AAAA"},{type:"text",text:good}]),false],
 ["refusal only",J([{type:"refusal",refusal:"Cannot"}]),false]
];
for(const [name,payload,allowed] of cases) {
 test(name,async()=>{
  let calls=0;
  const provider=createOpenAICompatibleProvider({endpoint:"https://model.invalid/v1",model:"fake",fetchImpl:async()=>{calls++;return {ok:true,text:async()=>JSON.stringify(payload),json:async()=>payload}}});
  let report;
  try { report=await analyzeGrid(snapshot,{provider,now:()=>"2026-11-20T00:00:00Z"}); }
  catch(error) { if(ref==="25b4265" && name==="refusal only") { console.log(JSON.stringify({case:name,accepted:false,baselineThrows:true,error:error.message,requests:calls})); assert.equal(calls,1);return; } throw error; }
  const accepted=report.semanticProvider?.summary==="REMOTE_ACCEPTED";
  const preserved=report.cells.length===1 && report.grid.title===snapshot.title;
  console.log(JSON.stringify({case:name,accepted,expectedSafeAcceptance:allowed,mode:report.engine.mode,providerError:report.providerError??null,preserved,requests:calls}));
  assert.equal(calls,1);assert.equal(preserved,true);
 });
}
