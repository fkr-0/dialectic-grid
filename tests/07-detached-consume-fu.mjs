import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import vm from 'node:vm';

const sha = b => createHash('sha256').update(b).digest('hex');
const observations = [];
const timeoutMs = 800;

async function bounded(promise) {
  let timer;
  try {
    return await Promise.race([
      promise.then(value => ({ state: 'fulfilled', value }), error => ({ state: 'rejected', error: { name: error?.name, message: error?.message } })),
      new Promise(resolve => { timer = setTimeout(() => resolve({ state: 'timeout' }), timeoutMs); })
    ]);
  } finally { clearTimeout(timer); }
}

async function probe(name, factory, mode) {
  const counters = { pulls: 0, reads: 0, cancels: 0 };
  let enqueueError = null;
  let source;
  try {
    source = new ReadableStream({
      start(controller) {
        try { controller.enqueue(factory()); } catch (error) {
          enqueueError = { name: error.name, message: error.message };
          controller.error(error);
        }
      },
      pull(controller) { counters.pulls++; controller.close(); },
      cancel() { counters.cancels++; }
    }, { highWaterMark: 0 });
  } catch (error) {
    observations.push({ name, mode, constructorError: { name: error.name, message: error.message }, counters });
    return;
  }
  const readerStream = source.pipeThrough(new TransformStream({
    transform(chunk, controller) { counters.reads++; controller.enqueue(chunk); }
  }));
  const response = new Response(readerStream, { headers: { 'Content-Type': 'application/json' } });
  const result = await bounded(mode === 'json' ? response.json() : response.text());
  const value = result.state === 'fulfilled' ? (typeof result.value === 'string' ? result.value : JSON.stringify(result.value)) : null;
  observations.push({ name, mode, enqueueError, result: { state: result.state, error: result.error ?? null, valueSha256: value === null ? null : sha(Buffer.from(value)), valueLength: value?.length ?? null }, counters });
  assert.notEqual(result.state, 'timeout', `${name}/${mode} hung`);
}

const payload = new TextEncoder().encode('{"ok":true}');
const cases = [
  ['native', () => Uint8Array.from(payload)],
  ['cross-realm', () => vm.runInNewContext('new Uint8Array('+JSON.stringify([...payload])+')')],
  ['detached-before-enqueue', () => {
    const view = Uint8Array.from(payload);
    structuredClone(view.buffer, { transfer: [view.buffer] });
    assert.equal(view.byteLength, 0);
    return view;
  }],
  ['detached-after-enqueue', () => {
    const view = Uint8Array.from(payload);
    queueMicrotask(() => structuredClone(view.buffer, { transfer: [view.buffer] }));
    return view;
  }],
  ['foreign-buffer-source', () => vm.runInNewContext('new DataView(new Uint8Array('+JSON.stringify([...payload])+').buffer)')],
  ['spoofed-byteLength', () => new Proxy(Uint8Array.from(payload), { get(target, key) {
    if (key === 'byteLength') return 999999;
    return Reflect.get(target, key, target);
  } })]
];
for (const [name, factory] of cases) for (const mode of ['text', 'json']) await probe(name, factory, mode);
const report = { node: process.version, timeoutMs, payloadSha256: sha(payload), observations };
console.log(JSON.stringify(report, null, 2));
