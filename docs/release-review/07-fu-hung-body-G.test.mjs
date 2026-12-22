import assert from 'node:assert/strict';
import { test } from 'node:test';
import { createOpenAICompatibleProvider } from '../../web/analysis.mjs';

// Pinned HEAD 25b4265de3afcd0847f22a4fe389b73e6662857a; offline fetch only.
const input = { snapshot: {}, localReport: { cells: [] } };
const deferred = () => { let resolve, reject; const promise = new Promise((a, b) => { resolve = a; reject = b; }); return { promise, resolve, reject }; };
const watch = (p, ms = 65) => Promise.race([
  p.then(value => ({ kind: 'fulfilled', value }), error => ({ kind: 'rejected', error })),
  new Promise(resolve => setTimeout(() => resolve({ kind: 'pending' }), ms)),
]);
const make = (fetchImpl) => createOpenAICompatibleProvider({ endpoint: 'http://localhost:9', model: 'offline', timeoutMs: 12, fetchImpl });
const payload = { choices: [{ message: { content: '{}' } }] };

for (const branch of ['json', 'text']) {
  test(`pinned ${branch}: abort does not settle non-cooperative body; late fulfillment still wins`, async () => {
    const d = deferred(); let signal, calls = 0;
    const response = branch === 'json'
      ? { ok: true, status: 200, json() { calls++; return d.promise; } }
      : { ok: false, status: 503, text() { calls++; return d.promise; } };
    const task = make(async (_url, init) => { signal = init.signal; return response; }).analyze(input);
    assert.equal((await watch(task)).kind, 'pending');
    assert.equal(signal.aborted, true);
    assert.equal(calls, 1);
    d.resolve(branch === 'json' ? payload : 'late diagnostic');
    const late = await watch(task);
    assert.equal(late.kind, branch === 'json' ? 'fulfilled' : 'rejected');
    if (branch === 'text') assert.match(late.error.message, /HTTP 503: late diagnostic/);
  });
  test(`pinned ${branch}: late body rejection after abort is not a timeout`, async () => {
    const d = deferred(); let signal;
    const response = branch === 'json'
      ? { ok: true, status: 200, json: () => d.promise }
      : { ok: false, status: 429, text: () => d.promise };
    const task = make(async (_url, init) => { signal = init.signal; return response; }).analyze(input);
    assert.equal((await watch(task)).kind, 'pending');
    assert.equal(signal.aborted, true);
    d.reject(Error('late body failure'));
    const result = await watch(task);
    assert.equal(result.kind, 'rejected');
    assert.equal(result.error.message, branch === 'json' ? 'late body failure' : 'AI endpoint failed with HTTP 429');
  });
}
test('cooperative AbortError is mapped to timeout (positive control)', async () => {
  const task = make(async (_url, { signal }) => ({
    ok: true, status: 200, json: () => new Promise((_r, reject) => {
      signal.addEventListener('abort', () => reject(new DOMException('cancelled', 'AbortError')), { once: true });
    }),
  })).analyze(input);
  const result = await watch(task);
  assert.equal(result.kind, 'rejected');
  assert.equal(result.error.message, 'AI endpoint timed out');
});
