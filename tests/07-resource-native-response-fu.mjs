import assert from 'node:assert/strict';
import { createOpenAICompatibleProvider } from '../web/analysis.mjs';

const MiB = 1024 * 1024;
const snapshot = { title: 'native resource oracle', rows: 1, columns: 1, revision: 0, cells: [{ thesis: '', antithesis: '', synthesis: '' }] };
const localReport = { cells: [], summary: '', totals: {} };
const valid = JSON.stringify({ choices: [{ message: { content: '{"ok":true}' } }] });
const results = [];
const memory = () => {
  const { rss, heapUsed, external, arrayBuffers } = process.memoryUsage();
  return { rss, heapUsed, external, arrayBuffers };
};
function collectGC() { if (global.gc) global.gc(); }
async function analyze(fetchImpl) {
  return createOpenAICompatibleProvider({ endpoint: 'https://offline.invalid', model: 'fake',
    fetchImpl, timeoutMs: 2000 }).analyze({ snapshot, localReport });
}
async function nativeCase(name, status, size, emptyPulls) {
  let pulls = 0, cancels = 0, delivered = 0;
  const initial = status === 200 ? valid : 'unavailable';
  assert.ok(Buffer.byteLength(initial) < size);
  const body = initial + ' '.repeat(size - Buffer.byteLength(initial));
  const encoded = new TextEncoder().encode(body);
  let empties = 0, sent = false;
  collectGC();
  const baseline = memory();
  const stream = new ReadableStream({
    pull(controller) {
      pulls++;
      if (empties++ < emptyPulls) { controller.enqueue(new Uint8Array(0)); return; }
      if (!sent) { sent = true; delivered += encoded.byteLength; controller.enqueue(encoded); return; }
      controller.close();
    },
    cancel() { cancels++; },
  });
  const response = new Response(stream, { status, headers: { 'content-type': 'application/json' } });
  let error = null, result = null;
  try { result = await analyze(async () => response); } catch (e) { error = e.message; }
  const afterRead = memory();
  assert.ok(pulls >= emptyPulls + 2, name + ': stream not fully consumed');
  assert.equal(delivered, size);
  assert.equal(cancels, 0);
  if (status === 200) { assert.equal(error, null); assert.deepEqual(result, { ok: true }); }
  else { assert.match(error, /HTTP 503: unavailable/); assert.equal(result, null); }
  // Release application references only where possible; GC is nondeterministic.
  collectGC();
  const afterGC = memory();
  results.push({ name, status, bytesEnqueuedNotWireBytes: delivered, emptyPulls,
    pulls, cancels, error, memory: { baseline, afterRead, afterGC },
    deltas: Object.fromEntries(Object.keys(baseline).map(k => [k, afterRead[k] - baseline[k]])) });
}
async function fakeCase(status) {
  let jsons = 0, texts = 0;
  const response = { ok: status === 200, status,
    async json() { jsons++; return { choices: [{ message: { content: '{"ok":true}' } }] }; },
    async text() { texts++; return 'unavailable'; } };
  let error = null, result = null;
  try { result = await analyze(async () => response); } catch (e) { error = e.message; }
  assert.equal(jsons, status === 200 ? 1 : 0);
  assert.equal(texts, status === 503 ? 1 : 0);
  if (status === 200) assert.deepEqual(result, { ok: true });
  else assert.match(error, /HTTP 503: unavailable/);
  results.push({ name: 'fake ' + status, status, jsons, texts, error, memory: null });
}
await fakeCase(200);
await fakeCase(503);
for (const size of [MiB, 16 * MiB]) {
  for (const status of [200, 503]) await nativeCase('native ' + status + ' ' + (size / MiB) + 'MiB', status, size, 32);
}
console.log(JSON.stringify({ node: process.version, gcExposed: Boolean(global.gc),
  units: 'memory and deltas in bytes; allocated/queued decoded JS bytes, not network wire bytes',
  results }, null, 2));
