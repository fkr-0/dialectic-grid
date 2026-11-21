import test from "node:test";
import assert from "node:assert/strict";
import { createOpenAICompatibleProvider } from "../../../web/analysis.mjs";
const GOOD = JSON.stringify({summary:"ok",unsupportedClaims:[],fallacies:[],counterarguments:[],evidenceAssessment:[],strengtheningSuggestions:[]});
const context = {snapshot:{title:"test",rows:0,columns:0,revision:0,cells:[]},localReport:{summary:"local baseline",totals:{},cells:[]}};
const cases = [
 ["normal JSON envelope", "wire", {choices:[{message:{content:GOOD}}]}, "ok"],
 ["missing choices", "wire", {}, "reject"],
 ["null message", "wire", {choices:[{message:null}]}, "reject"],
 ["non-object choice", "wire", {choices:[17]}, "reject"],
 ["nested choices", "wire", {choices:[[{message:{content:GOOD}}]]}, "reject"],
 ["array choices with hole", "injected", {choices:Array(1)}, "reject"],
 ["getter on choices throws", "injected", Object.defineProperty({}, "choices",{get(){throw new Error("getter-fired")}}), "getter-fired"],
 ["getter on message throws", "injected", {choices:[Object.defineProperty({}, "message",{get(){throw new Error("message-getter")}})]}, "message-getter"],
 ["inherited choices", "injected", Object.create({choices:[{message:{content:GOOD}}]}), "ok"],
 ["prototype pollution __proto__ own key", "wire", JSON.parse('{"__proto__":{"polluted":true},"choices":[{"message":{"content":'+JSON.stringify(GOOD)+'}}]}'), "ok"],
 ["null choices", "wire", {choices:null}, "reject"],
 ["string choice", "wire", {choices:["hello"]}, "reject"],
 ["object keyed choices", "wire", {choices:{"0":{message:{content:GOOD}}}}, "ok"],
 ["getter returning sparse choices", "injected", {get choices(){return [, {message:{content:GOOD}}]}}, "reject"],
];
for (const [name,kind,payload,want] of cases) {
 test(name+" ["+kind+"]",async()=>{
  const provider=createOpenAICompatibleProvider({endpoint:"http://invalid.test",model:"fixture",fetchImpl:async()=>({ok:true,json:async()=>payload})});
  if(want==="ok") assert.equal((await provider.analyze(context)).summary,"ok");
  else await assert.rejects(provider.analyze(context), e=>want==="reject"?true:String(e).includes(want));
 });
}
