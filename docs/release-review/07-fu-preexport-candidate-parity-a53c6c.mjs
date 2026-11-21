import assert from 'node:assert/strict';
import { readFileSync, writeFileSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import vm from 'node:vm';

const baseline = '25b4265de3afcd0847f22a4fe389b73e6662857a';
const candidate = '7f07e440acdb1cd5dc9b975ec1f69b23424e27e5';
const hash = x => createHash('sha256').update(x).digest('hex');
const sourceAt = (sha, path) => execFileSync('git', ['show', `${sha}:${path}`], {encoding:'utf8'});
const current = readFileSync(new URL('../../web/app.mjs', import.meta.url), 'utf8');
function extract(source, name, next) {
  const a = source.indexOf(`async function ${name}() {`);
  const start = a >= 0 ? a : source.indexOf(`function ${name}() {`);
  const end = source.indexOf(`\nfunction ${next}(`, start);
  assert(start >= 0 && end > start, `${name} extraction`);
  return source.slice(start, end);
}
function handlers(source) {
  return [extract(source,'runAnalysis','exportAnalysisJson'),extract(source,'exportAnalysisJson','exportAnalysisMarkdown'),extract(source,'exportAnalysisMarkdown','cellLabel')].join('\n');
}
const appBaseline = sourceAt(baseline,'web/app.mjs');
const appCandidate = sourceAt(candidate,'web/app.mjs');
assert.equal(current,appCandidate);
assert.equal(handlers(appBaseline),handlers(appCandidate));
// Both revisions have no imports in analysis.mjs: data URLs load the exact committed module bytes.
async function committedAnalysis(sha) {
  const source=sourceAt(sha,'web/analysis.mjs');
  return {source, module:await import(`data:text/javascript;base64,${Buffer.from(source).toString('base64')}`)};
}
const snapshot=(name, revision)=>({title:name,revision,rows:1,columns:1,cells:[{thesis:`Claim ${name}`,antithesis:`Challenge ${name}`,synthesis:`Synthesis ${name}`}]});
const providerValue=name=>({summary:`Semantic ${name}`,unsupportedClaims:[],fallacies:[],counterarguments:[],evidenceAssessment:[],strengtheningSuggestions:[]});
const records=[];
for(const [revision,sha] of [['baseline',baseline],['candidate',candidate]]) {
  const {module:engine,source}=await committedAnalysis(sha);
  for(const firstMode of ['local','hybrid']) for(const settlement of ['resolve','reject']) {
    const provider=firstMode==='hybrid'?{analyze:async()=>providerValue('FIRST')}:null;
    const first=await engine.analyzeGrid(snapshot('FIRST',1),{provider,now:()=> '2026-11-21T12:00:00.000Z'});
    let fulfill,fail;
    const deferred=new Promise((res,rej)=>{fulfill=res;fail=rej;});
    const button={disabled:false},downloads=[],statuses=[];
    const ctx={analysisReport:first,workspace:{snapshot:()=>snapshot('SECOND',2)},analysisProvider:()=>null,
      analyzeGrid:()=>deferred,analysisReportToJson:engine.analysisReportToJson,analysisReportToMarkdown:engine.analysisReportToMarkdown,
      $:()=>button,renderAnalysis:()=>{},status:(message,kind)=>statuses.push({message,kind:kind??null}),
      download:(filename,bytes,mime)=>downloads.push({filename,mime,byteLength:Buffer.byteLength(bytes,'utf8'),sha256:hash(bytes),bytes})};
    vm.createContext(ctx);vm.runInContext(handlers(revision==='baseline'?appBaseline:appCandidate),ctx);
    const task=vm.runInContext('runAnalysis()',ctx);
    assert.equal(button.disabled,true);
    vm.runInContext('exportAnalysisJson();exportAnalysisMarkdown()',ctx);
    assert.strictEqual(ctx.analysisReport,first);
    assert.equal(downloads.length,2);
    assert.equal(downloads[0].bytes,engine.analysisReportToJson(first));
    assert.equal(downloads[1].bytes,engine.analysisReportToMarkdown(first));
    const pendingStatuses=[...statuses];
    if(settlement==='resolve') fulfill(await engine.analyzeGrid(snapshot('SECOND',2),{now:()=> '2026-11-21T12:01:00.000Z'}));
    else fail(new Error('deterministic rejection'));
    await task;
    assert.equal(button.disabled,false);
    assert.equal(ctx.analysisReport.grid.title,settlement==='resolve'?'SECOND':'FIRST');
    assert.equal(statuses.length,4);
    assert.match(statuses[0].message,/Analyz/i);
    assert.match(statuses[1].message,/JSON/i);
    assert.match(statuses[2].message,/Readable argument-analysis report exported\./i);
    records.push({revision,case:`${firstMode}-${settlement}`,sourceSha256:hash(source),
      pendingReport:first.grid.title,postReport:ctx.analysisReport.grid.title,
      exports:downloads.map(({bytes,...x})=>x),pendingStatuses,finalStatus:statuses[3],statusOrder:statuses.map(x=>x.message)});
  }
}
for(let i=0;i<4;i++) {
  const a=records[i],b=records[i+4];
  assert.equal(a.case,b.case);
  assert.deepEqual(a.exports,b.exports,`byte parity ${a.case}`);
  assert.deepEqual(a.statusOrder,b.statusOrder,`status parity ${a.case}`);
}
const evidence={baseline,candidate,appHashes:{baseline:hash(appBaseline),candidate:hash(appCandidate)},handlerHashes:{baseline:hash(handlers(appBaseline)),candidate:hash(handlers(appCandidate))},records};
const output=new URL('./07-fu-preexport-candidate-parity-a53c6c.json',import.meta.url);
writeFileSync(output,JSON.stringify(evidence,null,2)+'\n');
console.log(JSON.stringify({pass:true,cases:records.length,comparisons:4,hash:hash(readFileSync(output)),summaries:records.map(({revision,case:label,exports,statusOrder})=>({revision,case:label,exports,statusOrder}))}));
