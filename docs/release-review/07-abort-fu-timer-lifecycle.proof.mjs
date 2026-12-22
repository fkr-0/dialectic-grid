import assert from "node:assert/strict";
import { createOpenAICompatibleProvider, analyzeGrid } from "../../web/analysis.mjs";

const good = JSON.stringify({choices:[{message:{content:'{"summary":"ok"}'}}]});
const snapshot = {title:"Timer",rows:1,columns:1,revision:1,cells:[{thesis:"a",antithesis:"b",synthesis:"c"}]};
const localReport = await analyzeGrid(snapshot);
const output = [];
async function scenario(name, behavior, expected) {
  const set = globalThis.setTimeout, clear = globalThis.clearTimeout;
  const timers = new Map(); let next = 1, cleared = 0, aborts = 0, observedSignal, settle;
  globalThis.setTimeout = (fn,ms) => { const id=next++; timers.set(id,{fn,ms}); return id; };
  globalThis.clearTimeout = (id) => { if(timers.delete(id)) cleared++; };
  const fetchImpl = async (_url,{signal}) => {
    observedSignal=signal;
    signal.addEventListener("abort",()=>aborts++);
    return new Promise((resolve,reject)=> { settle={resolve,reject,signal}; behavior?.(settle); });
  };
  try {
    const p=createOpenAICompatibleProvider({endpoint:"https://example.invalid/v1",model:"x",fetchImpl,timeoutMs:10});
    const result=p.analyze({snapshot,localReport});
    await Promise.resolve(); // fetch has been entered and timer registered
    assert.equal(timers.size,1,name+" timer registered");
    const fire=()=> {const [id,rec]=[...timers][0]; timers.delete(id);rec.fn();};
    if(expected.action==="resolve") settle.resolve({ok:true,text:async()=>good});
    if(expected.action==="reject") settle.reject(Object.assign(new Error("upstream"),{name:"TypeError"}));
    if(expected.action==="abort") { fire(); if(expected.cooperative) settle.reject(Object.assign(new Error("aborted"),{name:"AbortError"})); }
    if(expected.action==="duplicate") {fire(); observedSignal.dispatchEvent(new Event("abort")); settle.reject(Object.assign(new Error("aborted"),{name:"AbortError"}));}
    const completion=await Promise.race([result.then(v=>({kind:"resolved",v}),e=>({kind:"rejected",message:e.message})),Promise.resolve().then(()=>Promise.resolve()).then(()=>({kind:"pending"}))]);
    if(expected.action==="abort"&&!expected.cooperative) {
      assert.equal(completion.kind,"pending");
      settle.resolve({ok:true,text:async()=>good});
    }
    const final=await result.then(()=>({kind:"resolved"}),e=>({kind:"rejected",message:e.message}));
    assert.equal(final.kind,expected.kind,name);
    if(expected.message) assert.match(final.message,expected.message);
    assert.equal(timers.size,0,name+" no outstanding fake timer");
    assert.equal(cleared,expected.cleared,name+" clear count");
    assert.equal(aborts,expected.aborts,name+" abort notification count");
    // Implementation does not remove listener from a still retained signal.
    output.push({name,...final,cleared,aborts,signalAborted:observedSignal.aborted});
  } finally {globalThis.setTimeout=set;globalThis.clearTimeout=clear;}
}
await scenario("fast-success",null,{action:"resolve",kind:"resolved",cleared:1,aborts:0});
await scenario("fast-error",null,{action:"reject",kind:"rejected",message:/upstream/,cleared:1,aborts:0});
await scenario("deadline-cooperative",null,{action:"abort",cooperative:true,kind:"rejected",message:/timed out/,cleared:0,aborts:1});
await scenario("deadline-ignored",null,{action:"abort",cooperative:false,kind:"resolved",cleared:0,aborts:1});
await scenario("duplicate-abort-event",null,{action:"duplicate",kind:"rejected",message:/timed out/,cleared:0,aborts:2});
console.log(JSON.stringify(output,null,2));
