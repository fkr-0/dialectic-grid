import assert from 'node:assert/strict';
import { createOpenAICompatibleProvider } from '../web/analysis.mjs';
const snapshot={title:'offline',rows:1,columns:1,revision:0,cells:[{thesis:'',antithesis:'',synthesis:''}]};
const valid={choices:[{message:{content:'{"ok":true}'}}]};
const never=()=>new Promise(()=>{});
function fake(mode){
 const m={reads:0,cancels:0,outstanding:0,peakOutstanding:0,adds:0,removes:0,bodyGets:0,jsons:0};
 function hang(){m.outstanding++;m.peakOutstanding=Math.max(m.outstanding,m.peakOutstanding);return never();}
 let lateResolve;
 const reader={
  read(){m.reads++;if(mode==='read-hangs')return hang();if(mode==='late-read')return new Promise(resolve=>{m.outstanding++;m.peakOutstanding=Math.max(m.outstanding,m.peakOutstanding);lateResolve=()=>{m.outstanding--;resolve({done:false,value:new Uint8Array([1])});};});if(m.reads<=10000)return Promise.resolve({done:false,value:new Uint8Array(0)});return Promise.resolve({done:true});},
  cancel(){m.cancels++;if(mode==='cancel-hangs')return hang();if(mode==='cancel-rejects')return Promise.reject(Error('cancel rejected'));return Promise.resolve();}
 };
 return {m,settleLate:()=>lateResolve?.(),response:{ok:true,status:200,get body(){m.bodyGets++;return {getReader(){return reader;}};},async json(){m.jsons++;return valid;}}};
}
// Local reference, intentionally not a production patch.
async function bounded(response,signal,m,maxEmpty=1024){
 let reader,abort;
 const aborted=new Promise((_,reject)=>{abort=()=>reject(Error('aborted'));signal.addEventListener('abort',abort,{once:true});m.adds++;if(signal.aborted)abort();});
 aborted.catch(()=>{}); // Pre-abort rejects before any read race observes it.
 try {
  if(signal.aborted)throw Error('pre-aborted');
  reader=response.body.getReader();
  let bytes=0,empty=0;
  for(;;){
   const result=await Promise.race([Promise.resolve().then(()=>reader.read()),aborted]);
   if(signal.aborted)throw Error('aborted');
   if(!result||typeof result.done!=='boolean')throw Error('malformed result');
   if(result.done)return {bytes,empty};
   if(!(result.value instanceof Uint8Array))throw Error('malformed chunk');
   bytes+=result.value.byteLength;
   if(bytes>262144)throw Error('byte cap');
   if(result.value.byteLength===0&&++empty>maxEmpty)throw Error('empty cap');
  }
 }catch(error){
  if(reader){try{Promise.resolve(reader.cancel()).catch(()=>{});}catch{}}
  throw error;
 }finally{signal.removeEventListener('abort',abort);m.removes++;}
}
const rows=[];
for(const [mode,shouldAbort,expected,reads,cancels] of [
 ['empty-10k',false,'empty cap',1025,1],
 ['read-hangs',true,'aborted',1,1],
 ['cancel-hangs',false,'empty cap',1025,1],
 ['cancel-rejects',false,'empty cap',1025,1],
 ['pre-abort',true,'pre-aborted',0,0],
 ['late-read',true,'aborted',1,1]
]){
 const f=fake(mode);const ac=new AbortController();
 if(mode==='pre-abort')ac.abort();
 const work=bounded(f.response,ac.signal,f.m).then(()=> 'success',err=>err.message);
 if(shouldAbort&&mode!=='pre-abort')queueMicrotask(()=>ac.abort());
 const result=await Promise.race([work,new Promise(resolve=>setTimeout(()=>resolve('WATCHDOG'),200))]);
 if(mode==='late-read'){f.settleLate();await Promise.resolve();}
 assert.equal(result,expected,mode);assert.equal(f.m.reads,reads,mode);assert.equal(f.m.cancels,cancels,mode);
 assert.equal(f.m.adds,1);assert.equal(f.m.removes,1);
 rows.push({mode,result,...f.m,listenerBalance:f.m.adds-f.m.removes});
}
const baseline=fake('empty-10k');
await createOpenAICompatibleProvider({endpoint:'https://offline.invalid',model:'fake',fetchImpl:async()=>baseline.response,timeoutMs:20}).analyze({snapshot,localReport:{cells:[],summary:'',totals:{}}});
assert.equal(baseline.m.reads,0);assert.equal(baseline.m.cancels,0);assert.equal(baseline.m.bodyGets,0);assert.equal(baseline.m.jsons,1);
console.log(JSON.stringify({node:process.version,baseline:baseline.m,reference:rows},null,2));
