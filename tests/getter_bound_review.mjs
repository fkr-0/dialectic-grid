import { test } from "node:test";
import assert from "node:assert/strict";
import { analyzeGrid, createOpenAICompatibleProvider } from "../web/analysis.mjs";

const snapshot = { title: "Getter review", rows: 1, columns: 1, revision: 0,
  cells: [{ thesis: "A claim.", antithesis: "A counterclaim.", synthesis: "" }] };
const advisory = JSON.stringify({ summary: "ok", unsupportedClaims: [], fallacies: [],
  counterarguments: [], evidenceAssessment: [], strengtheningSuggestions: [] });
const wire = JSON.stringify({ choices: [{ message: { content: advisory } }] });
async function run(response) {
  const provider = createOpenAICompatibleProvider({
    endpoint: "https://example.invalid/v1", model: "fixture", fetchImpl: async () => response,
  });
  return analyzeGrid(snapshot, { provider });
}
const cases = [
  ["plain text method", () => ({ ok: true, text() { this.calls++; return wire; }, calls: 0 }), 0, 1, "hybrid-api"],
  ["getter text method", () => { let reads = 0; const o = { ok: true, calls: 0, get text() { reads++; this.reads = reads; return function () { this.calls++; return wire; }; } }; return o; }, 2, 1, "hybrid-api"],
  ["stateful getter alternates function", () => { let n=0; return { ok: true, calls:0, get text() { this.reads=++n; return n===1 ? function(){ this.calls++; return wire; } : undefined; } }; }, 2, 0, "local"],
  ["nonfunction text json fallback", () => ({ok:true,text:"nonfunction",calls:0,json(){this.calls++;return JSON.parse(wire);}}),0,1,"hybrid-api"],
  ["json-only receiver method", () => ({ok:true,calls:0,json(){assert.equal(this.ok,true);this.calls++;return JSON.parse(wire);}}),0,1,"hybrid-api"],
  ["receiver-sensitive text", () => ({ok:true,calls:0,text(){assert.equal(this.ok,true);this.calls++;return wire;}}),0,1,"hybrid-api"],
  ["proxy get trap", () => { const o={ok:true,calls:0,text(){this.calls++;return wire;}}; return new Proxy(o,{get(t,k,r){if(k==="text")t.reads=(t.reads||0)+1;return Reflect.get(t,k,r);}}); },2,1,"hybrid-api"],
  ["getter throws on second access", () => { let n=0; return {ok:true,calls:0,get text(){this.reads=++n;if(n===2)throw Error("second read");return function(){this.calls++;return wire;};}};},2,0,"local"],
  ["undefined text json method", () => ({ok:true,text:undefined,calls:0,json(){this.calls++;return JSON.parse(wire);}}),0,1,"hybrid-api"],
  ["text getter returns bound function", () => {let n=0;const o={ok:true,calls:0,get text(){this.reads=++n;return (()=>{this.calls++;return wire;}).bind(this);}};return o;},2,1,"hybrid-api"],
];
for (const [name, factory, expectedReads, expectedCalls, expectedMode] of cases) {
  test(name, async () => {
    const response = factory();
    const report = await run(response);
    assert.equal(response.reads || 0, expectedReads, "text property reads");
    assert.equal(response.calls, expectedCalls, "body accessor invocations");
    assert.equal(report.engine.mode, expectedMode);
  });
}
