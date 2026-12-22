import assert from 'node:assert/strict';
import { test } from 'node:test';
import { spawn } from 'node:child_process';

// Child isolation observes genuine process-level unhandledRejection and the
// production provider without replacing web/analysis.mjs or sharing globals.
const childSource = String.raw`
import { createOpenAICompatibleProvider } from './web/analysis.mjs';
const kind = process.env.DG_KIND;
const unhandled = [];
process.on('unhandledRejection', e => unhandled.push(String(e?.message ?? e)));
const realSetTimeout = globalThis.setTimeout;
const realClearTimeout = globalThis.clearTimeout;
let timers = 0, clears = 0, aborts = 0, fetchCalls = 0, textAccesses = 0;
let signal, settleLate, status = 'pending', outcome = '';
globalThis.setTimeout = (fn, ms, ...rest) => {
  timers++;
  return realSetTimeout(fn, ms, ...rest);
};
globalThis.clearTimeout = id => { clears++; return realClearTimeout(id); };
function fetchImpl(_url, options) {
  fetchCalls++;
  signal = options.signal;
  signal.addEventListener('abort', () => { aborts++; }, { once: true });
  if (kind === 'then-getter-throws') return Object.defineProperty({}, 'then', {
    get() { throw Error('hostile then getter'); },
  });
  if (kind === 'then-double-resolve') return {
    then(resolve, reject) {
      resolve({ ok: false, status: 429, text: async () => 'first' });
      reject(Error('second rejection'));
      resolve({ ok: false, status: 500, text: async () => 'third' });
    },
  };
  if (kind === 'then-double-reject') return {
    then(resolve, reject) {
      reject(Error('first rejection'));
      resolve({ ok: false, status: 200 });
      reject(Error('third rejection'));
    },
  };
  if (kind === 'ok-getter-throws') return { get ok() { throw Error('hostile ok getter'); } };
  if (kind === 'status-getter-throws') return {
    ok: false, get status() { throw Error('hostile status getter'); },
    text: async () => '',
  };
  if (kind === 'text-access-aborts') return {
    ok: false, status: 503,
    get text() {
      textAccesses++;
      // Reentrant access to the current signal while provider awaits a body.
      options.signal.dispatchEvent(new Event('probe'));
      throw Error('hostile text getter');
    },
  };
  if (kind === 'text-access-aborterror') return {
    ok: false, status: 503,
    get text() { textAccesses++; throw Object.assign(Error('spoofed'), { name: 'AbortError' }); },
  };
  if (kind === 'then-late-reject') return {
    then(_resolve, reject) {
      settleLate = () => reject(Object.assign(Error('late abort'), { name: 'AbortError' }));
    },
  };
  throw Error('unknown fixture');
}
const provider = createOpenAICompatibleProvider({
  endpoint: 'http://localhost:9', model: 'fixture', timeoutMs: 12, fetchImpl,
});
const work = provider.analyze({ snapshot: {}, localReport: { cells: [] } });
work.then(() => { status = 'resolved'; }, e => {
  status = 'rejected';
  outcome = String(e?.message ?? e);
});
await new Promise(resolve => realSetTimeout(resolve, 35));
const afterDeadline = { status, aborted: signal.aborted, aborts };
if (settleLate) settleLate();
await Promise.race([work.catch(() => {}), new Promise(resolve => realSetTimeout(resolve, 35))]);
await new Promise(resolve => realSetTimeout(resolve, 15));
console.log(JSON.stringify({ kind, status, outcome, afterDeadline, aborted: signal.aborted,
  timers, clears, aborts, fetchCalls, textAccesses, unhandled }));
`;
const kinds = {
  'then-getter-throws': ['hostile then getter', false],
  'then-double-resolve': ['AI endpoint failed with HTTP 429: first', false],
  'then-double-reject': ['first rejection', false],
  'ok-getter-throws': ['hostile ok getter', false],
  'status-getter-throws': ['hostile status getter', false],
  'text-access-aborts': ['AI endpoint failed with HTTP 503', false],
  'text-access-aborterror': ['AI endpoint failed with HTTP 503', false],
  'then-late-reject': ['AI endpoint timed out', true],
};
async function runChild(kind) {
  const child = spawn(process.execPath, ['--input-type=module', '--unhandled-rejections=warn', '-e', childSource], {
    cwd: process.cwd(),
    env: { ...process.env, DG_KIND: kind },
    stdio: ['ignore', 'pipe', 'pipe'],
  });
  let stdout = '', stderr = '';
  child.stdout.on('data', chunk => { stdout += chunk; });
  child.stderr.on('data', chunk => { stderr += chunk; });
  let watchdog;
  const exit = await Promise.race([
    new Promise(resolve => child.once('close', code => resolve({ code }))),
    new Promise(resolve => { watchdog = setTimeout(() => {
      child.kill('SIGKILL'); resolve({ watchdog: true });
    }, 1800); }),
  ]);
  clearTimeout(watchdog);
  assert.equal(exit.watchdog, undefined, kind + ': child watchdog');
  assert.equal(exit.code, 0, kind + ': ' + stderr);
  assert.equal(stderr.trim(), '', kind + ': stderr');
  return JSON.parse(stdout.trim());
}
for (const [kind, [expected, late]] of Object.entries(kinds)) {
  test('pinned fetch thenable/accessor: ' + kind, async () => {
    const result = await runChild(kind);
    assert.equal(result.status, 'rejected');
    assert.equal(result.outcome, expected);
    assert.equal(result.fetchCalls, 1);
    assert.deepEqual(result.unhandled, []);
    assert.equal(result.timers, 1);
    assert.equal(result.clears, 1);
    assert.equal(result.aborts, late ? 1 : 0);
    assert.equal(result.afterDeadline.status, late ? 'pending' : 'rejected');
    assert.equal(result.afterDeadline.aborted, late);
    assert.equal(result.aborted, late);
    if (kind.startsWith('text-access')) assert.equal(result.textAccesses, 1);
    console.log('fetch-thenable-A:', JSON.stringify(result));
  });
}
