import test from 'node:test';
import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { createOpenAICompatibleProvider } from '../../web/analysis.mjs';

// One subprocess per case: node:test may otherwise intercept unhandledRejection.
const childSource = String.raw`
const kind = process.env.CASE_KIND;
const pending = () => new Promise(() => {});
const events = [], unhandled = [];
process.on('unhandledRejection', reason => unhandled.push(String(reason?.message ?? reason)));
const controller = new AbortController();
let adds = 0, removes = 0, cancels = 0, reads = 0, releases = 0;
const signal = controller.signal;
const add = signal.addEventListener.bind(signal);
const remove = signal.removeEventListener.bind(signal);
signal.addEventListener = (...args) => { if(args[0] === 'abort') adds++; return add(...args); };
signal.removeEventListener = (...args) => { if(args[0] === 'abort') removes++; return remove(...args); };
let reader;
const cancelObject = {
  get then() {
    events.push('then-get');
    if (kind === 'then-get-throw') throw Error('hostile then getter');
    if (kind === 'then-get-reject') return (_resolve, reject) => reject(Error('hostile then rejection'));
    return (_resolve, _reject) => {};
  }
};
reader = {
  read() { reads++; return pending(); },
  releaseLock() { releases++; },
  cancel() {
    cancels++; events.push('cancel');
    if (kind === 'sync-throw') throw Error('sync cancel');
    if (kind === 'promise-reject') return Promise.reject(Error('async cancel'));
    if (kind === 'abort-reentrant') controller.abort(Error('nested abort'));
    if (kind.startsWith('then-get')) return cancelObject;
    if (kind === 'never-settle') return pending();
    return Promise.resolve();
  }
};
async function reference() {
  if (signal.aborted) throw signal.reason;
  let cancelled = false, rejectStop;
  const stop = new Promise((_, reject) => { rejectStop = reject; });
  const cancelOnce = () => {
    if (cancelled) return;
    cancelled = true;
    try { Promise.resolve(reader.cancel()).catch(() => {}); }
    catch { events.push('caught-sync'); }
  };
  const onAbort = () => { events.push('abort-listener'); cancelOnce(); rejectStop(signal.reason); };
  signal.addEventListener('abort', onAbort, { once: true });
  try {
    if (signal.aborted) { cancelOnce(); throw signal.reason; }
    await Promise.race([Promise.resolve().then(() => reader.read()), stop]);
  } finally {
    signal.removeEventListener('abort', onAbort);
    try { reader.releaseLock(); } catch {}
  }
}
if (kind === 'pre-abort') controller.abort(Error('outer abort'));
const started = performance.now();
const work = reference().then(() => 'resolved', err => String(err?.message ?? err));
if (kind !== 'pre-abort') {
  await Promise.resolve();
  controller.abort(Error('outer abort'));
  controller.abort(Error('second abort'));
}
const result = await Promise.race([work, new Promise(resolve => setTimeout(() => resolve('WATCHDOG'), 70))]);
await new Promise(resolve => setTimeout(resolve, 15)); // rejection event turn
console.log(JSON.stringify({kind,result,elapsed: Math.round(performance.now()-started),adds,removes,cancels,reads,releases,events,unhandled}));
`;

function runCase(kind) {
  return new Promise((resolve, reject) => {
    const child = spawn(process.execPath, ['--input-type=module', '--unhandled-rejections=warn', '-e', childSource], {
      env: { ...process.env, CASE_KIND: kind }, stdio: ['ignore', 'pipe', 'pipe'],
    });
    let out = '', err = '';
    child.stdout.on('data', chunk => { out += chunk; });
    child.stderr.on('data', chunk => { err += chunk; });
    const guard = setTimeout(() => { child.kill('SIGKILL'); reject(Error(kind + ': process watchdog')); }, 1200);
    child.on('error', reject);
    child.on('close', code => {
      clearTimeout(guard);
      if (code !== 0 || err.trim()) return reject(Error(kind + ': code=' + code + ' stderr=' + err));
      try { resolve(JSON.parse(out.trim())); } catch (error) { reject(error); }
    });
  });
}
for (const kind of [
  'then-get-throw', 'then-get-reject', 'sync-throw', 'promise-reject',
  'abort-reentrant', 'never-settle', 'normal', 'pre-abort',
]) {
  test('isolated reference cancellation: ' + kind, async () => {
    const result = await runCase(kind);
    assert.equal(result.result, 'outer abort');
    assert.deepEqual(result.unhandled, []);
    assert.ok(result.elapsed < 100, JSON.stringify(result));
    assert.equal(result.cancels, kind === 'pre-abort' ? 0 : 1);
    assert.equal(result.reads, kind === 'pre-abort' ? 0 : 1);
    assert.equal(result.releases, kind === 'pre-abort' ? 0 : 1);
    assert.equal(result.adds, kind === 'pre-abort' ? 0 : 1);
    assert.equal(result.removes, kind === 'pre-abort' ? 0 : 1);
    if (kind === 'then-get-throw') { assert.ok(result.events.includes('then-get')); assert.ok(!result.events.includes('caught-sync')); }
    if (kind === 'abort-reentrant') assert.equal(result.events.filter(e => e === 'cancel').length, 1);
  });
}

test('pinned provider: fulfilled 503 body ignores deadline, unlike reference', async () => {
  let signal;
  const provider = createOpenAICompatibleProvider({
    endpoint: 'http://localhost:9', model: 'fixture', timeoutMs: 5,
    fetchImpl: async (_url, opts) => {
      signal = opts.signal;
      return { ok: false, status: 503, text: () => new Promise(() => {}) };
    },
  });
  const work = provider.analyze({ snapshot: {}, localReport: { cells: [] } });
  const outcome = await Promise.race([
    work.then(() => 'resolved', () => 'rejected'),
    new Promise(resolve => setTimeout(() => resolve('pending'), 35)),
  ]);
  assert.equal(outcome, 'pending');
  assert.equal(signal.aborted, true);
});
