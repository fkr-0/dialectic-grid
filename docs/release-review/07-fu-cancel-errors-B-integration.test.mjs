import assert from 'node:assert/strict';
import { test } from 'node:test';
import { createOpenAICompatibleProvider } from '../../web/analysis.mjs';

const input = { snapshot: {}, localReport: { cells: [] } };
const pending = () => new Promise(() => {});
const body = (content) => ({ choices: [{ message: { content: JSON.stringify(content) } }] });
const good = { summary: 'ok', unsupportedClaims: [], fallacies: [], counterarguments: [], evidenceAssessment: [], strengtheningSuggestions: [] };
const provider = (fetchImpl, timeoutMs = 15) => createOpenAICompatibleProvider({ endpoint: 'http://localhost:9', model: 'fixture', fetchImpl, timeoutMs });

// Independent contract model only. The pinned production provider still uses
// response.text()/json() directly; do not mistake this model for a source fix.
async function boundedBody(response, signal, limit = 240) {
  if (signal.aborted) throw signal.reason ?? new DOMException('Aborted', 'AbortError');
  if (!response.body?.getReader) {
    const consume = response.ok ? response.json.bind(response) : response.text.bind(response);
    // JSON-only fakes require a bounded deadline too, although they lack cancel.
    let onAbort;
    const abort = new Promise((_, reject) => {
      onAbort = () => reject(signal.reason ?? new DOMException('Aborted', 'AbortError'));
      signal.addEventListener('abort', onAbort, { once: true });
    });
    try { return await Promise.race([Promise.resolve().then(consume), abort]); }
    finally { signal.removeEventListener('abort', onAbort); }
  }
  const reader = response.body.getReader();
  let cancelCalled = false;
  const cancel = () => {
    if (cancelCalled) return;
    cancelCalled = true;
    try { Promise.resolve(reader.cancel()).catch(() => {}); } catch { /* best effort */ }
  };
  let rejectAbort;
  const abort = new Promise((_, reject) => { rejectAbort = reject; });
  const onAbort = () => { cancel(); rejectAbort(signal.reason ?? new DOMException('Aborted', 'AbortError')); };
  signal.addEventListener('abort', onAbort, { once: true });
  const chunks = [];
  let size = 0;
  try {
    if (signal.aborted) { cancel(); throw signal.reason ?? new DOMException('Aborted', 'AbortError'); }
    for (;;) {
      const result = await Promise.race([Promise.resolve().then(() => reader.read()), abort]);
      if (result.done) break;
      assert.ok(result.value instanceof Uint8Array, 'byte stream only');
      size += result.value.byteLength;
      if (size > limit) { cancel(); throw Error('body byte budget exceeded'); }
      chunks.push(result.value);
    }
    const bytes = new Uint8Array(size);
    let offset = 0;
    for (const chunk of chunks) { bytes.set(chunk, offset); offset += chunk.length; }
    const value = new TextDecoder().decode(bytes);
    return response.ok ? JSON.parse(value) : value;
  } finally {
    signal.removeEventListener('abort', onAbort);
    if (signal.aborted) cancel();
  }
}

async function candidateRequest(response, { timeoutMs = 15, limit = 240 } = {}) {
  const controller = new AbortController();
  const timer = setTimeout(() => controller.abort(new DOMException('Timed out', 'AbortError')), timeoutMs);
  try {
    let parsed;
    try { parsed = await boundedBody(response, controller.signal, limit); }
    catch (error) {
      if (controller.signal.aborted) throw Error('AI endpoint timed out');
      if (!response.ok && error.message === 'body byte budget exceeded') parsed = '';
      else throw error;
    }
    if (!response.ok) throw Error(`AI endpoint failed with HTTP ${response.status}${parsed ? ': ' + parsed.slice(0, 240) : ''}`);
    return parsed;
  } finally { clearTimeout(timer); }
}

function stream(parts, { cancelBehavior = 'resolve' } = {}) {
  let index = 0, reads = 0, cancels = 0;
  return {
    body: { getReader: () => ({
      read() { reads++; return index < parts.length ? Promise.resolve({ done: false, value: parts[index++] }) : Promise.resolve({ done: true }); },
      cancel() { cancels++; if (cancelBehavior === 'reject') return Promise.reject(Error('cancel rejected')); if (cancelBehavior === 'throw') throw Error('cancel threw'); if (cancelBehavior === 'hang') return pending(); return Promise.resolve(); },
    }) },
    counts: () => ({ reads, cancels }),
  };
}

test('pinned production 400/503 diagnostics keep status and short text', async () => {
  for (const status of [400, 503]) {
    await assert.rejects(provider(async () => ({ ok: false, status, text: async () => 'bad request' })).analyze(input),
      new RegExp(`HTTP ${status}: bad request`));
  }
});

test('pinned production accepts JSON-only fake on HTTP 200', async () => {
  const result = await provider(async () => ({ ok: true, status: 200, json: async () => body(good) })).analyze(input);
  assert.deepEqual(result, good);
});

test('candidate streaming 400/503 retains HTTP status and bounded diagnostic', async () => {
  for (const status of [400, 503]) {
    const s = stream([new TextEncoder().encode('diagnostic')]);
    await assert.rejects(candidateRequest({ ok: false, status, body: s.body }), new RegExp(`HTTP ${status}: diagnostic`));
    assert.equal(s.counts().cancels, 0);
  }
});

test('candidate streaming HTTP 200 parses JSON and preserves payload structure', async () => {
  const encoded = new TextEncoder().encode(JSON.stringify(body(good)));
  const s = stream([encoded.subarray(0, 3), encoded.subarray(3)]);
  assert.deepEqual(await candidateRequest({ ok: true, status: 200, body: s.body }, { limit: encoded.length }), body(good));
  assert.equal(s.counts().cancels, 0);
});

test('candidate JSON-only fake remains compatible with no body/getReader', async () => {
  assert.deepEqual(await candidateRequest({ ok: true, status: 200, json: async () => body(good) }), body(good));
  await assert.rejects(candidateRequest({ ok: false, status: 503, text: async () => 'server busy' }), /HTTP 503: server busy/);
});

for (const behavior of ['throw', 'reject', 'hang']) {
  test(`candidate abort with cancel ${behavior} settles without losing the timeout reason`, async () => {
    let cancels = 0;
    const s = stream([]);
    s.body.getReader = () => ({ read: pending, cancel() {
      cancels++;
      if (behavior === 'throw') throw Error('cancel threw');
      if (behavior === 'reject') return Promise.reject(Error('cancel rejected'));
      return pending();
    } });
    await assert.rejects(candidateRequest({ ok: false, status: 503, body: s.body }, { timeoutMs: 8 }), /timed out/);
    assert.equal(cancels, 1);
  });
}

test('candidate over-budget diagnostic preserves HTTP status rather than surfacing byte error', async () => {
  const s = stream([new Uint8Array(241)]);
  await assert.rejects(candidateRequest({ ok: false, status: 503, body: s.body }), /HTTP 503$/);
  assert.equal(s.counts().cancels, 1);
});

test('pinned production 503 text hang ignores timeout after fetch fulfillment', async () => {
  let signal;
  const running = provider(async (_url, options) => { signal = options.signal; return { ok: false, status: 503, text: pending }; }, 5).analyze(input);
  const outcome = await Promise.race([running.then(() => 'resolved', () => 'rejected'), new Promise(resolve => setTimeout(() => resolve('pending'), 35))]);
  assert.equal(outcome, 'pending');
  assert.equal(signal.aborted, true);
});
