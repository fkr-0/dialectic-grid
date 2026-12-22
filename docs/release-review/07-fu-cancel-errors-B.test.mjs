import assert from 'node:assert/strict';
import { test } from 'node:test';
import { spawn } from 'node:child_process';

// The child is the unhandledRejection oracle: a parent-level test hook would
// interfere with node:test and a permanently pending cancel would leak a test.
const childSource = String.raw`
import { createOpenAICompatibleProvider } from './web/analysis.mjs';
const kind = process.env.DG_CANCEL_KIND;
let cancelCalls = 0, readCalls = 0, adds = 0, removes = 0;
const unhandled = [];
process.on('unhandledRejection', e => unhandled.push(String(e?.message ?? e)));
const pending = () => new Promise(() => {});
const ctl = new AbortController();
const add = ctl.signal.addEventListener.bind(ctl.signal);
const remove = ctl.signal.removeEventListener.bind(ctl.signal);
ctl.signal.addEventListener = (...args) => { adds++; return add(...args); };
ctl.signal.removeEventListener = (...args) => { removes++; return remove(...args); };

// Candidate contract: synchronous and asynchronous cancellation errors are
// best effort, never delay settlement and never replace the abort reason.
async function candidate(reader, signal) {
  if (signal.aborted) throw signal.reason ?? Error('abort');
  let cancelled = false;
  const cancelOnce = () => {
    if (cancelled) return;
    cancelled = true;
    try { Promise.resolve(reader.cancel()).catch(() => {}); }
    catch { /* synchronous cancellation failure is non-fatal */ }
  };
  let rejectAbort;
  const abortPromise = new Promise((_, reject) => { rejectAbort = reject; });
  const onAbort = () => { cancelOnce(); rejectAbort(signal.reason ?? Error('abort')); };
  signal.addEventListener('abort', onAbort, { once: true });
  try {
    if (signal.aborted) { cancelOnce(); throw signal.reason ?? Error('abort'); }
    while (true) {
      const value = await Promise.race([Promise.resolve().then(() => reader.read()), abortPromise]);
      if (value.done) return 'eof';
    }
  } finally {
    signal.removeEventListener('abort', onAbort);
    if (signal.aborted) cancelOnce();
  }
}

const cancelBehavior = () => {
  cancelCalls++;
  if (kind === 'sync-throw') throw Error('sync cancellation failure');
  if (kind === 'async-reject') return Promise.reject(Error('async cancellation failure'));
  if (kind === 'pending-cancel') return pending();
  return Promise.resolve();
};
const reader = { read() { readCalls++; return pending(); }, cancel: cancelBehavior };
const started = performance.now();
let status = 'pending';
let outcome;
if (kind === 'pre-abort') ctl.abort(Error('first abort'));
const work = candidate(reader, ctl.signal).then(
  value => { status = 'resolved'; outcome = String(value); },
  error => { status = 'rejected'; outcome = String(error?.message ?? error); },
);
if (kind !== 'pre-abort') {
  await new Promise(resolve => setTimeout(resolve, 0));
  ctl.abort(Error('first abort'));
  ctl.abort(Error('second abort'));
  ctl.abort(Error('third abort'));
}
await Promise.race([work, new Promise(resolve => setTimeout(resolve, 65))]);
const settledMs = Math.round(performance.now() - started);
await new Promise(resolve => setTimeout(resolve, 15)); // let rejection events fire
console.log(JSON.stringify({ kind, status, outcome, settledMs, cancelCalls, readCalls, adds, removes, unhandled }));
`;

async function runChild(kind) {
  const started = Date.now();
  const child = spawn(process.execPath, ['--input-type=module', '--unhandled-rejections=warn', '-e', childSource], {
    cwd: process.cwd(), env: { ...process.env, DG_CANCEL_KIND: kind }, stdio: ['ignore', 'pipe', 'pipe'],
  });
  let stdout = '', stderr = '';
  child.stdout.setEncoding('utf8').on('data', chunk => { stdout += chunk; });
  child.stderr.setEncoding('utf8').on('data', chunk => { stderr += chunk; });
  let timer;
  const result = await Promise.race([
    new Promise(resolve => child.on('close', (code, signal) => resolve({ code, signal }))),
    new Promise(resolve => { timer = setTimeout(() => { child.kill('SIGKILL'); resolve({ timedOut: true }); }, 1200); }),
  ]);
  clearTimeout(timer);
  assert.equal(result.timedOut, undefined, `${kind}: child hung after ${Date.now() - started} ms`);
  assert.equal(result.code, 0, `${kind}: exit ${result.code}: ${stderr}`);
  assert.equal(stderr.trim(), '', `${kind}: unexpected warning/error`);
  const lines = stdout.trim().split('\n');
  assert.equal(lines.length, 1, `${kind}: one structured record`);
  return JSON.parse(lines[0]);
}

for (const kind of ['sync-throw', 'async-reject', 'pending-cancel', 'multiple-aborts', 'pre-abort']) {
  test(`candidate isolated ${kind}: no unhandled cancellation and bounded settlement`, async () => {
    const result = await runChild(kind);
    assert.equal(result.status, 'rejected');
    assert.equal(result.outcome, 'first abort');
    assert.ok(result.settledMs < 100, JSON.stringify(result));
    assert.deepEqual(result.unhandled, []);
    assert.equal(result.cancelCalls, kind === 'pre-abort' ? 0 : 1);
    assert.equal(result.readCalls, kind === 'pre-abort' ? 0 : 1);
    assert.equal(result.adds, kind === 'pre-abort' ? 0 : 1);
    assert.equal(result.removes, kind === 'pre-abort' ? 0 : 1);
    console.log('cancel-errors-B:', JSON.stringify(result));
  });
}

test('pinned production: abort-ignoring HTTP response.text remains pending', async () => {
  // This is deliberately in-process: no reader/cancel seam exists in pinned source.
  const { createOpenAICompatibleProvider } = await import('../../web/analysis.mjs');
  let signal;
  const provider = createOpenAICompatibleProvider({
    endpoint: 'http://localhost:9', model: 'fixture', timeoutMs: 5,
    fetchImpl: async (_url, opts) => {
      signal = opts.signal;
      return { ok: false, status: 503, text: () => new Promise(() => {}) };
    },
  });
  const work = provider.analyze({ snapshot: {}, localReport: { cells: [] } });
  const state = await Promise.race([work.then(() => 'resolved', () => 'rejected'), new Promise(resolve => setTimeout(() => resolve('pending'), 40))]);
  assert.equal(state, 'pending');
  assert.equal(signal.aborted, true);
});
