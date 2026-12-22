import test from 'node:test';
import assert from 'node:assert/strict';
import { analyzeGrid, createOpenAICompatibleProvider } from '../../web/analysis.mjs';
const enc = new TextEncoder();
const utf8 = s => enc.encode(s);
const envelope = summary => JSON.stringify({choices:[{message:{content:JSON.stringify({summary})}}]});
const snapshot = {title:'native',rows:1,columns:1,revision:1,cells:[{thesis:'A',antithesis:'B',synthesis:'C'}]};
function fixture(chunks, status=200) {
  const metrics={bytes:0,chunks:0,pulls:0,cancels:0};
  let cursor=0;
  const body=new ReadableStream({
    pull(c) {
      metrics.pulls++;
      if(cursor===chunks.length) return c.close();
      const b=chunks[cursor++];
      assert.ok(b instanceof Uint8Array);
      metrics.bytes+=b.byteLength; metrics.chunks++; c.enqueue(b);
    },
    cancel() {metrics.cancels++;}
  },{highWaterMark:0});
  return {response:new Response(body,{status}),metrics};
}
async function run(response) {
  const provider=createOpenAICompatibleProvider({endpoint:'https://invalid.example/v1',model:'offline',fetchImpl:async()=>response,timeoutMs:1000});
  return analyzeGrid(snapshot,{provider,now:()=> '2026-11-21T00:00:00.000Z'});
}
test('invalid UTF-8 inside valid JSON becomes replacement U+FFFD',async()=>{
  const raw=utf8(envelope('A?B')), pos=raw.indexOf(0x3f);
  assert.ok(pos>0);raw[pos]=0xc3;
  const {response,metrics}=fixture([raw]);
  assert.equal((await run(response)).semanticProvider.summary,'A\uFFFD B'.replace(' ',''));
  assert.equal(metrics.bytes,raw.byteLength);assert.equal(metrics.chunks,1);
});
test('split 4-byte UTF-8 scalar survives chunk boundaries',async()=>{
  const raw=utf8(envelope('A🧪B')),p=raw.indexOf(0xf0);
  assert.ok(p>0);
  const {response,metrics}=fixture([raw.subarray(0,p+1),raw.subarray(p+1,p+3),raw.subarray(p+3)]);
  assert.equal((await run(response)).semanticProvider.summary,'A🧪B');
  assert.equal(metrics.bytes,raw.byteLength);assert.equal(metrics.chunks,3);
});
test('leading UTF-8 BOM is ignored by native Response.json',async()=>{
  const raw=utf8(envelope('bom')),bom=Uint8Array.of(0xef,0xbb,0xbf);
  const {response,metrics}=fixture([bom,raw]);
  assert.equal((await run(response)).semanticProvider.summary,'bom');
  assert.equal(metrics.bytes,raw.byteLength+3);
});
test('malformed JSON fails after all bytes consumed',async()=>{
  const raw=utf8('{"choices":['),{response,metrics}=fixture([raw]);
  await assert.rejects(run(response),SyntaxError);
  assert.equal(metrics.bytes,raw.byteLength);
});
test('oversize astral input is fully parsed before semantic truncation',async()=>{
  const raw=utf8(envelope('🧪'.repeat(100000)));
  assert.ok(raw.byteLength>400000);
  const {response,metrics}=fixture([raw.subarray(0,100),raw.subarray(100)]);
  const result=await run(response);
  assert.equal(result.engine.mode,'hybrid-api');
  assert.ok(result.semanticProvider.summary.length<=4000);
  assert.equal(metrics.bytes,raw.byteLength);assert.equal(metrics.chunks,2);
});
test('HTTP 503 native text reads full malformed UTF-8 error body',async()=>{
  const raw=new Uint8Array(300003).fill(0x61);raw.set([0xc3,0x28,0xff],0);
  const {response,metrics}=fixture([raw],503);
  await assert.rejects(run(response),/HTTP 503/);
  assert.equal(metrics.bytes,raw.byteLength);
});
