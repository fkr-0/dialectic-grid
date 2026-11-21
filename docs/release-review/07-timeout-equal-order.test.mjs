import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createOpenAICompatibleProvider } from '../../web/analysis.mjs';

const payload = JSON.stringify({ choices: [{ message: { content: '{}' } }] });
const args = { snapshot: { title: 'tie' }, localReport: { cells: [] } };

async function tie(stage, order) {
  const original = globalThis.setTimeout;
  const originalClear = globalThis.clearTimeout;
  let timer;
  let cancelled = false;
  let finish;
  let signal;
  const gate = new Promise((resolve, reject) => { finish = { resolve, reject }; });
  globalThis.setTimeout = (callback, delay) => {
    assert.equal(delay, 10);
    timer = callback;
    return 1;
  };
  globalThis.clearTimeout = (id) => { assert.equal(id, 1); cancelled = true; };
  try {
    const fetchImpl = (_url, init) => {
      signal = init.signal;
      signal.addEventListener('abort', () => {
        const error = new Error('aborted');
        error.name = 'AbortError';
        finish.reject(error);
      }, { once: true });
      return stage === 'fetch' ? gate : Promise.resolve({ ok: true, text: () => gate });
    };
    const provider = createOpenAICompatibleProvider({
      endpoint: 'https://example.invalid/v1', model: 'tie', timeoutMs: 10, fetchImpl,
    });
    const outcome = provider.analyze(args).then(
      value => ({ kind: 'success', value }),
      error => ({ kind: 'error', message: error.message }),
    );
    assert.equal(typeof timer, 'function');
    if (order === 'timer-first') {
      timer();
      finish.resolve(stage === 'fetch' ? { ok: true, text: async () => payload } : payload);
    } else {
      finish.resolve(stage === 'fetch' ? { ok: true, text: async () => payload } : payload);
      // Simulate transport settlement's microtask checkpoint at the same clock tick.
      await outcome;
      assert.equal(cancelled, true, 'transport microtasks must clear the timer');
      if (!cancelled) timer();
    }
    return { ...(await outcome), aborted: signal.aborted };
  } finally {
    globalThis.setTimeout = original;
    globalThis.clearTimeout = originalClear;
  }
}

for (const stage of ['fetch', 'response.text']) {
  for (const order of ['timer-first', 'transport-first']) {
    test(`${stage}: 10ms equal timestamp, ${order}`, async () => {
      const result = await tie(stage, order);
      if (order === 'timer-first') {
        assert.equal(result.kind, 'error');
        assert.equal(result.message, 'AI endpoint timed out');
      } else {
        assert.equal(result.kind, 'success');
        assert.deepEqual(result.value, {});
      }
      assert.equal(result.aborted, order === 'timer-first');
    });
  }
}
