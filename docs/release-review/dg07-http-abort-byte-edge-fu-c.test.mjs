import test from 'node:test';
import assert from 'node:assert/strict';
import { createOpenAICompatibleProvider } from '../../web/analysis.mjs';

// Independent, test-only oracle: no production import or write by the bounded reader.
const LIMIT = 4096;
async function boundedDiagnostic(response, maxBytes = LIMIT) {
  let retained = 0, observed = 0, reads = 0, cancels = 0, cancellationErrors = 0;
  const parts = [];
  let reader;
  try {
    reader = response.body?.getReader();
    if (!reader) return { text: '', retained, observed, reads, cancels, cancellationErrors };
    for (;;) {
      const { done, value } = await reader.read();
      reads++;
      if (done) break;
      const chunk = value instanceof Uint8Array ? value : new Uint8Array(value);
      observed += chunk.byteLength;
      const count = Math.min(chunk.byteLength, maxBytes - retained);
      if (count) {
        // Copy: do not retain an oversized underlying ArrayBuffer or caller-owned chunk.
        parts.push(Uint8Array.from(chunk.subarray(0, count)));
        retained += count;
      }
      if (observed > maxBytes || retained === maxBytes) {
        try { cancels++; await reader.cancel('diagnostic byte limit'); }
        catch { cancellationErrors++; }
        break;
      }
    }
  } catch {
    // Error diagnostics must remain secondary to the HTTP status.
  } finally {
    try { reader?.releaseLock?.(); } catch {}
  }
  const bytes = new Uint8Array(retained);
  let offset = 0;
  for (const part of parts) { bytes.set(part, offset); offset += part.length; }
  return { text: new TextDecoder('utf-8', { fatal: false }).decode(bytes),
    bytes, retained, observed, reads, cancels, cancellationErrors };
}
function responseOf(chunks, { cancelError = false, getterError = false, mutate } = {}) {
  const metrics = { cancels: 0 };
  let index = 0;
  const reader = {
    async read() {
      if (index === chunks.length) return { done: true };
      const value = chunks[index++];
      if (mutate) mutate(index, value);
      return { done: false, value };
    },
    async cancel() { metrics.cancels++; if (cancelError) throw new Error('cancel failed'); },
    releaseLock() {},
  };
  return { response: getterError
    ? { get body() { throw new Error('body getter failed'); } }
    : { body: { getReader() { return reader; } } }, metrics };
}
function bytes(n, fill = 0x61) { return new Uint8Array(n).fill(fill); }
async function run(chunks, opts) {
  const { response, metrics } = responseOf(chunks, opts);
  return { result: await boundedDiagnostic(response), metrics };
}

test('4095 raw bytes: below threshold, read EOF, no cancellation', async () => {
  const { result, metrics } = await run([bytes(4095)]);
  assert.equal(result.retained, 4095); assert.equal(result.observed, 4095);
  assert.equal(result.cancels, 0); assert.equal(metrics.cancels, 0);
});
test('4096 raw bytes: inclusive cap, one cancellation', async () => {
  const { result, metrics } = await run([bytes(4096)]);
  assert.equal(result.retained, 4096); assert.equal(result.observed, 4096);
  assert.equal(result.cancels, 1); assert.equal(metrics.cancels, 1);
});
test('4097 raw bytes: copies exactly cap, cancels once', async () => {
  const { result, metrics } = await run([bytes(4097)]);
  assert.equal(result.retained, 4096); assert.equal(result.observed, 4097);
  assert.equal(metrics.cancels, 1); assert.equal(result.bytes.byteLength, LIMIT);
});
test('astral UTF-8 across chunks decodes when complete', async () => {
  const prefix = bytes(4092), astral = Uint8Array.from([0xf0, 0x9f, 0x92, 0xa9]);
  const { result } = await run([prefix, astral]);
  assert.equal(result.retained, 4096);
  assert.ok(result.text.endsWith('💩'));
});
test('astral UTF-8 cut at 4096 replacement-decodes, never overruns', async () => {
  const { result } = await run([bytes(4094), Uint8Array.from([0xf0, 0x9f, 0x92, 0xa9])]);
  assert.equal(result.retained, 4096);
  assert.ok(result.text.endsWith('�')); assert.ok(!result.text.includes('💩'));
});
test('malformed UTF-8 at cap replacement-decodes deterministically', async () => {
  const { result } = await run([bytes(4094), Uint8Array.from([0xc3, 0x28])]);
  assert.equal(result.retained, 4096); assert.ok(result.text.endsWith('�('));
});
test('zero-byte chunks do not consume budget or cause cancellation', async () => {
  const { result, metrics } = await run([bytes(0), bytes(0), bytes(31), bytes(0)]);
  assert.equal(result.retained, 31); assert.equal(metrics.cancels, 0);
  assert.equal(result.reads, 5);
});
test('huge initial chunk never retains backing allocation', async () => {
  const { result, metrics } = await run([bytes(8 * 1024 * 1024)]);
  assert.equal(result.retained, 4096); assert.equal(result.bytes.buffer.byteLength, 4096);
  assert.equal(result.observed, 8 * 1024 * 1024); assert.equal(metrics.cancels, 1);
});
test('misleading Content-Length is irrelevant to counted bytes', async () => {
  const { response, metrics } = responseOf([bytes(4097)]);
  response.headers = { get: () => '0' };
  const result = await boundedDiagnostic(response);
  assert.equal(result.retained, 4096); assert.equal(metrics.cancels, 1);
});
test('mutation after enqueue cannot modify retained diagnostic', async () => {
  const chunk = bytes(4097);
  const { result } = await run([chunk]);
  chunk.fill(0x62);
  assert.equal(result.text[0], 'a'); assert.equal(result.text.at(-1), 'a');
});
test('body getter exception gives empty secondary diagnostic', async () => {
  const { result } = await run([], { getterError: true });
  assert.equal(result.retained, 0); assert.equal(result.text, '');
});
test('reader.cancel rejection is counted and suppressed', async () => {
  const { result, metrics } = await run([bytes(4097)], { cancelError: true });
  assert.equal(metrics.cancels, 1); assert.equal(result.cancellationErrors, 1);
  assert.equal(result.retained, 4096);
});
test('production HEAD still invokes unbounded response.text and truncates only afterward', async () => {
  let textCalls = 0, delivered = 0;
  const body = 'x'.repeat(2 * 1024 * 1024);
  const provider = createOpenAICompatibleProvider({
    endpoint: 'https://example.invalid/v1/chat/completions',
    model: 'model', apiKey: 'test',
    fetchImpl: async () => ({ ok: false, status: 503,
      async text() { textCalls++; delivered = Buffer.byteLength(body); return body; } }),
  });
  await assert.rejects(provider.analyze({ snapshot: {}, localReport: { cells: [] } }), /HTTP 503/);
  assert.equal(textCalls, 1); assert.equal(delivered, 2 * 1024 * 1024);
});

