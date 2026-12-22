import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { test } from 'node:test';

// Fresh child process per fixture: fake global timers cannot contaminate siblings.
const childSource = String.raw`
import { createOpenAICompatibleProvider } from './web/analysis.mjs';
const { mode, kind, timeout } = JSON.parse(process.env.DG_TIMER_SCENARIO);
const originalSet = globalThis.setTimeout;
const originalClear = globalThis.clearTimeout;
const events = [], unhandled = [];
const scheduled = new Map();
let nextId = 0, release;
process.on('unhandledRejection', reason => unhandled.push(String(reason?.message ?? reason)));
globalThis.setTimeout = (fn, delay, ...args) => {
  const id = ++nextId;
  events.push(['schedule', id, typeof delay === 'number' ? String(delay) : typeof delay]);
  // Retain native coercion/clamping, and keep timer records until cleared/fired.
  scheduled.set(id, originalSet(() => { events.push(['fire', id]); fn(...args); }, delay));
  return id;
};
globalThis.clearTimeout = id => {
  events.push(['clear', id]);
  const native = scheduled.get(id);
  if (native !== undefined) originalClear(native);
  scheduled.delete(id);
};
const late = () => new Promise((resolve, reject) => { release = { resolve, reject }; });
const payload = { choices: [{ message: { content: '{"summary":"late success"}' } }] };
let signal;
const fetchImpl = (_url, options) => {
  signal = options.signal;
  events.push(['fetch']);
  if (kind === 'late-status') return late();
  if (kind === 'early-status') return Promise.resolve({ ok: false, status: 409, text: async () => { events.push(['text']); return 'conflict'; } });
  if (kind === 'fetch-reject') return Promise.reject(Error('fetch failed'));
  if (kind === 'late-json') return Promise.resolve({ ok: true, json: () => { events.push(['json']); return late(); } });
  return Promise.resolve({ ok: true, json: async () => payload });
};
function candidate(fetcher, timeoutMs) {
  return async () => {
    const controller = new AbortController();
    let timer, abortListener;
    const aborted = new Promise((_, reject) => {
      abortListener = () => reject(Error('AI endpoint timed out'));
      controller.signal.addEventListener('abort', abortListener, { once: true });
    });
    timer = setTimeout(() => controller.abort(), timeoutMs);
    const race = job => Promise.race([Promise.resolve().then(job), aborted]);
    try {
      const response = await race(() => fetcher('', { signal: controller.signal }));
      if (!response.ok) {
        let detail = '';
        try { detail = await race(() => response.text()); } catch (error) { if (controller.signal.aborted) throw error; }
        throw Error('AI endpoint failed with HTTP ' + response.status + (detail ? ': ' + detail : ''));
      }
      return await race(() => response.json());
    } finally {
      controller.signal.removeEventListener('abort', abortListener);
      clearTimeout(timer);
    }
  };
}
const provider = createOpenAICompatibleProvider({ endpoint: 'http://localhost:9', model: 'fixture', fetchImpl, timeoutMs: timeout });
const run = mode === 'pinned' ? () => provider.analyze({ snapshot: {}, localReport: { cells: [] } }) : candidate(fetchImpl, timeout);
let outcome = 'pending', detail = '';
const work = run().then(value => { outcome = 'resolved'; detail = JSON.stringify(value); }, error => { outcome = 'rejected'; detail = String(error?.message ?? error); });
// Native-only observation timer, deliberately bypassing the instrumented global.
await new Promise(resolve => originalSet(resolve, 25));
const preRelease = { outcome, detail, aborted: signal?.aborted, events: events.slice() };
if (release) {
  events.push(['release-late']);
  release.resolve(kind === 'late-status'
    ? { ok: false, status: 409, text: async () => { events.push(['text']); return 'conflict'; } }
    : payload);
}
await Promise.race([work, new Promise(resolve => originalSet(resolve, 25))]);
await new Promise(resolve => originalSet(resolve, 5));
console.log(JSON.stringify({ mode, kind, timeoutType: typeof timeout, timeout: String(timeout), preRelease, outcome, detail, aborted: signal?.aborted, events, unhandled }));
`;

async function child(mode, kind, timeout) {
  const processChild = spawn(process.execPath, ['--input-type=module', '--unhandled-rejections=warn', '-e', childSource], {
    env: { ...process.env, DG_TIMER_SCENARIO: JSON.stringify({ mode, kind, timeout }) },
    cwd: process.cwd(), stdio: ['ignore', 'pipe', 'pipe'],
  });
  let stdout = '', stderr = '';
  processChild.stdout.on('data', chunk => stdout += chunk);
  processChild.stderr.on('data', chunk => stderr += chunk);
  const closed = new Promise(resolve => processChild.once('close', (code, signal) => resolve({ code, signal })));
  const watchdog = setTimeout(() => processChild.kill('SIGKILL'), 1200);
  const exit = await closed;
  clearTimeout(watchdog);
  assert.equal(exit.signal, null, `child watchdog killed ${mode}/${kind}/${timeout}`);
  assert.equal(exit.code, 0, stderr);
  if (typeof timeout === 'number' && timeout < 0) {
    assert.match(stderr, /TimeoutNegativeWarning/);
  } else if (timeout === 'abc') {
    assert.match(stderr, /TimeoutNaNWarning/);
  } else {
    assert.equal(stderr.trim(), '', 'no unexpected warnings or unhandled rejections');
  }
  assert.doesNotMatch(stderr, /UnhandledPromiseRejection|Unhandled rejection|unhandledRejection/i);
  const data = JSON.parse(stdout.trim());
  assert.deepEqual(data.unhandled, []);
  console.log('timer-C', JSON.stringify(data));
  return data;
}

for (const timeout of [0, -1, -100, null, '0', 'abc', false, 2.5]) {
  for (const mode of ['pinned', 'candidate']) {
    test(`${mode}: timer coercion ${JSON.stringify(timeout)}`, async () => {
      const result = await child(mode, 'late-json', timeout);
      assert.equal(result.events.filter(e => e[0] === 'schedule').length, 1);
      assert.equal(result.events.filter(e => e[0] === 'fire').length, 1);
      assert.equal(result.preRelease.aborted, true);
      assert.equal(result.preRelease.outcome, mode === 'pinned' ? 'pending' : 'rejected');
      assert.equal(result.outcome, mode === 'pinned' ? 'resolved' : 'rejected');
      assert.equal(result.events.filter(e => e[0] === 'clear').length, 1);
      assert.ok(result.events.findIndex(e => e[0] === 'clear') > result.events.findIndex(e => e[0] === 'release-late') || mode === 'candidate');
    });
  }
}

for (const mode of ['pinned', 'candidate']) {
  for (const kind of ['success', 'fetch-reject', 'early-status', 'late-status', 'late-json']) {
    test(`${mode}: ${kind} settlement and clearTimeout order`, async () => {
      const result = await child(mode, kind, 12);
      const clears = result.events.filter(e => e[0] === 'clear');
      assert.equal(clears.length, 1);
      assert.equal(clears[0][1], 1);
      if (kind === 'success') {
        assert.equal(result.outcome, 'resolved');
        assert.equal(result.events.filter(e => e[0] === 'fire').length, 0);
      } else if (kind === 'fetch-reject') {
        assert.equal(result.outcome, 'rejected');
        assert.match(result.detail, /fetch failed/);
        assert.equal(result.events.filter(e => e[0] === 'fire').length, 0);
      } else if (kind === 'early-status') {
        assert.equal(result.outcome, 'rejected');
        assert.match(result.detail, /HTTP 409: conflict/);
        assert.equal(result.events.filter(e => e[0] === 'fire').length, 0);
      } else if (kind === 'late-status') {
        assert.equal(result.preRelease.outcome, mode === 'pinned' ? 'pending' : 'rejected');
        assert.equal(result.outcome, 'rejected');
        assert.match(result.detail, mode === 'pinned' ? /HTTP 409: conflict/ : /timed out/);
        assert.equal(result.events.filter(e => e[0] === 'fire').length, 1);
      } else {
        assert.equal(result.preRelease.outcome, mode === 'pinned' ? 'pending' : 'rejected');
        assert.equal(result.outcome, mode === 'pinned' ? 'resolved' : 'rejected');
        assert.equal(result.events.filter(e => e[0] === 'fire').length, 1);
      }
    });
  }
}
