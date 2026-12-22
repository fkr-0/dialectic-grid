import test from 'node:test';
import assert from 'node:assert/strict';
const CAP = 4096, HUGE = 8 * 1024 * 1024;
const fill = n => new Uint8Array(n).fill(97);

// Source accounting and returned diagnostic bytes are intentionally separate.
function fixture(chunks, { hold = false, keepOpen = false } = {}) {
  let index = 0;
  const metrics = { pulls: 0, cancels: 0, reasons: [], sources: hold ? chunks : null };
  const stream = new ReadableStream({
    pull(c) { metrics.pulls++; if (index < chunks.length) c.enqueue(chunks[index++]); else if (!keepOpen) c.close(); },
    cancel(reason) { metrics.cancels++; metrics.reasons.push(reason); }
  }, { highWaterMark: 0 });
  return { stream, response: new Response(stream, { status: 503 }), metrics };
}
async function readLimited(response) {
  const reader = response.body.getReader(), parts = [];
  let copied = 0, observed = 0, cancels = 0;
  try {
    while (true) {
      const { done, value } = await reader.read();
      if (done) break;
      observed += value.byteLength;
      const n = Math.min(value.byteLength, CAP - copied);
      if (n) { parts.push(Uint8Array.from(value.subarray(0, n))); copied += n; }
      if (copied === CAP) { cancels++; await reader.cancel('cap'); break; }
    }
  } finally { reader.releaseLock(); }
  const output = new Uint8Array(copied);
  let offset = 0;
  for (const part of parts) { output.set(part, offset); offset += part.length; }
  return { copied, observed, cancels, output };
}
test('native 4095 below cap reaches EOF', async () => {
  const f = fixture([fill(4095)]), r = await readLimited(f.response);
  assert.equal(r.copied, 4095); assert.equal(r.observed, 4095); assert.equal(f.metrics.cancels, 0);
});
test('native 4096 inclusive cap cancels once', async () => {
  const f = fixture([fill(CAP)]), r = await readLimited(f.response);
  assert.equal(r.copied, CAP); assert.equal(r.cancels, 1); assert.equal(f.metrics.cancels, 1);
});
test('native 4097 first chunk copies only 4096', async () => {
  const f = fixture([fill(4097)]), r = await readLimited(f.response);
  assert.equal(r.observed, 4097); assert.equal(r.output.buffer.byteLength, CAP); assert.equal(f.metrics.cancels, 1);
});
test('native 8 MiB first chunk retains exactly 4 KiB output', async () => {
  const f = fixture([fill(HUGE)], { hold: true }), r = await readLimited(f.response);
  assert.equal(r.observed, HUGE); assert.equal(r.output.byteLength, CAP);
  assert.equal(r.output.buffer.byteLength, CAP); assert.equal(f.metrics.sources[0].byteLength, HUGE);
  assert.equal(f.metrics.cancels, 1);
});
test('source allocation survives output copy and source mutation', async () => {
  const source = fill(HUGE), f = fixture([source], { hold: true }), r = await readLimited(f.response);
  source[0] = 122;
  assert.equal(r.output[0], 97); assert.equal(f.metrics.sources[0][0], 122);
  assert.equal(source.buffer.byteLength, HUGE);
});
test('second oversized native chunk counts entire delivered bytes', async () => {
  const f = fixture([fill(2048), fill(8192), fill(100)]), r = await readLimited(f.response);
  assert.equal(r.observed, 10240); assert.equal(r.copied, CAP); assert.equal(f.metrics.cancels, 1);
});
test('native byte stream BYOB fills caller 4 KiB buffer', async () => {
  let pulls = 0;
  const stream = new ReadableStream({ type: 'bytes',
    pull(c) { pulls++; const view = c.byobRequest.view; view.fill(66); c.byobRequest.respond(view.byteLength); }
  }, { highWaterMark: 0 });
  const reader = stream.getReader({ mode: 'byob' });
  const { value, done } = await reader.read(new Uint8Array(CAP));
  assert.equal(done, false); assert.equal(value.byteLength, CAP);
  assert.equal(value.buffer.byteLength, CAP); assert.equal(pulls, 1);
  await reader.cancel(); reader.releaseLock();
});
test('BYOB rejects default-type native stream', () => {
  const f = fixture([fill(1)]);
  assert.throws(() => f.stream.getReader({ mode: 'byob' }), TypeError);
});
test('native tee cancellation waits for both readers, only one source cancel', async () => {
  const f = fixture([fill(HUGE)], { keepOpen: true }), [a, b] = f.stream.tee();
  const ar = a.getReader(), br = b.getReader();
  assert.equal((await ar.read()).value.byteLength, HUGE);
  const pending = ar.cancel('left');
  await Promise.resolve(); assert.equal(f.metrics.cancels, 0);
  await br.cancel('right'); await pending;
  assert.equal(f.metrics.cancels, 1);
  assert.deepEqual(f.metrics.reasons[0], ['left', 'right']);
  ar.releaseLock(); br.releaseLock();
});
test('tee other branch retains huge chunk beyond sibling 4 KiB copy', async () => {
  const f = fixture([fill(HUGE)], { keepOpen: true }), [a, b] = f.stream.tee();
  const ar = a.getReader(), br = b.getReader();
  const first = (await ar.read()).value;
  const copy = Uint8Array.from(first.subarray(0, CAP));
  const pending = ar.cancel('limited');
  const other = (await br.read()).value;
  assert.equal(copy.buffer.byteLength, CAP); assert.equal(other.byteLength, HUGE);
  assert.equal(f.metrics.cancels, 0);
  await br.cancel('other'); await pending;
  assert.equal(f.metrics.cancels, 1);
  ar.releaseLock(); br.releaseLock();
});
test('Response.clone keeps full 8 MiB available after limited original', async () => {
  const f = fixture([fill(HUGE)]), clone = f.response.clone();
  const capped = await readLimited(f.response);
  const full = new Uint8Array(await clone.arrayBuffer());
  assert.equal(capped.output.byteLength, CAP); assert.equal(full.byteLength, HUGE);
  assert.equal(f.metrics.cancels, 0);
});
test('native cancel reason is forwarded exactly once', async () => {
  const f = fixture([fill(HUGE), fill(1)]), r = await readLimited(f.response);
  assert.equal(r.cancels, 1); assert.equal(f.metrics.cancels, 1);
  assert.deepEqual(f.metrics.reasons, ['cap']);
});
