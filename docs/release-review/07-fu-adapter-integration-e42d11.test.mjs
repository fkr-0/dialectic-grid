import test from 'node:test';
import assert from 'node:assert/strict';
import { analyzeGrid, createOpenAICompatibleProvider, LOCAL_ANALYSIS_ENGINE } from '../../web/analysis.mjs';

const snapshot = {title:'Offline integration',rows:1,columns:1,revision:7,cells:[{thesis:'Measured claim.',antithesis:'Alternative hypothesis.',synthesis:'Compare evidence.'}]};
const value = {summary:'Fixture',unsupportedClaims:[],fallacies:[],counterarguments:[],evidenceAssessment:[],strengtheningSuggestions:[]};
const envelope = () => ({choices:[{message:{content:JSON.stringify(value)}}]});
const wire = () => JSON.stringify(envelope());
async function execute(makeResponse) {
  let calls=0;
  const provider=createOpenAICompatibleProvider({endpoint:'http://localhost:4567/v1',model:'offline',
    fetchImpl:async (_url,opts)=>{calls++;assert.equal(opts.method,'POST');return makeResponse();}});
  const report=await analyzeGrid(snapshot,{provider,now:()=> '2026-11-21T00:00:00Z'});
  assert.equal(calls,1);
  assert.equal(report.grid.revision,7);
  assert.equal(report.totals.populatedCells,1);
  return report;
}
function fallback(report) {
  assert.equal(report.engine.name,LOCAL_ANALYSIS_ENGINE);
  assert.equal(report.engine.mode,'local');
  assert.equal(report.semanticProvider,null);
  assert.match(report.providerError,/^Remote analysis unavailable; local results preserved \(invalid response or connection failure\)\.$/);
}
function success(report) {
  assert.equal(report.engine.mode,'hybrid-api');
  assert.equal(report.semanticProvider.summary,'Fixture');
  assert.equal(report.providerError,undefined);
}
test('200 stream-only valid envelope: reader untouched and local fallback',async()=>{
  let reads=0,cancels=0;
  const report=await execute(()=>({ok:true,status:200,body:{getReader(){reads++;return {read:async()=>({done:true}),cancel:async()=>{cancels++;}};}}}));
  fallback(report);assert.equal(reads,0);assert.equal(cancels,0);
});
test('200 stream-only malformed envelope: reader untouched',async()=>{
  let reads=0;
  fallback(await execute(()=>({ok:true,status:200,body:{getReader(){reads++;throw Error('unreachable');}}})));
  assert.equal(reads,0);
});
test('200 stream-only invalid UTF-8 bytes: decoder and reader untouched',async()=>{
  let reads=0;const invalid=Uint8Array.of(0xc3,0x28,0xff);
  fallback(await execute(()=>({ok:true,status:200,body:{getReader(){reads++;return {read:async()=>({done:false,value:invalid})};}}})));
  assert.equal(reads,0);
});
test('json()-only explicit fixture succeeds',async()=>{
  let jsonCalls=0;
  success(await execute(()=>({ok:true,status:200,json:async()=>{jsonCalls++;return envelope();}})));
  assert.equal(jsonCalls,1);
});
test('json()-only malformed fixture preserves local and redacts detail',async()=>{
  const report=await execute(()=>({ok:true,status:200,json:async()=>({private:'SECRET'})}));
  fallback(report);assert.doesNotMatch(report.providerError,/SECRET|private/);
});
test('200 text() envelope success without body stream',async()=>{
  let reads=0;
  success(await execute(()=>({ok:true,status:200,text:async()=>wire(),body:{getReader(){reads++;throw Error('unreachable');}}})));
  assert.equal(reads,0);
});
test('Content-Length header getter is never consulted',async()=>{
  let headers=0;
  success(await execute(()=>({ok:true,status:200,headers:{get(){headers++;throw Error('header getter');}},text:async()=>wire()})));
  assert.equal(headers,0);
});
test('oversize text with advisory small Content-Length fails locally',async()=>{
  let headers=0;
  fallback(await execute(()=>({ok:true,status:200,headers:{get(){headers++;return '1';}},text:async()=>wire()+' '.repeat(270000)})));
  assert.equal(headers,0);
});
test('non-OK stream-only body not consumed, error sanitized',async()=>{
  let reads=0;
  const report=await execute(()=>({ok:false,status:503,body:{getReader(){reads++;throw Error('SECRET');}}}));
  fallback(report);assert.equal(reads,0);assert.doesNotMatch(report.providerError,/503|SECRET/);
});
test('non-OK text() diagnostic redacted by analyzeGrid',async()=>{
  const report=await execute(()=>({ok:false,status:400,text:async()=> 'SECRET-DIAGNOSTIC'}));
  fallback(report);assert.doesNotMatch(report.providerError,/400|SECRET/);
});
test('local-only mode never needs adapter',async()=>{
  const report=await analyzeGrid(snapshot);
  assert.equal(report.engine.mode,'local');
  assert.equal(report.semanticProvider,null);
  assert.equal(report.providerError,undefined);
});
