import assert from 'node:assert/strict';
import { test } from 'node:test';
import { createOpenAICompatibleProvider } from '../web/analysis.mjs';

const endpoint = 'http://127.0.0.1:1234';
const valid = JSON.stringify({ choices: [{ message: { content: '{"summary":"ok"}' } }] });
const input = { snapshot: { cells: [], title: 'x' }, localReport: { summary: '', totals: {}, cells: [] } };
const abortError = () => Object.assign(new Error('aborted'), { name: 'AbortError' });
const delay = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

function makeProvider(fetchImpl, timeoutMs = 20) {
  return createOpenAICompatibleProvider({ endpoint, model: 'fixture', fetchImpl, timeoutMs });
}

function stalledBody({ ok, status = 200, onAbort = 'reject' }) {
  let signal;
  let settle;
  let reads = 0;
  const fetchImpl = async (_url, options) => {
    signal = options.signal;
    return {
      ok, status,
      text() {
        reads++;
        return new Promise((resolve, reject) => {
          settle = { resolve, reject };
          if (onAbort === 'reject') signal.addEventListener('abort', () => reject(abortError()), { once: true });
          if (onAbort === 'throw') signal.addEventListener('abort', () => reject(new Error('body IO failed')), { once: true });
        });
      },
    };
  };
  return { fetchImpl, get signal() { return signal; }, get settle() { return settle; }, get reads() { return reads; } };
}

test('2xx body AbortError after headers maps to timeout', async () => {
  const fixture = stalledBody({ ok: true });
  await assert.rejects(makeProvider(fixture.fetchImpl).analyze(input), /AI endpoint timed out/);
  assert.equal(fixture.signal.aborted, true);
  assert.equal(fixture.reads, 1);
});

test('non-2xx body AbortError is swallowed and maps to HTTP status', async () => {
  const fixture = stalledBody({ ok: false, status: 503 });
  await assert.rejects(makeProvider(fixture.fetchImpl).analyze(input), /^Error: AI endpoint failed with HTTP 503$/);
  assert.equal(fixture.signal.aborted, true);
});

test('2xx non-AbortError body throw retains its error', async () => {
  const fixture = stalledBody({ ok: true, onAbort: 'throw' });
  await assert.rejects(makeProvider(fixture.fetchImpl).analyze(input), /body IO failed/);
  assert.equal(fixture.signal.aborted, true);
});

test('non-2xx body throw is swallowed and maps to HTTP status', async () => {
  const fixture = stalledBody({ ok: false, status: 429, onAbort: 'throw' });
  await assert.rejects(makeProvider(fixture.fetchImpl).analyze(input), /^Error: AI endpoint failed with HTTP 429$/);
});

for (const ok of [true, false]) {
  test(`${ok ? '2xx' : 'non-2xx'} transport ignores abort: deadline does not settle body`, async () => {
    const fixture = stalledBody({ ok, status: 502, onAbort: 'ignore' });
    const operation = makeProvider(fixture.fetchImpl).analyze(input);
    const result = await Promise.race([operation.then(() => 'settled', () => 'rejected'), delay(60).then(() => 'pending')]);
    assert.equal(result, 'pending');
    assert.equal(fixture.signal.aborted, true);
    fixture.settle.resolve(ok ? valid : 'backend diagnostic');
    if (ok) assert.deepEqual(await operation, { summary: 'ok' });
    else await assert.rejects(operation, /AI endpoint failed with HTTP 502: backend diagnostic/);
  });
}

test('late AbortError after deadline remains mapped on 2xx', async () => {
  const fixture = stalledBody({ ok: true, onAbort: 'ignore' });
  const operation = makeProvider(fixture.fetchImpl).analyze(input);
  await delay(35);
  assert.equal(fixture.signal.aborted, true);
  fixture.settle.reject(abortError());
  await assert.rejects(operation, /AI endpoint timed out/);
});
