import test from "node:test";
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
const load = async (ref) => import("data:text/javascript;base64," + Buffer.from(execFileSync("git", ["show", ref + ":web/analysis.mjs"], { encoding: "utf8" })).toString("base64"));
const versions = { baseline: await load("25b4265"), implementation: await load("7f07e44") };
const snapshot = { title:"Fixed local cell", rows:1, columns:1, revision:1, cells:[{ thesis:"A traceable thesis", antithesis:"A competing account", synthesis:"A limited synthesis" }] };
const semantic = { choices:[{ message:{content:JSON.stringify({summary:"safe", unsupportedClaims:[], fallacies:[], counterarguments:[], evidenceAssessment:[], strengtheningSuggestions:[]})} }] };
const cases = [
 ["text-throws-json-valid", () => ({ok:true,text(){throw Error("credential-token-DO-NOT-ECHO")},json:async()=>semantic})],
 ["text-undefined-json-valid", () => ({ok:true,text:async()=>undefined,json:async()=>semantic})],
 ["text-null-json-valid", () => ({ok:true,text:async()=>null,json:async()=>semantic})],
 ["text-object-json-valid", () => ({ok:true,text:async()=>({malformed:true}),json:async()=>semantic})],
 ["text-only-valid", () => ({ok:true,text:async()=>JSON.stringify(semantic)})],
 ["json-throws-no-text", () => ({ok:true,json(){throw Error("credential-token-DO-NOT-ECHO")}})],
 ["json-missing-no-text", () => ({ok:true})],
 ["null-response", () => null],
 ["undefined-response", () => undefined],
 ["json-undefined-no-text", () => ({ok:true,json:async()=>undefined})],
 ["json-null-no-text", () => ({ok:true,json:async()=>null})],
 ["text-invalid-json", () => ({ok:true,text:async()=>"{invalid",json:async()=>semantic})],
];
for (const [version, module] of Object.entries(versions)) {
 for (const [name, make] of cases) {
  test(version + " / " + name, async () => {
   const provider = module.createOpenAICompatibleProvider({endpoint:"https://example.invalid/v1",model:"offline",fetchImpl:async()=>make()});
   const analyze = () => module.analyzeGrid(snapshot,{provider,now:()=>"2026-11-20T00:00:00.000Z"});
   if (version === "baseline" && ["text-only-valid","json-throws-no-text","json-missing-no-text","null-response","undefined-response","json-undefined-no-text","json-null-no-text"].includes(name)) {
     await assert.rejects(analyze);
     return;
   }
   const result = await analyze();
   assert.equal(result.cells.length,1);
   assert.equal(result.grid.populatedCells,1);
   assert.equal(result.cells[0].thesis,undefined);
   assert.ok(["local","hybrid-api"].includes(result.engine.mode),result.engine.mode);
   assert.doesNotMatch(JSON.stringify(result),/credential-token|DO-NOT-ECHO/);
   console.log("CASE",version,name,"MODE",result.engine.mode,"SUMMARY",result.semanticProvider?.summary ?? "none");
  });
 }
}
