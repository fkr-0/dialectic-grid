import assert from "node:assert/strict";
import { pathToFileURL } from "node:url";
const root = process.argv[2];
const { createOpenAICompatibleProvider, analyzeGrid } = await import(pathToFileURL(root + "/web/analysis.mjs"));
const snapshot = { title:"deadline", rows:1, columns:1, revision:0, cells:[{thesis:"Claims require evidence",antithesis:"Test",synthesis:""}] };
const complete = {summary:"ok", unsupportedClaims:[],fallacies:[],counterarguments:[],evidenceAssessment:[],strengtheningSuggestions:[]};
const valid = JSON.stringify({choices:[{message:{content:JSON.stringify(complete)}}]});
const logs = [];
const nativeSetTimeout=globalThis.setTimeout, nativeClearTimeout=globalThis.clearTimeout;
const timers=new Map();
globalThis.setTimeout=(fn,ms,...args)=>{const handle=nativeSetTimeout(fn,ms,...args);if(ms===20) timers.set(handle,false);return handle;};
globalThis.clearTimeout=(handle)=>{if(timers.has(handle))timers.set(handle,true);return nativeClearTimeout(handle);};
const delay = ms => new Promise(resolve=>setTimeout(resolve,ms));
async function probe(name, fetchImpl, fallback=true) {
 let aborts=0, signal;
 const wrapped=async (url,init)=>{signal=init.signal;signal?.addEventListener("abort",()=>aborts++);return fetchImpl(url,init)};
 const provider=createOpenAICompatibleProvider({endpoint:"https://example.invalid/v1",model:"fake",timeoutMs:20,fetchImpl:wrapped});
 let state="pending", err="";
 const ongoing=(fallback ? analyzeGrid(snapshot,{provider}) : provider.analyze({snapshot,localReport:{summary:"test",totals:{},cells:[]}}))
  .then(value=>{state="resolved";return value},error=>{state="rejected";err=error.message;return null});
 await delay(85); // hard 85ms watchdog, independent of provider abort
 const tracked=[...timers.entries()].at(-1);
 const snapshotState={name,aborts,aborted:signal?.aborted??false,state,err,timerCleared:tracked?.[1]??null};
 if(state==="resolved" && fallback){const result=await ongoing;snapshotState.mode=result.engine.mode;snapshotState.providerError=result.providerError;}
 logs.push(snapshotState);
 return snapshotState;
}
const forever=()=>new Promise(()=>{});
await probe("fetch-never-settles",forever);
await probe("body-text-never-settles",async()=>({ok:true,status:200,text:forever}));
await probe("error-body-never-settles",async()=>({ok:false,status:503,text:forever}));
await probe("fetch-respects-abort",(_url,{signal})=>new Promise((_resolve,reject)=>signal.addEventListener("abort",()=>reject(Object.assign(new Error("aborted"),{name:"AbortError"})),{once:true})));
await probe("body-respects-abort",(_url,{signal})=>({ok:true,status:200,text:()=>new Promise((_resolve,reject)=>signal.addEventListener("abort",()=>reject(Object.assign(new Error("aborted"),{name:"AbortError"})),{once:true}))}));
await probe("success-fast",async()=>({ok:true,status:200,text:async()=>valid}));
for(const item of logs) {
 console.log(JSON.stringify(item));
 if(item.name==="fetch-never-settles"){assert.equal(item.aborts,1);assert.equal(item.state,"pending");assert.equal(item.timerCleared,false);}
 if(item.name==="error-body-never-settles"){assert.equal(item.aborts,1);assert.equal(item.state,"pending");}
 if(item.name==="fetch-respects-abort"){assert.equal(item.state,root.includes("web-analysis")?"resolved":"rejected");}
 if(item.name==="body-respects-abort" && root.includes("web-analysis")){assert.equal(item.state,"resolved");assert.equal(item.mode,"local");}
 if(item.name==="success-fast" && root.includes("web-analysis")){assert.equal(item.state,"resolved");assert.equal(item.mode,"hybrid-api");assert.equal(item.aborts,0);assert.equal(item.timerCleared,true);}
}
