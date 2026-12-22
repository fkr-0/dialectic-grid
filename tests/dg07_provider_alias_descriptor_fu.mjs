import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { writeFileSync } from "node:fs";
const shas = ["25b4265de3afcd0847f22a4fe389b73e6662857a", "7f07e44"];
const digest = value => createHash("sha256").update(value).digest("hex");
const snapshot = () => ({ title:"Descriptor fixture",rows:1,columns:1,revision:2,cells:[{thesis:"Every choice should be tested because evidence matters.",antithesis:"Some tests are costly.",synthesis:"Choose bounded tests."}] });
const normal = () => ({summary:"provider ok",unsupportedClaims:[],fallacies:[],counterarguments:[],evidenceAssessment:[],strengtheningSuggestions:[]});
const cases = {
  "sync-getter-throw": ({localReport}) => { Object.defineProperty(localReport.grid,"title",{get(){throw Error("grid-title-getter");},enumerable:true}); return normal(); },
  "await-getter-throw": async ({localReport}) => { await Promise.resolve(); Object.defineProperty(localReport.cells[0],"coordinate",{get(){throw Error("coordinate-getter");},enumerable:true}); return normal(); },
  "proxy-counters": ({localReport}) => { let count=0; localReport.totals=new Proxy(localReport.totals,{get(target,key,receiver){if(key==="cells") count++;return Reflect.get(target,key,receiver);}});const p=normal();p.summary="proxy read count "+count; return p; },
  "nonenumerable-descriptor": ({localReport}) => {Object.defineProperty(localReport.grid,"title",{value:"concealed title",enumerable:false,configurable:true});return normal();},
  "own-getter-provider": ({localReport}) => {const p=normal(); Object.defineProperty(p,"summary",{get(){throw Error("provider-summary-getter");},enumerable:true});return p;},
  "await-proxy-throw": async ({localReport}) => {await Promise.resolve();localReport.cells=new Proxy(localReport.cells,{get(target,key,receiver){if(key==="filter") throw Error("cells-filter-trap");return Reflect.get(target,key,receiver);}});return normal();},
  "own-tojson-poison": ({localReport}) => {localReport.cells[0].toJSON=()=>({injected:"yes"});return normal();},
  "provider-array-getter": ({localReport}) => {const p=normal();Object.defineProperty(p,"fallacies",{get(){throw Error("provider-fallacies-getter");},enumerable:true});return p;}
};
const result={node:process.version, fixture:snapshot(), records:[]};
for (const sha of shas) {
 const src=execFileSync("git",["show",sha+":web/analysis.mjs"],{encoding:"utf8"});
 const mod=await import("data:text/javascript;base64,"+Buffer.from(src).toString("base64"));
 const local=await mod.analyzeGrid(snapshot(),{now:()=> "2026-11-21T00:00:00.000Z"});
 const canonicalJson=mod.analysisReportToJson(local), canonicalMarkdown=mod.analysisReportToMarkdown(local);
 for(const [name,analyze] of Object.entries(cases)){
   const record={sha,case:name,sourceSha256:digest(src),status:"",error:null,jsonSha256:null,markdownSha256:null,jsonChanged:null,markdownChanged:null};
   try {
     const report=await mod.analyzeGrid(snapshot(),{provider:{analyze},now:()=> "2026-11-21T00:00:00.000Z"});
     record.status="resolved";record.mode=report.engine.mode;record.providerError=report.providerError??null;
     for(const [key,fn] of [["json",mod.analysisReportToJson],["markdown",mod.analysisReportToMarkdown]]){
       try {const value=fn(report);record[key+"Sha256"]=digest(value);record[key+"Bytes"]=Buffer.byteLength(value);record[key+"Changed"]=digest(value)!==digest(key==="json"?canonicalJson:canonicalMarkdown);}
       catch(e){record[key+"Error"]=e.name+": "+e.message;}
     }
   } catch(e){record.status="rejected";record.error=e.name+": "+e.message;}
   result.records.push(record);
 }
}
process.stdout.write(JSON.stringify(result,null,2)+"\n");
