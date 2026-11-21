import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import assert from "node:assert/strict";

const shas = ["25b4265de3afcd0847f22a4fe389b73e6662857a", "7f07e44"];
const cases = ["plain-mutate", "shallow-freeze", "deep-freeze", "readonly-clone", "null-prototype", "deep-freeze-throw"];
const hash = (s) => createHash("sha256").update(s).digest("hex");
function deepFreeze(x) {
  if (x && typeof x === "object" && !Object.isFrozen(x)) {
    Object.values(x).forEach(deepFreeze);
    Object.freeze(x);
  }
  return x;
}
function clone(x) { return JSON.parse(JSON.stringify(x)); }
function nullObject(x) {
  if (Array.isArray(x)) return x.map(nullObject);
  if (x && typeof x === "object") return Object.assign(Object.create(null),
    Object.fromEntries(Object.entries(x).map(([k,v]) => [k,nullObject(v)])));
  return x;
}
const snapshot = { title:"Freeze probe", rows:1, columns:1, revision:3,
  cells:[{thesis:"Evidence from a 2020 study should be checked.",antithesis:"But claims need scrutiny.",synthesis:"Compare independent sources."}] };
for (const sha of shas) {
  const source=execFileSync("git",["show",sha+":web/analysis.mjs"],{encoding:"utf8"});
  const mod=await import("data:text/javascript;base64,"+Buffer.from(source).toString("base64"));
  for(const name of cases) {
    let observations={};
    const provider={async analyze({localReport}) {
      let input=localReport;
      if(name==="shallow-freeze") Object.freeze(input);
      if(name==="deep-freeze" || name==="deep-freeze-throw") deepFreeze(input);
      if(name==="readonly-clone") input=deepFreeze(clone(input));
      if(name==="null-prototype") input=nullObject(input);
      observations.isSame=input===localReport;
      observations.isFrozen=Object.isFrozen(input);
      observations.nestedFrozen=Object.isFrozen(input.grid);
      const before=localReport.grid.title;
      try { input.grid.title="INJECTED"; observations.mutation="accepted"; }
      catch(e) { observations.mutation=e.name; }
      observations.originalMutated=localReport.grid.title!==before;
      if(name==="deep-freeze-throw") throw new Error("provider intentionally failed");
      return {summary:"Provider OK",unsupportedClaims:[],fallacies:[],
        counterarguments:[],evidenceAssessment:[],strengtheningSuggestions:[]};
    }};
    let report, error;
    try { report=await mod.analyzeGrid(clone(snapshot),{provider,now:()=> "2026-11-21T00:00:00.000Z"}); }
    catch(e){error=e.message;}
    let jsonHash=null, markdownHash=null, jsonBytes=0, markdownBytes=0;
    if(report) {
      const json=mod.analysisReportToJson(report), markdown=mod.analysisReportToMarkdown(report);
      jsonHash=hash(json);markdownHash=hash(markdown);jsonBytes=Buffer.byteLength(json);markdownBytes=Buffer.byteLength(markdown);
    }
    const result={sha,case:name,...observations,error:error??null,mode:report?.engine.mode??null,
      providerError:report?.providerError??null,semantic:!!report?.semanticProvider,
      jsonSha256:jsonHash,markdownSha256:markdownHash,jsonBytes,markdownBytes};
    assert.equal(result.originalMutated,name==="plain-mutate"||name==="shallow-freeze");
    console.log(JSON.stringify(result));
  }
}
