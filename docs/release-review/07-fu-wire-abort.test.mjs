import test from 'node:test';
import assert from 'node:assert/strict';
import { createOpenAICompatibleProvider } from '../../web/analysis.mjs';

const limit = 262144;
const envelope = JSON.stringify({choices:[{message:{content:'{}'}}]});
const snapshot = {title:'x', rows:0, columns:0, cells:[]};
const localReport = {summary:'x',totals:{},cells:[]};
const sleep = (ms) => new Promise(resolve => setTimeout(resolve,ms));

function mockTransport(body, sizes, {declared, delay=0, honorAbort=true, failText=false}={}) {
  const metrics={bytesRead:0,cancelled:false,textCalls:0,aborted:false};
  const fetchImpl=async (_url,{signal}) => {
    signal?.addEventListener('abort',()=>{metrics.aborted=true;},{once:true});
    const bytes=new TextEncoder().encode(body);
    const chunks=[];let offset=0,i=0,cursor=0;
    while(offset<bytes.length){const n=Math.min(sizes[i++%sizes.length],bytes.length-offset);chunks.push(bytes.slice(offset,offset+n));offset+=n;}
    const stream=new ReadableStream({
      async pull(controller) {
        if(delay) await sleep(delay);
        if(honorAbort && signal?.aborted){metrics.cancelled=true;controller.error(new DOMException('aborted','AbortError'));return;}
        const next=chunks[cursor++];
        if(!next){controller.close();return;}
        metrics.bytesRead+=next.byteLength;
        controller.enqueue(next);
      },
      cancel(){metrics.cancelled=true;}
    });
    return {ok:true,status:200,headers:new Headers({'Content-Length':String(declared??bytes.length)}),
      async text(){metrics.textCalls++;if(failText)throw new Error('text rejected');return await new Response(stream).text();}};
  };
  return {fetchImpl,metrics};
}
const provider=(fetchImpl,timeoutMs=1000)=>createOpenAICompatibleProvider({endpoint:'https://example.invalid/v1',model:'m',fetchImpl,timeoutMs});
async function run(fetchImpl,timeoutMs){return provider(fetchImpl,timeoutMs).analyze({snapshot,localReport});}

test('262144 accepted, 262145 rejected across 1-byte and mixed chunks, despite lying Content-Length',async()=>{
 for(const sizes of [[1],[13,4096,7,8192]]){
  for(const [length,accepted,declared] of [[limit,true,limit+900],[limit+1,false,2]]){
   const body=envelope+' '.repeat(length-envelope.length);
   const {fetchImpl,metrics}=mockTransport(body,sizes,{declared});
   if(accepted) assert.deepEqual(await run(fetchImpl),{});
   else await assert.rejects(run(fetchImpl),/too large/);
   assert.equal(metrics.bytesRead,length);
   assert.equal(metrics.textCalls,1);
  }
 }
});
test('response.text rejection propagates as non-timeout',async()=>{
 const {fetchImpl}=mockTransport(envelope,[11],{failText:true});
 await assert.rejects(run(fetchImpl),/text rejected/);
});
test('abort-aware delayed stream rejects with timeout; no explicit reader.cancel()',async()=>{
 const {fetchImpl,metrics}=mockTransport(envelope,[1],{delay:15,honorAbort:true});
 await assert.rejects(run(fetchImpl,20),/timed out/);
 assert.equal(metrics.aborted,true);
 assert.equal(metrics.cancelled,true);
});
test('abort-ignoring injected text is not bounded by timeout',async()=>{
 let aborted=false;
 const fetchImpl=async (_url,{signal})=>{signal.addEventListener('abort',()=>{aborted=true;});return {ok:true,text:async()=>{await sleep(35);return envelope;}};};
 assert.deepEqual(await run(fetchImpl,5),{});
 assert.equal(aborted,true);
});
test('HTTP error response.text rejection loses diagnostic, retains status',async()=>{
 const fetchImpl=async()=>({ok:false,status:503,text:async()=>{throw new Error('read failed');}});
 await assert.rejects(run(fetchImpl),/HTTP 503$/);
});
