import { test } from "node:test";
import assert from "node:assert/strict";
import { analyzeGrid, createOpenAICompatibleProvider } from "../../../web/analysis.mjs";

const snapshot = { title:"Dual accessor", rows:1, columns:1, revision:0, cells:[{thesis:"Always yes",antithesis:"Maybe no",synthesis:""}] };
const advisory = summary => ({summary,unsupportedClaims:[],fallacies:[],counterarguments:[],evidenceAssessment:[],strengtheningSuggestions:[]});
const envelope = summary => ({choices:[{message:{content:JSON.stringify(advisory(summary))}}]});
const cases = [
  ["both valid conflicting",200,JSON.stringify(envelope("text wins")),envelope("json loses"),"hybrid-api","text wins"],
  ["valid text invalid json",200,JSON.stringify(envelope("text valid")),{invalid:true},"hybrid-api","text valid"],
  ["invalid text valid json",200,"broken",envelope("json valid"),"local",null],
  ["empty text valid json",200,"",envelope("json valid"),"local",null],
  ["wrong text shape valid json",200,JSON.stringify({choices:[]}),envelope("json valid"),"local",null],
  ["text throws valid json",200,new Error("text failure"),envelope("json valid"),"local",null],
  ["valid text json throws",200,JSON.stringify(envelope("text valid")),new Error("json failure"),"hybrid-api","text valid"],
  ["error both disagree",503,"secret text diagnostic",envelope("secret json diagnostic"),"local",null],
  ["error text throws",503,new Error("secret thrown"),envelope("secret json diagnostic"),"local",null],
  ["error valid JSON text",429,JSON.stringify(envelope("secret text advisory")),envelope("secret json advisory"),"local",null],
];
for(const [name,status,textValue,jsonValue,mode,summary] of cases) {
  test(name,async()=>{
    const calls={text:0,json:0};
    const response={ok:status===200,status,
      async text(){calls.text++;if(textValue instanceof Error)throw textValue;return textValue;},
      async json(){calls.json++;if(jsonValue instanceof Error)throw jsonValue;return jsonValue;}
    };
    const provider=createOpenAICompatibleProvider({endpoint:"https://example.invalid/v1",model:"fake",fetchImpl:async()=>response});
    const report=await analyzeGrid(snapshot,{provider});
    assert.equal(report.engine.mode,mode);
    assert.deepEqual(calls,{text:1,json:0});
    if(summary) assert.equal(report.semanticProvider.summary,summary);
    else assert.equal(report.semanticProvider,null);
    if(status!==200) assert.doesNotMatch(JSON.stringify(report),/secret (text|json|thrown)/);
    console.log(JSON.stringify({case:name,status,calls,mode:report.engine.mode,summary:report.semanticProvider?.summary??null}));
  });
}
