import assert from 'node:assert/strict';
console.log('node=' + process.version);
const cases = [
  ['text', () => new Response('quota exceeded', {status:429})],
  ['manual-error', () => new Response(new ReadableStream({start(c){c.error(new Error('stream exploded'));}}),{status:429})],
  ['delayed-error', () => new Response(new ReadableStream({start(c){setTimeout(()=>c.error(new Error('delayed explosion')),10);}}),{status:429})],
  ['abort-aware', signal => new Response(new ReadableStream({start(c){signal.addEventListener('abort',()=>c.error(new DOMException('aborted','AbortError')),{once:true});}}),{status:429})],
  ['abort-ignoring', () => new Response(new ReadableStream({start(c){setTimeout(()=>c.enqueue(new TextEncoder().encode('late body')),25);setTimeout(()=>c.close(),30);}}),{status:429})],
];
async function classify(response){let detail='';try{detail=(await response.text()).slice(0,240);}catch{detail='';}throw new Error('AI endpoint failed with HTTP '+response.status+(detail?': '+detail:''));}
for(const [name,make] of cases){const ac=new AbortController();const response=make(ac.signal);const marks=[];const abortTimer=setTimeout(()=>{marks.push('abort');ac.abort();},5);let result;try{await classify(response);}catch(e){result=e.name+': '+e.message;}finally{clearTimeout(abortTimer);}console.log(name+' | '+marks.join(',')+' | '+result);assert.match(result,/HTTP 429/);}
