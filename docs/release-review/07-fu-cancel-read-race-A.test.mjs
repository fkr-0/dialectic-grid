import assert from 'node:assert/strict';
import { test } from 'node:test';
import { createOpenAICompatibleProvider } from '../../web/analysis.mjs';

// Deterministic checkpoints: no clocks, sleep, network, or live provider.
const deferred = () => { let resolve, reject; const promise = new Promise((a,b) => { resolve=a; reject=b; }); return {promise,resolve,reject}; };
const flush = async () => { await Promise.resolve(); await Promise.resolve(); await Promise.resolve(); };
function tracked() {
  const controller = new AbortController(); const signal = controller.signal;
  let adds=0, removes=0;
  const add=signal.addEventListener.bind(signal), remove=signal.removeEventListener.bind(signal);
  signal.addEventListener=(...a)=>{ adds++; return add(...a); };
  signal.removeEventListener=(...a)=>{ removes++; return remove(...a); };
  return {controller,signal,counts:()=>({adds,removes})};
}

// Proposed helper: the abort loser must never be awaited, even if cancel never settles.
async function proposed(factory, signal) {
  const abortError=()=>signal.reason ?? new DOMException('aborted','AbortError');
  if (signal.aborted) throw abortError();
  const reader=factory();
  let cancelled=false;
  function cancelOnce() {
    if(cancelled) return;
    cancelled=true;
    try { Promise.resolve(reader.cancel()).catch(()=>{}); } catch {}
  }
  let rejectAbort;
  const aborted=new Promise((_,reject)=>{rejectAbort=reject;});
  const onAbort=()=>{cancelOnce();rejectAbort(abortError());};
  signal.addEventListener('abort',onAbort,{once:true});
  try {
    if(signal.aborted) {cancelOnce();throw abortError();}
    let chunks=0;
    for (;;) {
      const next=await Promise.race([Promise.resolve().then(()=>reader.read()),aborted]);
      if(next.done) return chunks;
      chunks++;
    }
  } finally {
    signal.removeEventListener('abort',onAbort);
    if(signal.aborted) cancelOnce();
  }
}

test('abort before factory: no reader, no listeners',async()=>{
  const t=tracked(); t.controller.abort('pre');
  let factories=0;
  await assert.rejects(proposed(()=>{factories++;return {};},t.signal), e=>e==='pre');
  assert.equal(factories,0); assert.deepEqual(t.counts(),{adds:0,removes:0});
});

test('abort synchronously inside factory: cancel once, never read',async()=>{
  const t=tracked();let reads=0,cancels=0;
  await assert.rejects(proposed(()=>{t.controller.abort('factory');return {
    read(){reads++;return {done:true};},cancel(){cancels++;return new Promise(()=>{});}
  };},t.signal),e=>e==='factory');
  assert.equal(reads,0);assert.equal(cancels,1);
  assert.deepEqual(t.counts(),{adds:1,removes:1});
});

test('abort after listener registration but before deferred read invocation',async()=>{
  const t=tracked();let reads=0,cancels=0;
  const task=proposed(()=>({read(){reads++;return {done:true};},cancel(){cancels++;return Promise.reject(Error('ignored'));}}),t.signal);
  t.controller.abort('registered');
  await assert.rejects(task,e=>e==='registered');
  await flush();
  assert.equal(cancels,1);assert.equal(reads,1); // queued microtask may invoke read, result cannot win
  assert.deepEqual(t.counts(),{adds:1,removes:1});
});

for(const outcome of ['fulfill','reject','eof']){
  test('abort before queued read '+outcome+' settlement cannot resurrect result',async()=>{
    const t=tracked(), gate=deferred();let reads=0,cancels=0;
    const task=proposed(()=>({read(){reads++;return gate.promise;},cancel(){cancels++;return Promise.resolve();}}),t.signal);
    await flush();assert.equal(reads,1);
    t.controller.abort('race');
    await assert.rejects(task,e=>e==='race');
    if(outcome==='reject') gate.reject(Error('late read'));
    else gate.resolve(outcome==='eof'?{done:true}:{done:false,value:new Uint8Array([1])});
    await flush();
    assert.equal(cancels,1);assert.deepEqual(t.counts(),{adds:1,removes:1});
  });
}

test('fulfilled EOF before abort: completes and removes listener without cancelling',async()=>{
  const t=tracked(), gate=deferred();let cancels=0;
  const task=proposed(()=>({read(){return gate.promise;},cancel(){cancels++;}}),t.signal);
  await flush();gate.resolve({done:true});
  assert.equal(await task,0);
  t.controller.abort('too late');
  assert.equal(cancels,0);assert.deepEqual(t.counts(),{adds:1,removes:1});
});

test('unmodified provider: a fake JSON-only response ignoring AbortSignal stays pending after signal abort',async()=>{
  const gate=deferred();let observed;
  const provider=createOpenAICompatibleProvider({endpoint:'http://localhost:9',model:'oracle',timeoutMs:1,
    fetchImpl:async(_url,{signal})=>{observed=signal;return {ok:true,json:()=>gate.promise};}});
  const task=provider.analyze({snapshot:{},localReport:{cells:[]}});
  // The timer is real because the baseline uses setTimeout; deterministic failure
  // is established by explicitly waiting for the signal event, not polling wall time.
  await new Promise(resolve=>observed.addEventListener('abort',resolve,{once:true}));
  assert.equal(observed.aborted,true);
  const state=await Promise.race([task.then(()=> 'settled',()=> 'rejected'),Promise.resolve('pending')]);
  assert.equal(state,'pending');
  gate.reject(new DOMException('aborted','AbortError'));
  await assert.rejects(task,/timed out/);
});
