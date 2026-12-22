import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';

const LIMIT = 262144;
const encoder = new TextEncoder();
const prefix = '{"choices":[{"message":{"content":"{\\"ok\\":true}"}}],"padding":"';
const suffix = '"}';
const base = encoder.encode(prefix + suffix).length;
const results = [];
const paused = [];

function payload(size) {
  assert(size >= base);
  const bytes = encoder.encode(prefix + 'x'.repeat(size - base) + suffix);
  assert.equal(bytes.byteLength, size);
  return bytes;
}

async function probe(size, chunkSize, highWaterMark, mode) {
  const bytes = payload(size);
  const pieces = Math.ceil(size / chunkSize);
  const stats = { pulls: 0, enqueues: 0, cancelCalls: 0, cancelReasons: [], reads: 0, observedBytes: 0, pullsAtReject: null, pullsAfterCancel: null, eof: false };
  let cursor = 0;
  const stream = new ReadableStream({
    pull(controller) {
      stats.pulls++;
      if (cursor === size) { controller.close(); return; }
      const end = Math.min(cursor + chunkSize, size);
      controller.enqueue(bytes.subarray(cursor, end));
      cursor = end;
      stats.enqueues++;
    },
    cancel(reason) { stats.cancelCalls++; stats.cancelReasons.push(String(reason)); }
  }, { highWaterMark });
  const response = new Response(stream, { headers: { 'Content-Type': 'application/json' } });
  let outcome;
  if (mode === 'native') {
    const parsed = await response.json();
    assert.equal(parsed.choices[0].message.content, '{"ok":true}');
    outcome = 'accepted';
  } else {
    const reader = response.body.getReader();
    try {
      for (;;) {
        const { value, done } = await reader.read();
        stats.reads++;
        if (done) { stats.eof = true; outcome = 'accepted'; break; }
        stats.observedBytes += value.byteLength;
        if (stats.observedBytes > LIMIT) {
          stats.pullsAtReject = stats.pulls;
          await reader.cancel('byte-budget');
          stats.pullsAfterCancel = stats.pulls;
          outcome = 'rejected';
          break;
        }
      }
    } finally { reader.releaseLock(); }
  }
  // Drain the microtask queue to expose post-settlement scheduling without timers.
  await Promise.resolve(); await Promise.resolve();
  if (mode === 'strict') {
    assert.equal(outcome, size > LIMIT ? 'rejected' : 'accepted');
    assert.equal(stats.cancelCalls, size > LIMIT ? 1 : 0);
    assert.equal(stats.eof, size <= LIMIT);
    if (size > LIMIT) assert.equal(stats.pullsAfterCancel, stats.pulls);
  } else { assert.equal(outcome, 'accepted'); assert.equal(stats.cancelCalls, 0); }
  assert(stats.enqueues <= pieces);
  assert(stats.pulls >= stats.enqueues);
  return { size, chunkSize, highWaterMark, mode, outcome, sha256: createHash('sha256').update(bytes).digest('hex'), pieces, ...stats };
}

for (const size of [LIMIT, LIMIT + 1]) {
  for (const chunkSize of [1, 8192, LIMIT, LIMIT + 1]) {
    for (const highWaterMark of [0, 1]) {
      for (const mode of ['strict', 'native']) results.push(await probe(size, chunkSize, highWaterMark, mode));
    }
  }
}
// A held consumer exposes producer scheduling hidden by the tight read loop above.
for (const highWaterMark of [0, 1]) {
  const events = { pulls: 0, cancels: 0 };
  const response = new Response(new ReadableStream({
    pull(controller) { events.pulls++; controller.enqueue(new Uint8Array([events.pulls])); },
    cancel() { events.cancels++; }
  }, { highWaterMark }));
  const reader = response.body.getReader();
  await reader.read();
  const afterFirstRead = events.pulls;
  await new Promise(resolve => setImmediate(resolve));
  const afterTurn = events.pulls;
  await reader.cancel('pause-probe');
  const afterCancel = events.pulls;
  assert.equal(events.cancels, 1);
  assert.equal(afterCancel, afterTurn);
  paused.push({highWaterMark, afterFirstRead, afterTurn, afterCancel, cancels:events.cancels});
}
console.log(JSON.stringify({ node: process.version, limit: LIMIT, cases: results, paused }, null, 2));
