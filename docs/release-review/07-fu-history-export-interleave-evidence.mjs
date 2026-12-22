// Host-only source-extracted event-handler test; no DOM, browser, fetch, or source mutation.
import assert from 'node:assert/strict';
import { readFileSync, writeFileSync } from 'node:fs';
import { createHash } from 'node:crypto';
import vm from 'node:vm';
import { analyzeGrid, analysisReportToJson, analysisReportToMarkdown } from '../../web/analysis.mjs';

const source = readFileSync(new URL('../../web/app.mjs', import.meta.url), 'utf8');
const extract = (name, next) => {
  const start = source.indexOf(`async function ${name}() {`) >= 0 ? source.indexOf(`async function ${name}() {`) : source.indexOf(`function ${name}() {`);
  assert.ok(start >= 0, `${name} is present`);
  const end = source.indexOf(`\nfunction ${next}(`, start);
  assert.ok(end > start, `boundary ${name}/${next}`);
  return source.slice(start, end);
};
const handlers = [extract('runAnalysis', 'exportAnalysisJson'), extract('exportAnalysisJson', 'exportAnalysisMarkdown'), extract('exportAnalysisMarkdown', 'cellLabel')].join('\n');
const sha = value => createHash('sha256').update(value).digest('hex');
const snapshot = (title, revision) => ({title, revision, rows:1, columns:1, cells:[{thesis:`Claim ${title}`,antithesis:'Counterpoint',synthesis:'Qualified conclusion'}]});
const local = await analyzeGrid(snapshot('PRIOR', 1), {now:()=> '2026-11-21T00:00:00.000Z'});
const reportFor = async (title, mode) => {
  const report = await analyzeGrid(snapshot(title, title==='OLDER'?2:3), {now:()=> '2026-11-21T00:00:00.000Z'});
  if (mode==='hybrid') {
    report.engine.mode='hybrid-api';
    report.semanticProvider={summary:`Semantic ${title}`, unsupportedClaims:[], fallacies:[], counterarguments:[], evidenceAssessment:[], strengtheningSuggestions:[]};
  }
  return report;
};
const cases=[];
for (const olderMode of ['local','hybrid']) for(const newerMode of ['local','hybrid']) for(const prior of [false,true]) for(const first of ['older','newer']) {
  let current=prior?local:null;
  const captures=[];
  const button={disabled:false};
  const ctx={
    analysisReport:current,
    workspace:{snapshot:()=>snapshot('UNUSED',9)},
    analysisProvider:()=>null,
    analyzeGrid:()=>{throw Error('stub not installed')},
    analysisReportToJson,analysisReportToMarkdown,
    $:()=>button,
    renderAnalysis:()=>{},status:()=>{},
    download:(filename,bytes,mime)=>captures.push({filename,bytes,mime,sha256:sha(bytes),length:Buffer.byteLength(bytes)}),
  };
  vm.createContext(ctx);
  vm.runInContext(handlers,ctx);
  const deferred=[];
  ctx.analyzeGrid=()=>new Promise(resolve=>deferred.push(resolve));
  const older=vm.runInContext('runAnalysis()',ctx);
  const newer=vm.runInContext('runAnalysis()',ctx);
  assert.equal(deferred.length,2);
  const invoke=(stage)=>{
    const before=captures.length;
    vm.runInContext('exportAnalysisJson();exportAnalysisMarkdown()',ctx);
    const result=captures.slice(before);
    assert.equal(result.length,ctx.analysisReport?2:0);
    const ref=ctx.analysisReport;
    if(ref){assert.equal(result[0].bytes,analysisReportToJson(ref));assert.equal(result[1].bytes,analysisReportToMarkdown(ref));}
    return {stage,reference:ref?.grid.title??null,exports:result};
  };
  const timeline=[invoke('both-pending')];
  const firstIndex=first==='newer'?1:0;
  const secondIndex=1-firstIndex;
  const firstName=first==='newer'?'NEWER':'OLDER';
  const secondName=first==='newer'?'OLDER':'NEWER';
  deferred[firstIndex](await reportFor(firstName,first==='newer'?newerMode:olderMode)); await (firstIndex?newer:older);
  timeline.push(invoke(`${first}-resolved-other-pending`));
  deferred[secondIndex](await reportFor(secondName,first==='newer'?olderMode:newerMode)); await (secondIndex?newer:older);
  timeline.push(invoke('both-resolved'));
  assert.deepEqual(timeline.map(x=>x.reference),[prior?'PRIOR':null,firstName,secondName]);
  cases.push({id:`older-${olderMode}_newer-${newerMode}_prior-${prior}_first-${first}`,timeline});
}
const output={sourceSha256:sha(source),handlerSha256:sha(handlers),cases};
const target=new URL('./07-fu-history-export-interleave-evidence.json',import.meta.url);
writeFileSync(target,JSON.stringify(output,null,2)+'\n');
console.log(JSON.stringify({cases:cases.length,events:cases.length*3,exportPairs:cases.reduce((n,c)=>n+c.timeline.filter(e=>e.exports.length===2).length,0),evidenceSha256:sha(readFileSync(target)),sourceSha256:output.sourceSha256}));
