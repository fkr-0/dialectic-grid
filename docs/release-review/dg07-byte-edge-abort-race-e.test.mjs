import test from 'node:test';
import assert from 'node:assert/strict';
import { createOpenAICompatibleProvider } from '../../web/analysis.mjs';

// Test-only proposed byte-bounded diagnostic. Production HEAD uses response.text().
const CAP = 4096;
const deferred = () => {
  let resolve, reject;
  const promise = new Promise((yes, no) => { resolve = yes; reject = no; });
  return { promise, resolve, reject };
};
const tick = () => new Promise((resolve) => setImmediate(resolve));
async function within(promise, ms = 150) {
  let timer;
  try {
    return await Promise.race([
      promise,
      new Promise((_, reject) => { timer = setTimeout(() => reject(new Error('test deadline exceeded')), ms); }),
    ]);
  } finally { clearTimeout(timer); }
}
function harness(chunks, options = {}) {
  const stats = { reads: 0, cancels: 0, releases: 0, cancelReasons: [], unhandled: [] };
  let index = 0;
  const reader = {
    read() {
      stats.reads++;
      return options.read?.(stats.reads) ?? Promise.resolve(
        index < chunks.length ? { done: false, value: chunks[index++] } : { done: true });
    },
    cancel(reason) {
      stats.cancels++; stats.cancelReasons.push(reason);
      return options.cancel?.() ?? Promise.resolve();
    },
    releaseLock() { stats.releases++; if (options.releaseError) throw Error('release failed'); },
  };
  return { response: { body: { getReader() { return reader; } } }, stats };
}
async function bounded(response, { signal, maxBytes = CAP } = {}) {
  const stats = { retained: 0, observed: 0, reads: 0, cancels: 0, cancelErrors: 0, aborted: false };
  const parts = [];
  let reader, abortListener;
  const abort = deferred();
  try {
    if (signal?.aborted) { stats.aborted = true; return stats; }
    reader = response.body?.getReader();
    if (!reader) return stats;
    if (signal) {
      abortListener = () => { stats.aborted = true; abort.resolve({ aborted: true }); };
      signal.addEventListener('abort', abortListener, { once: true });
      if (signal.aborted) abortListener();
    }
    for (;;) {
      // Race a possibly hung read; always attach a rejection handler via Promise.race.
      const next = await (signal ? Promise.race([reader.read(), abort.promise]) : reader.read());
      if (next.aborted) break;
      stats.reads++;
      if (next.done) break;
      const chunk = next.value instanceof Uint8Array ? next.value : new Uint8Array(next.value);
      stats.observed += chunk.byteLength;
      const n = Math.min(chunk.byteLength, maxBytes - stats.retained);
      if (n) { parts.push(Uint8Array.from(chunk.subarray(0, n))); stats.retained += n; }
      if (stats.retained === maxBytes || stats.observed > maxBytes) break;
    }
  } catch (error) {
    stats.readError = error.message;
  } finally {
    // Cancellation must never indefinitely delay the HTTP status diagnostic.
    if (reader && (stats.aborted || stats.retained === maxBytes || stats.readError)) {
      stats.cancels++;
      try {
        // Observes eventual rejections but does not await a hostile cancel.
        Promise.resolve(reader.cancel('diagnostic complete')).catch(() => { stats.cancelErrors++; });
      } catch { stats.cancelErrors++; }
    }
    try { reader?.releaseLock(); } catch { stats.releaseErrors = 1; }
    if (signal && abortListener) signal.removeEventListener('abort', abortListener);
  }
  const bytes = new Uint8Array(stats.retained);
  let at = 0;
  for (const part of parts) { bytes.set(part, at); at += part.length; }
  stats.bytes = bytes;
  stats.text = new TextDecoder().decode(bytes);
  return stats;
}
const payload = (n) => new Uint8Array(n).fill(0x61);
function provider(fetchImpl, timeoutMs = 15) {
  return createOpenAICompatibleProvider({
    endpoint: 'https://example.invalid/v1/chat/completions', model: 'm',
    fetchImpl, timeoutMs,
  });
}
const input = { snapshot: {}, localReport: { cells: [] } };

test('abort before first read skips reader acquisition and cancellation', { timeout: 1000 }, async () => {
  const ac = new AbortController(); ac.abort();
  const { response, stats } = harness([payload(CAP)]);
  const result = await within(bounded(response, { signal: ac.signal }));
  assert.equal(result.aborted, true);
  assert.deepEqual([stats.reads, stats.cancels, stats.releases], [0, 0, 0]);
});
test('abort during hung first read settles and cancels once', { timeout: 1000 }, async () => {
  const gate = deferred(), ac = new AbortController();
  const { response, stats } = harness([], { read: () => gate.promise });
  const task = bounded(response, { signal: ac.signal });
  await tick(); ac.abort();
  const result = await within(task);
  assert.equal(result.aborted, true);
  assert.deepEqual([stats.reads, stats.cancels, stats.releases], [1, 1, 1]);
  gate.reject(Error('late read rejection')); await tick();
});
test('abort during hung second read preserves first chunk and releases', { timeout: 1000 }, async () => {
  const gate = deferred(), ac = new AbortController();
  const { response, stats } = harness([], { read: (n) => n === 1
    ? Promise.resolve({ done: false, value: payload(7) }) : gate.promise });
  const task = bounded(response, { signal: ac.signal });
  await tick(); ac.abort();
  const result = await within(task);
  assert.equal(result.retained, 7);
  assert.deepEqual([stats.reads, stats.cancels, stats.releases], [2, 1, 1]);
  gate.resolve({ done: true });
});
test('rejected cancel is observed without rejecting diagnostic', { timeout: 1000 }, async () => {
  const { response, stats } = harness([payload(CAP + 1)], { cancel: () => Promise.reject(Error('cancel rejected')) });
  const result = await within(bounded(response)); await tick();
  assert.equal(result.retained, CAP);
  assert.equal(result.cancelErrors, 1);
  assert.deepEqual([stats.cancels, stats.releases], [1, 1]);
});
test('hung cancel cannot prevent status settlement', { timeout: 1000 }, async () => {
  const never = deferred();
  const { response, stats } = harness([payload(CAP + 1)], { cancel: () => never.promise });
  const result = await within(bounded(response), 100);
  assert.equal(result.retained, CAP);
  assert.deepEqual([stats.cancels, stats.releases], [1, 1]);
  never.resolve(); await tick();
});
test('exactly-cap chunk cancels once, not an extra read', { timeout: 1000 }, async () => {
  const { response, stats } = harness([payload(CAP)]);
  const result = await within(bounded(response));
  assert.equal(result.observed, CAP);
  assert.deepEqual([stats.reads, stats.cancels, stats.releases], [1, 1, 1]);
});
test('one byte below cap reaches EOF and never cancels', { timeout: 1000 }, async () => {
  const { response, stats } = harness([payload(CAP - 1)]);
  const result = await within(bounded(response));
  assert.equal(result.retained, CAP - 1);
  assert.deepEqual([stats.reads, stats.cancels, stats.releases], [2, 0, 1]);
});
test('releaseLock failure is secondary and does not retry cancel', { timeout: 1000 }, async () => {
  const { response, stats } = harness([payload(CAP)], { releaseError: true });
  const result = await within(bounded(response));
  assert.equal(result.releaseErrors, 1);
  assert.deepEqual([stats.cancels, stats.releases], [1, 1]);
});
test('late read rejection after abort does not escape as unhandledRejection', { timeout: 1000 }, async () => {
  const gate = deferred(), ac = new AbortController(), observed = [];
  const listener = (error) => observed.push(error);
  process.on('unhandledRejection', listener);
  try {
    const { response, stats } = harness([], { read: () => gate.promise });
    const task = bounded(response, { signal: ac.signal });
    await tick(); ac.abort(); await within(task);
    gate.reject(Error('late rejection')); await tick(); await tick();
    assert.equal(observed.length, 0);
    assert.equal(stats.cancels, 1);
  } finally { process.removeListener('unhandledRejection', listener); }
});
test('production HTTP 503 reads text after abort deadline and only settles when text resolves', { timeout: 1000 }, async () => {
  const gate = deferred();
  let signal, textCalls = 0, aborted = 0;
  const p = provider(async (_url, opts) => {
    signal = opts.signal;
    signal.addEventListener('abort', () => aborted++);
    return { ok: false, status: 503, text() { textCalls++; return gate.promise; } };
  }, 10);
  let settled = false;
  const task = p.analyze(input).finally(() => { settled = true; });
  await new Promise((resolve) => setTimeout(resolve, 30));
  assert.equal(signal.aborted, true);
  assert.equal(aborted, 1);
  assert.equal(textCalls, 1);
  assert.equal(settled, false);
  gate.resolve('late body');
  await assert.rejects(within(task), /HTTP 503: late body/);
});
test('production error text rejection after abort returns HTTP status, not timeout', { timeout: 1000 }, async () => {
  const gate = deferred();
  const p = provider(async () => ({ ok: false, status: 503, text: () => gate.promise }), 10);
  const task = p.analyze(input);
  await new Promise((resolve) => setTimeout(resolve, 30));
  gate.reject(Object.assign(Error('aborted'), { name: 'AbortError' }));
  await assert.rejects(within(task), /HTTP 503/);
});
