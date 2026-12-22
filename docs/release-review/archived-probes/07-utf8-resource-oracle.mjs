import assert from 'node:assert/strict';
import vm from 'node:vm';
import { createOpenAICompatibleProvider } from '../web/analysis.mjs';

const snapshot={title:'oracle',rows:1,columns:1,revision:0,cells:[{thesis:'',antithesis:'',synthesis:''}]};
const valid={choices:[{message:{content:'{"ok":true}'}}]};
const cases=[];
async function probe(name, opts={}, reject=false) {
  const count={reads:0,cancels:0,bodyGets:0,jsons:0,texts:0};
  const response={
    ok:opts.ok??true,status:opts.status??200,
    headers:{get(){return opts.contentLength??null;}},
    get body(){count.bodyGets++;if(opts.bodyThrows)throw Error('body getter');return {getReader(){return {read(){count.reads++;return Promise.resolve(opts.chunk);},cancel(){count.cancels++;}};}};},
    async json(){count.jsons++;if(opts.jsonReject)throw Error('json reject');return valid;},
    async text(){count.texts++;return opts.detail??'';}
  };
  let err=null;
  try{await createOpenAICompatibleProvider({endpoint:'https://offline.invalid',model:'fake',fetchImpl:async()=>response,timeoutMs:20}).analyze({snapshot,localReport:{cells:[],summary:'',totals:{}}});}catch(e){err=e.message;}
  assert.equal(Boolean(err),reject,`${name}: ${err}`);assert.equal(count.reads,0);assert.equal(count.cancels,0);assert.equal(count.bodyGets,0);
  cases.push({name,error:err,...count});
}
await probe('zero-length infinite iterator',{chunk:{done:false,value:new Uint8Array(0)}});
await probe('16 MiB single chunk',{chunk:{done:false,value:new Uint8Array(16*1024*1024)}});
for(const n of [262144,262145])await probe('inclusive byte boundary '+n,{chunk:{done:false,value:new Uint8Array(n)}});
await probe('cross-realm view',{chunk:{done:false,value:vm.runInNewContext('new Uint8Array([1,2])')}});
const detached=new Uint8Array(8);structuredClone(detached.buffer,{transfer:[detached.buffer]});assert.equal(detached.byteLength,0);
await probe('detached view',{chunk:{done:false,value:detached}});
await probe('throwing body getter',{bodyThrows:true});
await probe('invalid done/value',{chunk:{done:true,value:new Uint8Array([1])}});
await probe('missing done',{chunk:{value:null}});
await probe('understated Content-Length',{contentLength:'1',chunk:{done:false,value:new Uint8Array(262145)}});
await probe('overstated Content-Length',{contentLength:'999999999',chunk:{done:true}});
await probe('JSON reject',{jsonReject:true},true);
await probe('HTTP 503',{ok:false,status:503,detail:'unavailable'},true);
console.log(JSON.stringify({node:process.version,cases},null,2));
