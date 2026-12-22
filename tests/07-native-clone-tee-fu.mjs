import assert from 'node:assert/strict';
import { createOpenAICompatibleProvider } from '../web/analysis.mjs';

const MiB = 1024 * 1024;
const sizes = [MiB, 16 * MiB];
const valid = JSON.stringify({ choices: [{ message: { content: '{"ok":true}' } }] });
const snapshot = { title: 'clone tee oracle', rows: 1, columns: 1, revision: 0, cells: [{ thesis: '', antithesis: '', synthesis: '' }] };
const localReport = { cells: [], summary: '', totals: {} };
const memory = () => {
  const { rss, heapUsed, external, arrayBuffers } = process.memoryUsage();
  return { rss, heapUsed, external, arrayBuffers };
};
const gc = () => global.gc?.();
const timeout = (promise, ms, label) => Promise.race([
  promise, new Promise((_, reject) => setTimeout(() => reject(new Error(label + ' exceeded ' + ms + 'ms')), ms).unref()),
]);
async function scenario(status, bytes, cloned) {
  const prefix = new TextEncoder().encode(status === 200 ? valid : 'unavailable');
  const chunkSize = 65536;
  let produced = 0, pulls = 0, cancels = 0, cancelReason = null;
  const source = new ReadableStream({
    pull(controller) {
      pulls++;
      if (produced === bytes) { controller.close(); return; }
      const n = Math.min(chunkSize, bytes - produced);
      const chunk = new Uint8Array(n);
      chunk.fill(32);
      if (produced === 0) chunk.set(prefix);
      produced += n;
      controller.enqueue(chunk);
    },
    cancel(reason) { cancels++; cancelReason = String(reason); },
  }, { highWaterMark: 1 });
  gc();
  const before = memory();
  const response = new Response(source, { status, headers: { 'content-type': 'application/json' } });
  // Holding this clone unread deliberately exercises the WHATWG tee's slow branch.
  const unread = cloned ? response.clone() : null;
  const afterClone = memory();
  const provider = createOpenAICompatibleProvider({
    endpoint: 'https://offline.invalid', model: 'fixture', timeoutMs: 10000,
    fetchImpl: async () => response,
  });
  let result, error;
  try { result = await timeout(provider.analyze({ snapshot, localReport }), 15000, 'provider'); }
  catch (e) { error = String(e.message); }
  const afterProvider = memory();
  assert.equal(produced, bytes, 'source fully produced');
  assert.equal(pulls, Math.ceil(bytes / chunkSize) + 1, 'source pull count');
  assert.equal(cancels, 0, 'source cancellation before clone cleanup');
  if (status === 200) { assert.deepEqual(result, { ok: true }); assert.equal(error, undefined); }
  else { assert.match(error, /HTTP 503: unavailable/); assert.equal(result, undefined); }
  // Never read the slow branch. Cancel is not awaited as tee cancellation can
  // require both branches' completion and is implementation-dependent.
  let cancellation = 'not-applicable';
  if (unread) {
    const reader = unread.body.getReader();
    const cancelPromise = reader.cancel('oracle cleanup');
    cancellation = await Promise.race([
      cancelPromise.then(() => 'resolved', e => 'rejected: ' + e.message),
      new Promise(resolve => setTimeout(() => resolve('pending after 100ms'), 100)),
    ]);
    reader.releaseLock();
  }
  gc();
  const afterGC = memory();
  return { status, sizeMiB: bytes / MiB, cloned, produced, pulls, cancels,
    cancelReason, cancellation, error: error ?? null,
    memory: { before, afterClone, afterProvider, afterGC },
    deltaAfterProvider: Object.fromEntries(Object.keys(before).map(k => [k, afterProvider[k] - before[k]])),
  };
}
const cases = [];
for (const size of sizes) {
  for (const status of [200, 503]) {
    cases.push(await scenario(status, size, false));
    cases.push(await scenario(status, size, true));
  }
}
console.log(JSON.stringify({ node: process.version, gcExposed: !!global.gc,
  note: 'JS stream source bytes, not HTTP wire or browser fetch; memoryUsage is not retained heap attribution',
  cases }, null, 2));
