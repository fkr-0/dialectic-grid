import assert from "node:assert/strict";
import { createOpenAICompatibleProvider, analyzeGrid } from "../../web/analysis.mjs";

const snapshot = {title:"privacy probe",rows:1,columns:1,revision:0,cells:[{thesis:"A",antithesis:"B",synthesis:""}]};
const localReport = await analyzeGrid(snapshot);
const secret = "SENSITIVE_CANARY_48721";
const timeoutMs = 25;
const cases = [];
const sleep = (ms) => new Promise(resolve => setTimeout(resolve, ms));
const abortError = () => Object.assign(new Error("aborted"), { name:"AbortError" });
const provider = (fetchImpl) => createOpenAICompatibleProvider({
  endpoint:"https://example.invalid/v1", model:"mock", timeoutMs, fetchImpl,
});
async function run(name, fetchImpl) {
  const p = provider(fetchImpl);
  const start = performance.now();
  const direct = await Promise.race([
    p.analyze({snapshot,localReport}).then(()=>({outcome:"resolved"}), e=>({outcome:"rejected",message:String(e.message)})),
    sleep(160).then(()=>({outcome:"pending"})),
  ]);
  const report = await Promise.race([
    analyzeGrid(snapshot,{provider:p}).then(r=>({outcome:"resolved",mode:r.engine.mode,error:r.providerError??"",body:JSON.stringify(r)})),
    sleep(160).then(()=>({outcome:"pending"})),
  ]);
  const result = {name,direct,report,elapsedMs:Math.round(performance.now()-start)};
  cases.push(result);
  return result;
}
for (const status of [401,403,429,500]) {
  const r = await run("http-"+status+"-body", async()=>({ok:false,status,text:async()=>secret}));
  assert.equal(r.direct.outcome,"rejected");
  assert.match(r.direct.message,/SENSITIVE_CANARY/);
  assert.equal(r.report.mode,"local");
  assert.doesNotMatch(r.report.body,/SENSITIVE_CANARY/);
}
for (const status of [401,403,429,500]) {
  const r = await run("http-"+status+"-text-reject", async()=>({ok:false,status,text:async()=>{throw new Error(secret)}}));
  assert.equal(r.direct.outcome,"rejected");
  assert.doesNotMatch(r.direct.message,/SENSITIVE_CANARY/);
  assert.equal(r.report.mode,"local");
}
for (const status of [401,403,429,500]) {
  const r = await run("http-"+status+"-text-hang", async()=>({ok:false,status,text:()=>new Promise(()=>{})}));
  assert.equal(r.direct.outcome,"pending");
  assert.equal(r.report.outcome,"pending");
}
{
  const r = await run("fetch-abort-aware", (_url,{signal})=>new Promise((_resolve,reject)=>{
    signal.addEventListener("abort",()=>reject(abortError()),{once:true});
  }));
  assert.equal(r.direct.outcome,"rejected");
  assert.match(r.direct.message,/timed out/);
  assert.equal(r.report.mode,"local");
  assert.match(r.report.error,/invalid response or connection failure/);
}
{
  const r = await run("fetch-abort-ignorant",()=>new Promise(()=>{}));
  assert.equal(r.direct.outcome,"pending");
}
{
  const r = await run("delayed-response-after-timeout",()=>new Promise(resolve=>setTimeout(()=>resolve({ok:false,status:500,text:async()=>secret}),70)));
  assert.equal(r.direct.outcome,"rejected");
  assert.match(r.direct.message,/SENSITIVE_CANARY/);
}
{
  const r = await run("response-text-abort-aware",async(_url,{signal})=>({ok:false,status:429,text:()=>new Promise((_resolve,reject)=>{
    signal.addEventListener("abort",()=>reject(abortError()),{once:true});
  })}));
  assert.equal(r.direct.outcome,"rejected");
  assert.match(r.direct.message,/HTTP 429/);
  assert.doesNotMatch(r.direct.message,/timed out/);
}
console.log(JSON.stringify(cases,null,2));
