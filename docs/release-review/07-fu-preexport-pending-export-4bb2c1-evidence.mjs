// Host-only deterministic pending-second-run evidence; no app/source edits or network.
import assert from 'node:assert/strict';
import {readFileSync,writeFileSync} from 'node:fs';
import {createHash} from 'node:crypto';
import vm from 'node:vm';
import {analyzeGrid,analysisReportToJson,analysisReportToMarkdown} from '../../web/analysis.mjs';
const sha=x=>createHash('sha256').update(x).digest('hex');
const source=readFileSync(new URL('../../web/app.mjs',import.meta.url),'utf8');
function extract(name,next){const asyncStart=source.indexOf('async function '+name+'() {');const start=asyncStart>=0?asyncStart:source.indexOf('function '+name+'() {');const end=source.indexOf('\nfunction '+next+'(',start);assert(start>=0&&end>start);return source.slice(start,end);}
const handlers=[extract('runAnalysis','exportAnalysisJson'),extract('exportAnalysisJson','exportAnalysisMarkdown'),extract('exportAnalysisMarkdown','cellLabel')].join('\n');
const snapshot=(title,revision)=>({title,revision,rows:1,columns:1,cells:[{thesis:'Claim '+title,antithesis:'Challenge '+title,synthesis:'Synthesis '+title}]});
const providerValue=title=>({summary:'Semantic '+title,unsupportedClaims:[],fallacies:[],counterarguments:[],evidenceAssessment:[],strengtheningSuggestions:[]});
const events=[];
for(const firstMode of ['local','hybrid']) for(const settlement of ['resolve','reject']){
  const firstProvider=firstMode==='hybrid'?{analyze:async()=>providerValue('FIRST')}:null;
  const first=await analyzeGrid(snapshot('FIRST',1),{provider:firstProvider,now:()=> '2026-11-21T12:00:00.000Z'});
  let fulfill,reject;const gate=new Promise((resolve,fail)=>{fulfill=resolve;reject=fail;});
  const button={disabled:false};const exports=[];const statuses=[];
  const ctx={analysisReport:first,workspace:{snapshot:()=>snapshot('SECOND',2)},analysisProvider:()=>null,
    analyzeGrid:()=>gate,analysisReportToJson,analysisReportToMarkdown,$:()=>button,
    renderAnalysis:()=>{},status:(message,kind)=>statuses.push({message,kind:kind??null}),
    download:(filename,bytes,mime)=>exports.push({filename,mime,byteLength:Buffer.byteLength(bytes,'utf8'),sha256:sha(bytes),bytes})};
  vm.createContext(ctx);vm.runInContext(handlers,ctx);
  const pending=vm.runInContext('runAnalysis()',ctx);
  assert(button.disabled===true);
  const pendingIdentity=ctx.analysisReport;
  vm.runInContext('exportAnalysisJson();exportAnalysisMarkdown()',ctx);
  assert.strictEqual(ctx.analysisReport,first);
  assert.equal(exports.length,2);
  assert.equal(exports[0].bytes,analysisReportToJson(first));
  assert.equal(exports[1].bytes,analysisReportToMarkdown(first));
  const pre={runButtonDisabled:button.disabled,reportIdentity:ctx.analysisReport.grid.title,statuses:[...statuses],
    exports:exports.map(({bytes,...rest})=>rest)};
  if(settlement==='resolve') fulfill(await analyzeGrid(snapshot('SECOND',2),{now:()=> '2026-11-21T12:01:00.000Z'}));
  else reject(new Error('deterministic provider rejection'));
  await pending;
  assert.equal(button.disabled,false);
  assert.equal(ctx.analysisReport.grid.title,settlement==='resolve'?'SECOND':'FIRST');
  const post={runButtonDisabled:button.disabled,reportIdentity:ctx.analysisReport.grid.title,statuses:[...statuses]};
  events.push({case:firstMode+'-'+settlement,pre,post});
}
const result={baseline:'25b4265de3afcd0847f22a4fe389b73e6662857a',sourceSha256:sha(source),handlersSha256:sha(handlers),cases:events};
const path=new URL('./07-fu-preexport-pending-export-4bb2c1-evidence.json',import.meta.url);
writeFileSync(path,JSON.stringify(result,null,2)+'\n');
console.log(JSON.stringify({cases:events.length,exportPayloads:events.length*2,sha256:sha(readFileSync(path)),sourceSha256:result.sourceSha256,observations:events.map(x=>({case:x.case,pre:x.pre.reportIdentity,post:x.post.reportIdentity,bytes:x.pre.exports.map(y=>y.byteLength),status:x.pre.statuses.at(-1)?.message}))}));
