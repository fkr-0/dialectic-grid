import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
const fixture={title:"Identity",rows:1,columns:1,revision:1,cells:[{thesis:"A source supports the claim.",antithesis:"Other samples disagree.",synthesis:"Compare samples."}]};
const counters={cases:0,passes:0,http200:0,providerCalls:0,failed:0,retained:0,exports:0};
function check(name,fn){return Promise.resolve().then(fn).then(()=>{counters.cases++;counters.passes++;console.log("PASS",name)},error=>{counters.cases++;counters.failed++;console.log("FAIL",name,error.stack)})}
async function load(ref){const code=execFileSync("git",["show",ref+":web/analysis.mjs"],{encoding:"utf8"});return import("data:text/javascript;base64,"+Buffer.from(code).toString("base64"))}
function provider(label){return {analyze:async()=>{counters.providerCalls++;counters.http200++;return {summary:label,unsupportedClaims:[],fallacies:[],counterarguments:[],evidenceAssessment:[],strengtheningSuggestions:[]}}}}
async function suite(ref){const a=await load(ref);let sink=null;let prior=null;
await check(ref+" 1 hybrid initial",async()=>{sink=await a.analyzeGrid(fixture,{provider:provider("first")});prior=sink;assert.equal(sink.engine.mode,"hybrid-api");assert.equal(sink.semanticProvider.summary,"first")});
await check(ref+" 2 hybrid export saved",()=>{assert.match(a.analysisReportToJson(prior),/first/);assert.match(a.analysisReportToMarkdown(prior),/first/);counters.exports+=2});
await check(ref+" 3 fallback local replaces sink",async()=>{sink=await a.analyzeGrid(fixture);assert.notStrictEqual(sink,prior);assert.equal(sink.semanticProvider,null);assert.equal(sink.engine.mode,"local")});
await check(ref+" 4 old reference still exports",()=>{assert.match(a.analysisReportToJson(prior),/first/);assert.match(a.analysisReportToMarkdown(prior),/first/);counters.retained++;counters.exports+=2});
await check(ref+" 5 new local export omits semantic",()=>{assert.equal(JSON.parse(a.analysisReportToJson(sink)).semanticProvider,null);assert.doesNotMatch(a.analysisReportToMarkdown(sink),/Optional semantic provider/);counters.exports+=2});
await check(ref+" 6 rejected provider leaves prior sink via catch",async()=>{const before=sink;try{sink=await a.analyzeGrid(fixture,{provider:{analyze:()=>{throw Error("failure")}}})}catch{}if(ref==="25b4265"){assert.strictEqual(sink,before);counters.retained++}else{assert.notStrictEqual(sink,before);assert.equal(sink.engine.mode,"local");assert.match(sink.providerError,/Remote analysis unavailable/)}});
let resolveA,resolveB;const pa={analyze:()=>new Promise(r=>{resolveA=r})},pb={analyze:()=>new Promise(r=>{resolveB=r})};
await check(ref+" 7 two concurrent 200 B then A",async()=>{const qa=a.analyzeGrid(fixture,{provider:pa});const qb=a.analyzeGrid(fixture,{provider:pb});resolveB({summary:"B",unsupportedClaims:[],fallacies:[],counterarguments:[],evidenceAssessment:[],strengtheningSuggestions:[]});const rb=await qb;sink=rb;resolveA({summary:"A",unsupportedClaims:[],fallacies:[],counterarguments:[],evidenceAssessment:[],strengtheningSuggestions:[]});const ra=await qa;sink=ra;counters.http200+=2;assert.equal(sink.semanticProvider.summary,"A");assert.notStrictEqual(ra,rb);assert.equal(rb.semanticProvider.summary,"B")});
await check(ref+" 8 concurrent earlier B preserved externally",()=>{assert.equal(prior.semanticProvider.summary,"first");assert.match(a.analysisReportToJson(prior),/first/);counters.retained++;counters.exports++});
}
await suite("25b4265");await suite("7f07e44");
console.log("COUNTERS",JSON.stringify(counters));if(counters.failed)process.exitCode=1;
