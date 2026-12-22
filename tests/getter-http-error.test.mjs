import test from 'node:test';
import assert from 'node:assert/strict';
import { createOpenAICompatibleProvider } from '../web/analysis.mjs';

const CASES = [
  ['ordinary', () => ({ text: () => 'temporary down' }), 'HTTP 503: temporary down', 0, 1],
  ['throwing-getter', () => Object.defineProperty({}, 'text', { get() { throw Error('access fault'); } }), 'HTTP 503', 1, 0],
  ['noncallable', () => ({ text: 17 }), 'HTTP 503', 0, 0],
  ['getter-function-then-undefined', () => { let n=0; return Object.defineProperty({}, 'text', {get() { n++; return n===1 ? () => 'first' : undefined; }}); }, 'HTTP 503: first', 1, 1],
  ['rejecting-method', () => ({ text: async () => { throw Error('read rejected'); } }), 'HTTP 503', 0, 1],
  ['absent-status', () => ({ text: () => 'gone', status: undefined }), 'HTTP undefined: gone', 0, 1],
  ['receiver-sensitive', () => ({ text() { assert.equal(this, responseRef); return 'bound'; } }), 'HTTP 503: bound', 0, 1],
  ['second-read-sentinel', () => { let n=0; return Object.defineProperty({}, 'text', { get() { if (++n > 1) throw Error('SECOND_READ'); return () => 'first only'; } }); }, 'HTTP 503: first only', 1, 1],
  ['null-response', () => null, 'HTTP undefined', 0, 0],
];
let responseRef;
for (const [name, factory, expected, getterExpected, methodExpected] of CASES) {
  test(name, async () => {
    let getters=0, calls=0;
    const underlying=factory();
    const response=underlying && new Proxy(underlying, {
      get(target, key, receiver) {
        if (key==='text') getters++;
        const value=Reflect.get(target,key,receiver);
        if (key==='text' && typeof value==='function') return function(...args) { calls++; return Reflect.apply(value,this,args); };
        return value;
      }
    });
    responseRef=response;
    if (response) { response.ok=false; if (!('status' in response)) response.status=name==='absent-status' ? undefined : 503; }
    const provider=createOpenAICompatibleProvider({endpoint:'https://fake.invalid',model:'stub',fetchImpl:async()=>response});
    await assert.rejects(provider.analyze({snapshot:{},localReport:{cells:[],summary:'',totals:{}}}), e=> {
      assert.equal(e.message, 'AI endpoint failed with '+expected);
      return true;
    });
    assert.equal(getters,getterExpected || (name==='throwing-getter'||name==='getter-function-then-undefined'||name==='second-read-sentinel' ? 1: (name==='null-response'?0:1)));
    assert.equal(calls,methodExpected);
    console.log(JSON.stringify({case:name,getters,calls,error:'AI endpoint failed with '+expected}));
  });
}
