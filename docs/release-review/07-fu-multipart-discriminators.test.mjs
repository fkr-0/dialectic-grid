import test from "node:test";
import assert from "node:assert/strict";
import { createOpenAICompatibleProvider, analyzeGrid } from "/tmp/dg07-multipart-396034/web/analysis.mjs";

const valid = JSON.stringify({
  summary: "remote",
  unsupportedClaims: [], fallacies: [], counterarguments: [],
  evidenceAssessment: [], strengtheningSuggestions: []
});
const snapshot = { title:"Matrix", rows:1, columns:1, revision:0,
  cells:[{ thesis:"Local claim", antithesis:"Local counter", synthesis:"Local synthesis" }] };
const cases = [
  ["plain string", valid, true],
  ["two text parts", [{type:"text",text:valid.slice(0,40)},{type:"text",text:valid.slice(40)}], true],
  ["mixed tool part silently ignored", [{type:"tool_call",id:"tool1"},{type:"text",text:valid}], true],
  ["mixed image silently ignored", [{type:"image_url",image_url:{url:"data:image/png;base64,AA=="}},{type:"text",text:valid}], true],
  ["refusal silently ignored", [{type:"refusal",refusal:"denied"},{type:"text",text:valid}], true],
  ["nested text.value discarded", [{type:"text",text:{value:valid}}], false],
  ["empty array", [], false],
  ["missing message", undefined, false],
  ["wrong choice shape", null, false],
  ["ambiguous concatenation", [{type:"text",text:valid},{type:"text",text:valid}], false],
  ["unexpected message key ignored", valid, true, {unexpected:"surprise"}],
];
for (const [name, content, success, extras] of cases) {
  test(name, async () => {
    const payload = {choices:[{message:{...(content === undefined ? {} : {content}),...extras}}]};
    if (name === "wrong choice shape") payload.choices = [{delta:{content:valid}}];
    const provider = createOpenAICompatibleProvider({
      endpoint:"https://example.invalid/v1",model:"fake",fetchImpl:async()=>({
        ok:true,text:async()=>JSON.stringify(payload)
      })
    });
    const result = await analyzeGrid(snapshot,{provider,now:()=>"2026-11-20T00:00:00Z"});
    assert.equal(Boolean(result.semanticProvider),success);
    assert.equal(result.grid.populatedCells,1);
    assert.equal(result.cells[0].layers.thesis.text,"Local claim");
    assert.equal(result.engine.mode,success?"hybrid-api":"local");
    assert.equal(Boolean(result.providerError),!success);
  });
}
