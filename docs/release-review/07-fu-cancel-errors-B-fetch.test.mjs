import assert from 'node:assert/strict';
import { test } from 'node:test';
import { spawn } from 'node:child_process';
import { createOpenAICompatibleProvider } from '../../web/analysis.mjs';

const never = () => new Promise(() => {});
const input = { snapshot: {}, localReport: { cells: [] } };
const bounded = (promise, ms = 60) => Promise.race([
  promise.then(() => 'resolved', () => 'rejected'),
  new Promise(resolve => setTimeout(() => resolve('pending'), ms)),
]);

for (const kind of ['fetch-hang', 'late-fetch-reject', 'late-http-status', 'text-getter-throws', 'text-hang']) {
  test(`pinned provider ${kind}: distinguish timeout signal from settlement`, async () => {
    let signal, release;
    const fetchImpl = (_url, options) => {
      signal = options.signal;
      if (kind === 'fetch-hang' || kind === 'late-fetch-reject' || kind === 'late-http-status') {
        return new Promise((resolve, reject) => { release = kind === 'late-fetch-reject' ? reject : resolve; });
      }
      if (kind === 'text-getter-throws') return { ok: false, status: 503, get text() { throw Error('getter failed'); } };
      return { ok: false, status: 503, text: never };
    };
    const provider = createOpenAICompatibleProvider({ endpoint: 'http://localhost:9', model: 'fixture', timeoutMs: 5, fetchImpl });
    const work = provider.analyze(input);
    const initial = await bounded(work, 35);
    assert.equal(signal.aborted, kind !== 'text-getter-throws');
    if (kind === 'text-getter-throws') {
      assert.equal(initial, 'rejected');
      await assert.rejects(work, /HTTP 503$/);
    } else {
      assert.equal(initial, 'pending');
      if (kind === 'late-fetch-reject') {
        release(Object.assign(Error('late network failure'), { name: 'AbortError' }));
        await assert.rejects(work, /AI endpoint timed out/);
      } else if (kind === 'late-http-status') {
        release({ ok: false, status: 418, text: async () => 'late body' });
        await assert.rejects(work, /HTTP 418: late body/);
      }
    }
  });
}

// Child isolation catches unhandledRejection without node:test interception.
// This independently models an abort race around fetch, text and json reads.
const childSource = String.raw`
const kind = process.env.DG_FETCH_KIND;
const unhandled = [];
process.on('unhandledRejection', error => unhandled.push(String(error?.message ?? error)));
let adds = 0, removes = 0, clears = 0, aborts = 0, fetchCalls = 0, textCalls = 0, jsonCalls = 0;
const controller = new AbortController();
const originalAdd = controller.signal.addEventListener.bind(controller.signal);
const originalRemove = controller.signal.removeEventListener.bind(controller.signal);
controller.signal.addEventListener = (...args) => { adds++; return originalAdd(...args); };
controller.signal.removeEventListener = (...args) => { removes++; return originalRemove(...args); };
let releaseLate;
const never = () => new Promise(() => {});
const late = () => new Promise((resolve, reject) => { releaseLate = { resolve, reject }; });
function fixture() {
  fetchCalls++;
  if (kind === 'fetch-hang' || kind === 'late-fetch-reject') return kind === 'fetch-hang' ? never() : late();
  if (kind === 'late-status') return late();
  if (kind === 'text-getter-throws') return Promise.resolve({ ok: false, status: 503, get text() { throw Error('getter failure'); } });
  if (kind === 'text-hang') return Promise.resolve({ ok: false, status: 503, text() { textCalls++; return never(); } });
  if (kind === 'text-late-reject') return Promise.resolve({ ok: false, status: 503, text() { textCalls++; return late(); } });
  if (kind === 'json-hang') return Promise.resolve({ ok: true, json() { jsonCalls++; return never(); } });
  return Promise.resolve({ ok: false, status: 503, text: async () => 'bad' });
}
async function candidate(fetchImpl, signal) {
  if (signal.aborted) throw signal.reason;
  let rejectAbort;
  const aborted = new Promise((_, reject) => { rejectAbort = reject; });
  const onAbort = () => { aborts++; rejectAbort(signal.reason); };
  signal.addEventListener('abort', onAbort, { once: true });
  const race = operation => Promise.race([Promise.resolve().then(operation), aborted]);
  try {
    if (signal.aborted) throw signal.reason;
    const response = await race(() => fetchImpl());
    if (!response.ok) {
      let detail = '';
      try { detail = await race(() => response.text()); }
      catch (error) { if (signal.aborted) throw signal.reason; }
      throw Error('HTTP ' + response.status + (detail ? ': ' + detail : ''));
    }
    return await race(() => response.json());
  } finally { signal.removeEventListener('abort', onAbort); }
}
const timeout = setTimeout(() => controller.abort(Error('timeout wins')), 8);
const started = performance.now();
let status = 'pending', outcome = '';
const work = candidate(fixture, controller.signal).then(
  value => { status = 'resolved'; outcome = String(value); },
  error => { status = 'rejected'; outcome = String(error?.message ?? error); },
).finally(() => { clearTimeout(timeout); clears++; });
await Promise.race([work, new Promise(resolve => setTimeout(resolve, 70))]);
if (releaseLate) {
  if (kind === 'late-status') releaseLate.resolve({ ok: false, status: 418, text: async () => 'late' });
  else releaseLate.reject(Error('late rejection'));
}
await new Promise(resolve => setTimeout(resolve, 15));
console.log(JSON.stringify({ kind, status, outcome, elapsedMs: Math.round(performance.now() - started), adds, removes, clears, aborts, fetchCalls, textCalls, jsonCalls, unhandled }));
`;

async function runChild(kind) {
  const child = spawn(process.execPath, ['--input-type=module', '--unhandled-rejections=warn', '-e', childSource], {
    env: { ...process.env, DG_FETCH_KIND: kind }, stdio: ['ignore', 'pipe', 'pipe'],
  });
  let stdout = '', stderr = '';
  child.stdout.setEncoding('utf8').on('data', data => { stdout += data; });
  child.stderr.setEncoding('utf8').on('data', data => { stderr += data; });
  let watchdog;
  const exit = await Promise.race([
    new Promise(resolve => child.on('close', (code, signal) => resolve({ code, signal }))),
    new Promise(resolve => { watchdog = setTimeout(() => { child.kill('SIGKILL'); resolve({ timedOut: true }); }, 1200); }),
  ]);
  clearTimeout(watchdog);
  assert.equal(exit.timedOut, undefined, `${kind}: watchdog expired`);
  assert.equal(exit.code, 0, `${kind}: ${stderr}`);
  assert.equal(stderr.trim(), '', `${kind}: warning/rejection`);
  return JSON.parse(stdout.trim());
}

for (const kind of ['fetch-hang', 'late-fetch-reject', 'late-status', 'text-getter-throws', 'text-hang', 'text-late-reject', 'json-hang']) {
  test(`candidate ${kind}: bounded timeout, error precedence, no rejection leaks`, async () => {
    const result = await runChild(kind);
    if (kind === 'text-getter-throws') {
      assert.equal(result.outcome, 'HTTP 503');
      assert.equal(result.aborts, 0);
    } else {
      assert.equal(result.outcome, 'timeout wins');
      assert.equal(result.aborts, 1);
    }
    assert.equal(result.status, 'rejected');
    assert.equal(result.adds, 1);
    assert.equal(result.removes, 1);
    assert.equal(result.clears, 1);
    assert.deepEqual(result.unhandled, []);
    assert.ok(result.elapsedMs < 100, JSON.stringify(result));
    console.log('fetch-errors-B:', JSON.stringify(result));
  });
}
