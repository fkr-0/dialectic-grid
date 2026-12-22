import test from 'node:test';
import assert from 'node:assert/strict';
import { performance } from 'node:perf_hooks';
import { createOpenAICompatibleProvider } from '../web/analysis.mjs';

const never = () => new Promise(() => {});
const snapshot = { title: 'Race fixture', rows: 1, columns: 1, revision: 0,
  cells: [{ thesis: 'A', antithesis: 'B', synthesis: 'C' }] };
const args = { snapshot, localReport: { summary: '', totals: {}, cells: [] } };
const limitMs = 80;

async function observed(promise, waitMs = limitMs) {
  const started = performance.now();
  let timer;
  const result = await Promise.race([
    promise.then(() => 'resolved', () => 'rejected'),
    new Promise(resolve => { timer = setTimeout(() => resolve('pending'), waitMs); }),
  ]);
  clearTimeout(timer);
  return { result, elapsedMs: Math.round(performance.now() - started) };
}

function provider(fetchImpl, timeoutMs = 10) {
  return createOpenAICompatibleProvider({ endpoint: 'https://invalid.example/v1', model: 'fixture',
    fetchImpl, timeoutMs });
}

test('abort-ignoring fetch remains pending past timeout (known prototype leak)', async () => {
  let aborted = false;
  const p = provider((_url, { signal }) => {
    signal.addEventListener('abort', () => { aborted = true; }, { once: true });
    return never();
  }).analyze(args);
  const outcome = await observed(p);
  assert.equal(aborted, true);
  assert.equal(outcome.result, 'pending');
});

test('never-settling body read remains pending after abort', async () => {
  let aborted = false;
  const p = provider((_url, { signal }) => {
    signal.addEventListener('abort', () => { aborted = true; }, { once: true });
    return Promise.resolve({ ok: true, text: never });
  }).analyze(args);
  const outcome = await observed(p);
  assert.equal(aborted, true);
  assert.equal(outcome.result, 'pending');
});

test('late fetch rejection is handled without unhandledRejection', async () => {
  const unhandled = [];
  const listener = error => unhandled.push(error);
  process.on('unhandledRejection', listener);
  try {
    const p = provider(() => new Promise((_, reject) => setTimeout(() => reject(Error('late')), 25))).analyze(args);
    assert.equal((await observed(p)).result, 'rejected');
    await new Promise(resolve => setTimeout(resolve, 20));
    assert.equal(unhandled.length, 0);
  } finally { process.off('unhandledRejection', listener); }
});

test('no read-lock release or caller cancellation contract exists in pinned provider', () => {
  const p = provider(() => never());
  assert.equal(p.analyze.length, 1);
  assert.equal(Object.hasOwn(p, 'cancel'), false);
  // Pinned code invokes response.text(), never body.getReader(); cancel() and
  // releaseLock() are not exercised. The future streaming implementation needs
  // a separately injected reader/cancel oracle and caller AbortSignal.
});
