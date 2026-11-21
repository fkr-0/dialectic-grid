import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import assert from 'node:assert/strict';
const sha = x => createHash('sha256').update(x).digest('hex');
const refs = ['25b4265de3afcd0847f22a4fe389b73e6662857a','7f07e44'];
const base = () => ({title:'Original title',rows:1,columns:1,revision:7,cells:[{thesis:'Evidence supports this.',antithesis:'But a rebuttal exists.',synthesis:'Compare outcomes.'}],metadata:{owner:'flo',nested:{label:'initial'}}});
const cases = [
 ['nested-cell', ({snapshot})=>{snapshot.cells[0].thesis='PROVIDER EDIT';}],
 ['metadata-nested', ({snapshot})=>{snapshot.metadata.nested.label='PROVIDER EDIT';}],
 ['title-revision', ({snapshot})=>{snapshot.title='PROVIDER EDIT';snapshot.revision=99;}],
 ['cells-replacement', ({snapshot})=>{snapshot.cells=[{thesis:'X',antithesis:'Y',synthesis:'Z'}];}],
 ['local-report-cell', ({localReport})=>{localReport.cells[0].thesis='PROVIDER EDIT';}],
 ['local-report-grid', ({localReport})=>{localReport.grid.title='PROVIDER EDIT';localReport.grid.revision=99;}],
 ['deep-frozen-snapshot', ({snapshot})=>{snapshot.cells[0].thesis='PROVIDER EDIT';}],
 ['cloned-snapshot', ({snapshot})=>{snapshot.cells[0].thesis='PROVIDER EDIT';}],
];
const deepFreeze = x => {Object.freeze(x); for (const v of Object.values(x)) if (v && typeof v==='object' && !Object.isFrozen(v)) deepFreeze(v);return x;};
for(const ref of refs){
 const source=execFileSync('git',['show',ref+':web/analysis.mjs'],{encoding:'utf8'});
 const {analyzeGrid}=await import('data:text/javascript;base64,'+Buffer.from(source).toString('base64'));
 const rows=[];
 for(const [name, mutate] of cases){
   const workspace=base(), before=JSON.stringify(workspace);
   const supplied=name==='deep-frozen-snapshot'?deepFreeze(structuredClone(workspace)):name==='cloned-snapshot'?structuredClone(workspace):workspace;
   let providerError=null;
   const report=await analyzeGrid(supplied,{now:()=> '2026-11-21T00:00:00Z',provider:{analyze:async args=>{try{mutate(args)}catch(e){providerError=e.name}return {summary:'valid',unsupportedClaims:[],fallacies:[],counterarguments:[],evidenceAssessment:[],strengtheningSuggestions:[]};}}});
   const row={case:name,workspaceChanged:JSON.stringify(workspace)!==before,suppliedChanged:JSON.stringify(supplied)!==(name==='deep-frozen-snapshot'||name==='cloned-snapshot'?before:before),providerError,mode:report.engine.mode,reportGridTitle:report.grid.title,reportRevision:report.grid.revision,reportCellSha256:sha(JSON.stringify(report.cells)),workspaceSha256:sha(JSON.stringify(workspace)),jsonSha256:sha(JSON.stringify(report)),markdownSha256:sha('# '+report.grid.title+'\n\n'+JSON.stringify(report,null,2)+'\n')};
   if(name==='deep-frozen-snapshot')assert.equal(row.workspaceChanged,false);
   if(name==='cloned-snapshot')assert.equal(row.workspaceChanged,false);
   rows.push(row);
 }
 console.log(JSON.stringify({ref,sourceSha256:sha(source),cases:rows},null,2));
}
