import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import vm from 'node:vm';
import { createOpenAICompatibleProvider } from '../web/analysis.mjs';

const LIMIT = 262144;
const snapshot = { title:'byte-header-oracle', rows:1, columns:1, revision:0, cells:[{thesis:'',antithesis:'',synthesis:''}] };
const localReport = { cells:[], summary:'', totals:{} };
const encoder = new TextEncoder();
const sha = (bytes) => createHash('sha256').update(bytes).digest('hex');
const results = [];

function envelope(n, character) {
  // Ensure that the actual HTTP JSON response is syntactically valid.
  const prefix = '{"choices":[{"message":{"content":"{\\"ok\\":true}"}}],"padding":"';
  const suffix = '"}';
  const base = encoder.encode(prefix + suffix).length;
  const width = encoder.encode(character).length;
  const pad = (n - base) % width;
  return encoder.encode(prefix + 'x'.repeat(pad) + character.repeat((n - base - pad) / width) + suffix);
}
function chunks(bytes, split) {
  if (!split) return [bytes];
  const out = [];
  for(let pos=0; pos<bytes.length; pos+=split) out.push(bytes.subarray(pos, pos+split));
  return out;
}
async function strictMeter(response) {
  const reader=response.body.getReader();
  let count=0, reads=0;
  try {
    for (;;) {
      const next=await reader.read(); reads++;
      if(next.done) return { accepted:true, bytes:count, reads, eof:true };
      if (!ArrayBuffer.isView(next.value) || Object.prototype.toString.call(next.value)!=='[object Uint8Array]') throw Error('bad chunk');
      count+=next.value.byteLength;
      if(count>LIMIT) { await reader.cancel('byte budget'); return {accepted:false,bytes:count,reads,eof:false}; }
    }
  } finally { reader.releaseLock(); }
}
async function run(name, bytes, opts={}) {
  const header=opts.header ?? String(bytes.length);
  const parts=opts.parts ?? chunks(bytes, opts.split);
  let pulled=0, cancelled=0;
  const response=() => new Response(new ReadableStream({
    pull(controller) {
      if(pulled === parts.length) { controller.close(); return; }
      controller.enqueue(parts[pulled++]);
    },
    cancel(){ cancelled++; }
  }),{headers:{'Content-Length':header,'Content-Type':'application/json'}});
  const reference=await strictMeter(response());
  assert.equal(reference.bytes >= bytes.length || !reference.accepted,true);
  const refReads=reference.reads;
  pulled=0; cancelled=0;
  let providerError=null, providerAccepted=false;
  try {
    await createOpenAICompatibleProvider({endpoint:'https://offline.invalid',model:'fake',fetchImpl:async()=>response(),timeoutMs:2000})
      .analyze({snapshot,localReport});
    providerAccepted=true;
  } catch (error) {providerError=String(error.message);}
  // The provider parses the native Response rather than enforcing a 256 KiB cap.
  assert.equal(providerAccepted,true,name+': '+providerError);
  assert.equal(reference.accepted,bytes.length<=LIMIT,name+' strict threshold');
  if(bytes.length===LIMIT) assert.equal(reference.eof,true,'equality requires EOF');
  if(bytes.length>LIMIT) assert.equal(reference.eof,false,'over-limit must stop before EOF');
  results.push({name,bytes:bytes.length,sha256:sha(bytes),header,strictAccepted:reference.accepted,strictBytes:reference.bytes,strictReads:refReads,strictEOF:reference.eof,providerAccepted,providerError,providerPulls:pulled,providerCancels:cancelled});
}
const astral='😀';
for(const n of [262143,262144,262145]) {
  // 37? envelope overhead is not necessarily congruent modulo four; use a one-byte ASCII pad.
  const base=encoder.encode('{"choices":[{"message":{"content":"{\\"ok\\":true}"}}],"padding":""}').length;
  const pad=(n-base)%4;
  const bytes=encoder.encode('{"choices":[{"message":{"content":"{\\"ok\\":true}"}}],"padding":"'+ 'x'.repeat(pad)+astral.repeat((n-base-pad)/4)+'"}');
  assert.equal(bytes.length,n);
  await run('astral-'+n,bytes,{split:3,header:String(n)});
}
const normal=envelope(262144,'x');
await run('header-understated',normal,{header:'1',split:31});
await run('header-overstated',normal,{header:'999999999',split:31});
const replacement=envelope(262145,'�');
await run('replacement-over-budget',replacement,{split:2,header:'262144'});
// A cross-realm view is accepted by Node Response's Web Streams boundary.
const realmBytes=encoder.encode(JSON.stringify({choices:[{message:{content:JSON.stringify({ok:true})}}]}));
const realm=vm.runInNewContext('new Uint8Array('+JSON.stringify([...realmBytes])+')');
assert.equal(realm instanceof Uint8Array,false);
await run('cross-realm-view',Uint8Array.from(realm),{parts:[realm],header:String(realm.byteLength)});
// A detached view has zero byteLength; stream enqueue behavior is Node-specific.
const detached=new Uint8Array([1,2,3]);structuredClone(detached.buffer,{transfer:[detached.buffer]});
assert.equal(detached.byteLength,0);
let detachError=null;
try {new ReadableStream({start(c){c.enqueue(detached);}});} catch(e){detachError=e.name;}
console.log(JSON.stringify({node:process.version,limit:LIMIT,cases:results,detached:{byteLength:detached.byteLength,enqueueError:detachError}},null,2));
