import assert from 'node:assert/strict';
import { test } from 'node:test';
import { createOpenAICompatibleProvider } from '../../web/analysis.mjs';

const never = () => new Promise(() => {});
const tick = () => new Promise(resolve => setTimeout(resolve, 0));
const bounded = async (promise, ms = 80) =>
  Promise.race([promise.then(() => 'settled', () => 'rejected'), new Promise(resolve => setTimeout(() => resolve('pending'), ms))]);

function trackedSignal() {
  const controller = new AbortController();
  const signal = controller.signal;
  let adds = 0, removes = 0;
  const add = signal.addEventListener.bind(signal);
  const remove = signal.removeEventListener.bind(signal);
  signal.addEventListener = (...args) => { adds++; return add(...args); };
  signal.removeEventListener = (...args) => { removes++; return remove(...args); };
  return { controller, signal, counts: () => ({ adds, removes }) };
}

// Model for a proposed bounded reader seam, not a representation of current source.
// No await of read() or cancel() is permitted after abort wins. A synchronous throw
// or an asynchronously rejected cancel must never create an unhandled rejection.
async function readUntilEnd(readerFactory, signal) {
  if (signal.aborted) throw signal.reason ?? new DOMException('aborted', 'AbortError');
  const reader = readerFactory();
  let cancelled = false;
  const cancelOnce = () => {
    if (cancelled) return;
    cancelled = true;
    try { Promise.resolve(reader.cancel()).catch(() => {}); } catch { /* best effort */ }
  };
  let rejectAbort;
  const aborted = new Promise((_, reject) => { rejectAbort = reject; });
  const onAbort = () => { cancelOnce(); rejectAbort(signal.reason ?? new DOMException('aborted', 'AbortError')); };
  signal.addEventListener('abort', onAbort, { once: true });
  try {
    if (signal.aborted) {
      cancelOnce();
      throw signal.reason ?? new DOMException('aborted', 'AbortError');
    }
    let chunks = 0;
    while (true) {
      const next = await Promise.race([Promise.resolve().then(() => reader.read()), aborted]);
      if (next.done) return chunks;
      chunks++;
    }
  } finally {
    signal.removeEventListener('abort', onAbort);
    if (signal.aborted) cancelOnce();
  }
}

test('pinned provider: abort-ignoring response.text remains pending beyond timeout', async () => {
  let signal;
  const provider = createOpenAICompatibleProvider({
    endpoint: 'http://localhost:9', model: 'x', timeoutMs: 5,
    fetchImpl: async (_, options) => { signal = options.signal; return { ok: false, status: 429, text: never }; },
  });
  const running = provider.analyze({ snapshot: {}, localReport: { cells: [] } });
  assert.equal(await bounded(running, 35), 'pending');
  assert.equal(signal.aborted, true);
});

for (const behavior of ['hang', 'reject', 'throw']) {
  test('model: hanging read and cancel ' + behavior + ' settle with exactly one cancel', async () => {
    const t = trackedSignal();
    let reads = 0, cancels = 0;
    const pending = readUntilEnd(() => ({
      read() { reads++; return never(); },
      cancel() {
        cancels++;
        if (behavior === 'hang') return never();
        if (behavior === 'reject') return Promise.reject(new Error('cancel rejected'));
        throw new Error('cancel threw');
      },
    }), t.signal);
    await tick();
    t.controller.abort();
    assert.equal(await bounded(pending), 'rejected');
    assert.equal(reads, 1);
    assert.equal(cancels, 1);
    assert.deepEqual(t.counts(), { adds: 1, removes: 1 });
  });
}

test('model: abort before reader creation avoids factory and listeners', async () => {
  const t = trackedSignal();
  t.controller.abort();
  let created = 0;
  await assert.rejects(readUntilEnd(() => { created++; return {}; }, t.signal));
  assert.equal(created, 0);
  assert.deepEqual(t.counts(), { adds: 0, removes: 0 });
});

test('model: abort during reader creation still settles and cancels once', async () => {
  const t = trackedSignal();
  let cancels = 0, reads = 0;
  const result = readUntilEnd(() => {
    t.controller.abort();
    return { read() { reads++; return never(); }, cancel() { cancels++; return never(); } };
  }, t.signal);
  assert.equal(await bounded(result), 'rejected');
  assert.equal(reads, 0);
  assert.equal(cancels, 1);
  assert.deepEqual(t.counts(), { adds: 1, removes: 1 });
});

test('model: late read settlement after abort cannot resurrect result or double-cancel', async () => {
  const t = trackedSignal();
  let release, cancels = 0;
  const read = new Promise(resolve => { release = resolve; });
  const result = readUntilEnd(() => ({
    read() { return read; },
    cancel() { cancels++; return Promise.resolve(); },
  }), t.signal);
  await tick();
  t.controller.abort();
  assert.equal(await bounded(result), 'rejected');
  release({ done: true });
  await tick();
  assert.equal(cancels, 1);
  assert.deepEqual(t.counts(), { adds: 1, removes: 1 });
});

test('model: normal EOF removes listener, no cancel', async () => {
  const t = trackedSignal();
  let cancels = 0;
  assert.equal(await readUntilEnd(() => ({ read: async () => ({ done: true }), cancel() { cancels++; } }), t.signal), 0);
  assert.equal(cancels, 0);
  assert.deepEqual(t.counts(), { adds: 1, removes: 1 });
});
