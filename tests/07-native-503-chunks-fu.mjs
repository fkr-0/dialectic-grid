import assert from 'node:assert/strict';
import { createOpenAICompatibleProvider } from '../web/analysis.mjs';

const MiB = 1024 * 1024;
const snapshot = { title: 'native 503 chunks', rows: 1, columns: 1, revision: 0,
  cells: [{ thesis: '', antithesis: '', synthesis: '' }] };
const localReport = { cells: [], summary: '', totals: {} };
const prefix = 'SERVICE_UNAVAILABLE ' + 'X'.repeat(300);
const expectedExcerpt = prefix.slice(0, 239) + '…';
const results = [];
const memory = () => {
  const { rss, heapUsed, external, arrayBuffers } = process.memoryUsage();
  return { rss, heapUsed, external, arrayBuffers };
};
const gc = () => { if (global.gc) global.gc(); };

function fixture(totalBytes, chunkSize, emptyCount) {
  assert.ok(totalBytes > prefix.length && totalBytes % chunkSize === 0);
  const data = new Uint8Array(totalBytes);
  data.fill(32); // finite adversarial whitespace tail, no unbounded generator
  data.set(new TextEncoder().encode(prefix));
  let pulls = 0, cancels = 0, emptyPulls = 0, dataPulls = 0, offset = 0;
  const stream = new ReadableStream({
    pull(controller) {
      pulls++;
      if (emptyPulls < emptyCount) {
        emptyPulls++;
        controller.enqueue(new Uint8Array(0));
      } else if (offset < data.length) {
        const end = Math.min(offset + chunkSize, data.length);
        controller.enqueue(data.subarray(offset, end));
        offset = end;
        dataPulls++;
      } else controller.close();
    },
    cancel() { cancels++; },
  }, { highWaterMark: 0 });
  return { stream, counters: () => ({ pulls, cancels, emptyPulls, dataPulls, bytesEnqueued: offset }) };
}

async function providerCase(totalBytes, chunkSize, emptyCount) {
  const name = `${totalBytes / MiB}MiB/${chunkSize}B/empty${emptyCount}`;
  gc();
  const baseline = memory();
  const { stream, counters } = fixture(totalBytes, chunkSize, emptyCount);
  const response = new Response(stream, { status: 503, headers: { 'content-type': 'text/plain' } });
  const provider = createOpenAICompatibleProvider({ endpoint: 'https://offline.invalid', model: 'fake',
    timeoutMs: 10000, fetchImpl: async () => response });
  let message = null;
  try { await provider.analyze({ snapshot, localReport }); }
  catch (error) { message = error.message; }
  const afterRead = memory();
  const count = counters();
  assert.equal(message, `AI endpoint failed with HTTP 503: ${expectedExcerpt}`, name);
  assert.equal(message.split('HTTP 503: ')[1].length, 240, name);
  assert.deepEqual(count, { pulls: emptyCount + totalBytes / chunkSize + 1, cancels: 0,
    emptyPulls: emptyCount, dataPulls: totalBytes / chunkSize, bytesEnqueued: totalBytes }, name);
  gc();
  const afterGC = memory();
  results.push({ name, chunkSize, emptyChunks: emptyCount, totalBytes, ...count,
    excerptLength: 240, excerptMatches: true, memory: { baseline, afterRead, afterGC },
    deltaAfterRead: Object.fromEntries(Object.keys(baseline).map(k => [k, afterRead[k] - baseline[k]])) });
}

async function cancellationCase() {
  // Reader cancellation semantics only; the pinned provider never calls cancel() on its 503 path.
  const { stream, counters } = fixture(MiB, 4096, 0);
  const reader = stream.getReader();
  const first = await reader.read();
  assert.equal(first.value.byteLength, 4096);
  await reader.cancel('bounded-reader-stop');
  const end = await reader.read();
  assert.equal(end.done, true);
  const count = counters();
  assert.equal(count.cancels, 1);
  assert.ok(count.dataPulls <= 2, 'no unbounded pull after cancel');
  results.push({ name: 'explicit-reader-cancel-control', ...count, readerDone: end.done });
}

for (const chunkSize of [1, 4096, 65536]) {
  for (const empties of [0, 32, 128]) await providerCase(MiB, chunkSize, empties);
}
await providerCase(4 * MiB, 65536, 128);
await cancellationCase();
console.log(JSON.stringify({ node: process.version, gcExposed: Boolean(global.gc),
  units: 'bytes in memory snapshots and decoded JS chunks, not wire traffic or heap peaks',
  results }, null, 2));
