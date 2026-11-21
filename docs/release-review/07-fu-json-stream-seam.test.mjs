import { test } from "node:test";
import assert from "node:assert/strict";
import { createOpenAICompatibleProvider, analyzeGrid } from "../../web/analysis.mjs";
const CAP=256*1024;
const snapshot={title:"stream fixture",rows:1,columns:1,revision:0,cells:[{thesis:"A",antithesis:"B",synthesis:""}]};
const report={summary:"ok",unsupportedClaims:[],fallacies:[],counterarguments:[],evidenceAssessment:[],strengtheningSuggestions:[]};
const envelope=()=>JSON.stringify({choices:[{message:{content:JSON.stringify(report)}}]});
const fake=(resp,timeoutMs=30)=>createOpenAICompatibleProvider({endpoint:"https://example.invalid",model:"fake",timeoutMs,fetchImpl:async()=>resp});
const run=async(resp,timeoutMs)=>analyzeGrid(snapshot,{provider:fake(resp,timeoutMs)});
function stream(chunks,{hang=false,ignoreCancel=false}={}) {
 let index=0,cancels=0,reads=0;
 const body={getReader:()=>({read:()=>{reads++;if(index<chunks.length)return Promise.resolve({done:false,value:chunks[index++]});return hang?new Promise(()=>{}):Promise.resolve({done:true});},cancel:async()=>{if(!ignoreCancel)cancels++;}})};
 return {body,get cancels(){return cancels},get reads(){return reads}};
}
async function boundedReader(response,{limit=CAP,signal}={}) {
 if(!response.body?.getReader)throw Error("unmetered transport");
 const reader=response.body.getReader();let total=0;const parts=[];
 const abort=()=>{void reader.cancel().catch(()=>{});};
 signal?.addEventListener("abort",abort,{once:true});
 try{
  while(true){
   if(signal?.aborted)throw Object.assign(Error("aborted"),{name:"AbortError"});
   const pending=reader.read();
   const step=signal?await Promise.race([pending,new Promise((_,reject)=>{if(signal.aborted)reject(Object.assign(Error("aborted"),{name:"AbortError"}));else signal.addEventListener("abort",()=>reject(Object.assign(Error("aborted"),{name:"AbortError"})),{once:true});})]):await pending;
   if(step.done)break;
   if(!(step.value instanceof Uint8Array))throw Error("invalid chunk");
   total+=step.value.byteLength;
   if(total>limit)throw Error("too large");
   parts.push(step.value);
  }
  const bytes=new Uint8Array(total);let off=0;for(const p of parts){bytes.set(p,off);off+=p.byteLength;}
  return new TextDecoder("utf-8",{fatal:true}).decode(bytes);
 }finally{signal?.removeEventListener("abort",abort);if(total>limit||signal?.aborted)await Promise.resolve(reader.cancel()).catch(()=>{});}
}
test("baseline accepts raw wire beyond cap after text allocation",async()=>{
 const raw=envelope();const wire=raw+" ".repeat(CAP+1);
 const out=await run({ok:true,status:200,text:async()=>wire});
 assert.equal(out.engine.mode,"local"); // invalid JSON only after full response allocation
 const astral="😀".repeat(70000);
 const wire2=JSON.stringify({choices:[{message:{content:JSON.stringify(report)}}],padding:astral});
 assert.ok(Buffer.byteLength(wire2)>CAP);
 const accepted=await run({ok:true,status:200,text:async()=>wire2});
 assert.equal(accepted.engine.mode,"hybrid-api");
});
test("exact 256KiB and one byte beyond, split UTF8, bad UTF8",async()=>{
 const enc=new TextEncoder();const valid=envelope();const exact=enc.encode(valid+" ".repeat(CAP-Buffer.byteLength(valid)));
 const one=enc.encode(valid+" ".repeat(CAP+1-Buffer.byteLength(valid)));
 assert.equal((await boundedReader(stream([exact]))).length,CAP);
 await assert.rejects(boundedReader(stream([one])),/too large/);
 const unicode=enc.encode("😀");assert.equal(await boundedReader(stream([unicode.subarray(0,1),unicode.subarray(1,3),unicode.subarray(3)])),"😀");
 await assert.rejects(boundedReader(stream([Uint8Array.from([0xF0,0x9F])])),/encoded data|valid/i);
});
test("oversized stream cancellation and content-length distrust",async()=>{
 const s=stream([new Uint8Array(CAP),new Uint8Array(1)]);
 await assert.rejects(boundedReader(s),/too large/);assert.equal(s.cancels,1);
 const dishonest=stream([new Uint8Array(CAP+1)]);dishonest.headers=new Headers({"content-length":"12"});
 await assert.rejects(boundedReader(dishonest),/too large/);
});
test("abort ignoring transport: signal race bounds never-resolving read",async()=>{
 const s=stream([],{hang:true,ignoreCancel:true}),ctrl=new AbortController();
 const pending=boundedReader(s,{signal:ctrl.signal});setTimeout(()=>ctrl.abort(),10);
 await assert.rejects(pending,/aborted/);
});
test("current implementation lacks timeout against abort-ignoring text()",async()=>{
 let aborted=false;
 const provider=fake({ok:true,status:200,text:()=>new Promise(()=>{} )},10);
 const p=provider.analyze({snapshot,localReport:{summary:"",totals:{},cells:[]}});
 const outcome=await Promise.race([p.then(()=>"settled",()=>"rejected"),new Promise(r=>setTimeout(()=>r("still-pending"),40))]);
 assert.equal(outcome,"still-pending");
});
