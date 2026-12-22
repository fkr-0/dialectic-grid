import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
const BASE='25b4265de3afcd0847f22a4fe389b73e6662857a', CAND='7f07e44';
const sha=s=>createHash('sha256').update(s).digest('hex');
const cases=[
 ['own-number', c=>Object.defineProperty(c,'toJSON',{value:()=>17}), x=>assert.equal(x,17)],
 ['own-throw', c=>Object.defineProperty(c,'toJSON',{value:()=>{throw Error('TOJSON_SENTINEL')}}), null],
 ['getter-created',c=>Object.defineProperty(c,'toJSON',{get:()=>()=>({poisoned:true})}),x=>assert.deepEqual(x,{poisoned:true})],
 ['inherited',c=>Object.setPrototypeOf(c,{toJSON(){return {inherited:true}}}),x=>assert.deepEqual(x,{inherited:true})],
 ['own-undefined',c=>Object.defineProperty(c,'toJSON',{value:()=>undefined}),x=>assert.equal(x,null)],
 ['own-string',c=>Object.defineProperty(c,'toJSON',{value:()=> 'REPLACED'}),x=>assert.equal(x,'REPLACED')]
];
const snapshot={title:'Provenance fixture', rows:1,columns:1,revision:3,cells:[{thesis:'The policy should change because measurement is available.',antithesis:'The sample may not represent everyone.',synthesis:'Compare the baseline before acting.'}]};
const now=()=>new Date('2026-11-21T00:00:00.000Z');
for(const rev of [BASE,CAND]){
 const resolved=execFileSync('git',['rev-parse',rev+'^{commit}'],{encoding:'utf8'}).trim();
 if(rev===BASE) assert.equal(resolved,BASE);
 const src=execFileSync('git',['show',rev+':web/analysis.mjs'],{encoding:'utf8'});
 const m=await import('data:text/javascript;base64,'+Buffer.from(src).toString('base64'));
 const clean=await m.analyzeGrid(structuredClone(snapshot),{now});
 const original=JSON.parse(m.analysisReportToJson(clean)).cells[0];
 for(const [id,poison,verify] of cases){
  let calls=0;
  const provider={analyze({localReport}){poison(localReport.cells[0]);calls++;return {summary:'OK',unsupportedClaims:[],fallacies:[],counterarguments:[],evidenceAssessment:[],strengtheningSuggestions:[]}}};
  const report=await m.analyzeGrid(structuredClone(snapshot),{provider,now});
  assert.equal(calls,1);
  const md=m.analysisReportToMarkdown(report);
  assert.match(md,/The policy should change because measurement is available/);
  let json=null,error=null;
  try{json=m.analysisReportToJson(report)}catch(e){error=e.message}
  if(id==='own-throw') assert.equal(error,'TOJSON_SENTINEL');
  else {assert.equal(error,null);verify(JSON.parse(json).cells[0])}
  const field=json?JSON.parse(json).cells[0]:undefined;
  const keys=field&&typeof field==='object'&&!Array.isArray(field)?Object.keys(field):[];
  console.log(JSON.stringify({revision:rev,resolved,sourceSha256:sha(src),case:id,error,jsonSha256:json?sha(json):null,markdownSha256:sha(md),jsonCell:field,lostKeys:Object.keys(original).filter(k=>!keys.includes(k)),markdownPreservesCellText:true}));
 }
}
