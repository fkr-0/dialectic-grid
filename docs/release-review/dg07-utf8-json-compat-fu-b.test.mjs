import test from 'node:test';
import assert from 'node:assert/strict';
import { analyzeGrid, createOpenAICompatibleProvider } from '../../web/analysis.mjs';

// Injected fetch only; no real provider or network.
const snapshot = {title:'Boundary',rows:1,columns:1,revision:1,cells:[{thesis:'A',antithesis:'B',synthesis:'C'}]};
const now = () => '2026-11-21T00:00:00Z';
const envelope = content => ({choices:[{message:{content}}]});
const valid = summary => envelope(JSON.stringify({summary}));
function execute(response, timeoutMs=1000) {
  const provider=createOpenAICompatibleProvider({endpoint:'https://invalid.example/v1',model:'fixture',timeoutMs,
    fetchImpl:async()=>response});
  return analyzeGrid(snapshot,{provider,now});
}
test('json-only response succeeds in hybrid-api',async()=>{
  let count=0;
  const report=await execute({ok:true,async json(){count++;return valid('ok')}});
  assert.equal(count,1);
  assert.equal(report.engine.mode,'hybrid-api');
  assert.equal(report.semanticProvider.summary,'ok');
});
test('missing body with json succeeds',async()=>{
  const report=await execute({ok:true,body:undefined,async json(){return valid('missing body')}});
  assert.equal(report.semanticProvider.summary,'missing body');
});
test('throwing body getter is not evaluated',async()=>{
  let count=0;
  const report=await execute({ok:true,get body(){count++;throw Error('body trap')},
    async json(){return valid('getter ignored')}});
  assert.equal(count,0);
  assert.equal(report.semanticProvider.summary,'getter ignored');
});
test('missing json rejects; local mode is separate',async()=>{
  await assert.rejects(execute({ok:true}),/response\.json is not a function/);
  const local=await analyzeGrid(snapshot,{now});
  assert.equal(local.engine.mode,'local');
  assert.equal(local.semanticProvider,null);
});
test('non-cooperative json can outlive abort deadline',async()=>{
  let signal;
  const provider=createOpenAICompatibleProvider({endpoint:'https://invalid.example/v1',model:'fixture',timeoutMs:5,
    fetchImpl:async(_url,options)=>{signal=options.signal;return {ok:true,
      async json(){await new Promise(resolve=>setTimeout(resolve,25));return valid('late')}}}});
  const report=await analyzeGrid(snapshot,{provider,now});
  assert.equal(signal.aborted,true);
  assert.equal(report.engine.mode,'hybrid-api');
  assert.equal(report.semanticProvider.summary,'late');
});
test('json AbortError maps to timeout',async()=>{
  await assert.rejects(execute({ok:true,async json(){
    const e=new Error('aborted');e.name='AbortError';throw e;
  }}),/^Error: AI endpoint timed out$/);
});
test('malformed assistant envelopes and semantic shape reject',async()=>{
  await assert.rejects(execute({ok:true,async json(){return {}}}),/did not contain assistant content/);
  await assert.rejects(execute({ok:true,async json(){return envelope('not-json')}}),/non-JSON content/);
  await assert.rejects(execute({ok:true,async json(){return envelope('[]')}}),/invalid analysis object/);
});
test('HTTP failure without text retains status',async()=>{
  await assert.rejects(execute({ok:false,status:503}),/^Error: AI endpoint failed with HTTP 503$/);
});
