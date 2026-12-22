import assert from 'node:assert/strict';
import { test } from 'node:test';
import { spawnSync } from 'node:child_process';
import { createOpenAICompatibleProvider } from '../../web/analysis.mjs';

const delay = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
const never = () => new Promise(() => {});
const abortError = () => new DOMException('Timed out', 'AbortError');

// A candidate integration seam, NOT the production implementation.
async function fallback(response, signal) {
  if (signal.aborted) throw signal.reason ?? abortError();
  let onAbort;
  const aborted = new Promise((_, reject) => {
    onAbort = () => reject(signal.reason ?? abortError());
    signal.addEventListener('abort', onAbort, { once: true });
  });
  try {
    // Recheck after registration; abort may have occurred at this boundary.
    if (signal.aborted) throw signal.reason ?? abortError();
    const consume = () => response.ok ? response.json() : response.text();
    return await Promise.race([Promise.resolve().then(consume), aborted]);
  } finally {
    signal.removeEventListener('abort', onAbort);
  }
}

function trackedController() {
  const controller = new AbortController();
  const signal = controller.signal;
  const add = signal.addEventListener.bind(signal);
  const remove = signal.removeEventListener.bind(signal);
  const counts = { add: 0, remove: 0, active: 0 };
  signal.addEventListener = (...args) => { counts.add++; counts.active++; return add(...args); };
  signal.removeEventListener = (...args) => { counts.remove++; counts.active--; return remove(...args); };
  return { controller, counts };
}

test('already aborted before consumption registers no listener or invokes json', async () => {
  const { controller, counts } = trackedController();
  controller.abort(abortError());
  let invoked = 0;
  await assert.rejects(fallback({ ok: true, json() { invoked++; return never(); } }, controller.signal), /Timed out/);
  assert.deepEqual(counts, { add: 0, remove: 0, active: 0 });
  assert.equal(invoked, 0);
});

test('successful JSON-only fake removes exactly one listener', async () => {
  const { controller, counts } = trackedController();
  const value = { choices: [{ message: { content: '{"summary":"ok"}' } }] };
  assert.deepEqual(await fallback({ ok: true, json: async () => value }, controller.signal), value);
  assert.deepEqual(counts, { add: 1, remove: 1, active: 0 });
  controller.abort(abortError());
  assert.equal(counts.active, 0);
});

for (const ok of [true, false]) {
  test(`never-settling ${ok ? 'json' : 'text'} ignoring abort is caller-bounded and listener-balanced`, async () => {
    const { controller, counts } = trackedController();
    const response = ok ? { ok, json: never } : { ok, text: never };
    const running = fallback(response, controller.signal);
    setTimeout(() => controller.abort(abortError()), 5);
    const result = await Promise.race([running.then(() => 'resolved', () => 'rejected'), delay(150).then(() => 'pending')]);
    assert.equal(result, 'rejected');
    await assert.rejects(running, /Timed out/);
    assert.deepEqual(counts, { add: 1, remove: 1, active: 0 });
  });
}

test('late rejection of abandoned JSON promise does not produce unhandled rejection warning', () => {
  const script = `
    import { setTimeout as delay } from 'node:timers/promises';
    let onAbort;
    const controller = new AbortController();
    const body = new Promise((_, reject) => setTimeout(() => reject(Error('late-body-rejection')), 30));
    const aborted = new Promise((_, reject) => { onAbort = () => reject(Error('deadline')); controller.signal.addEventListener('abort', onAbort, { once: true }); });
    const promise = (async () => { try { return await Promise.race([body, aborted]); } finally { controller.signal.removeEventListener('abort', onAbort); } })();
    setTimeout(() => controller.abort(), 5);
    try { await promise; process.exitCode = 2; } catch (error) { if (error.message !== 'deadline') process.exitCode = 3; }
    await delay(65);
  `;
  const child = spawnSync(process.execPath, ['--unhandled-rejections=strict', '--input-type=module', '-e', script], { encoding: 'utf8', timeout: 2000 });
  assert.equal(child.status, 0, `stdout=${child.stdout} stderr=${child.stderr}`);
  assert.doesNotMatch(child.stderr, /UnhandledPromiseRejection|late-body-rejection/);
});

test('pinned production JSON-only fake ignoring abort remains pending: counterexample', async () => {
  let signal;
  const provider = createOpenAICompatibleProvider({ endpoint: 'http://localhost:9', model: 'fixture', timeoutMs: 5,
    fetchImpl: async (_, options) => { signal = options.signal; return { ok: true, json: never }; } });
  const running = provider.analyze({ snapshot: {}, localReport: { cells: [] } });
  const outcome = await Promise.race([running.then(() => 'resolved', () => 'rejected'), delay(45).then(() => 'pending')]);
  assert.equal(outcome, 'pending');
  assert.equal(signal.aborted, true);
});
