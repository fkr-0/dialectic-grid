import assert from 'node:assert/strict';
import { createOpenAICompatibleProvider } from '../../web/analysis.mjs';

const originalSet = globalThis.setTimeout;
const originalClear = globalThis.clearTimeout;
const args = { snapshot: { title: 'Fake', rows: 1, columns: 1, cells: [] }, localReport: { summary: 'fake', totals: {}, cells: [] } };
const observations = [];

async function scenario(phase, delta, abortAware) {
  let now = 0, nextId = 0, signal;
  const jobs = [];
  globalThis.setTimeout = (fn, ms) => { const id = ++nextId; jobs.push({ id, at: now + ms, fn }); return id; };
  globalThis.clearTimeout = id => { const job = jobs.find(j => j.id === id); if (job) job.cleared = true; };
  const delayed = (makeValue, activeSignal) => new Promise((resolve, reject) => {
    jobs.push({ id: ++nextId, at: 10 + delta, fn: () => resolve(makeValue()) });
    if (abortAware) activeSignal.addEventListener('abort', () => reject(Object.assign(new Error('aborted'), { name: 'AbortError' })), { once: true });
  });
  const fetchImpl = (_url, opts) => {
    signal = opts.signal;
    const response = () => ({ ok: false, status: 500, text: () => phase === 'text' ? delayed(() => 'private', signal) : Promise.resolve('private') });
    return phase === 'fetch' ? delayed(response, signal) : Promise.resolve(response());
  };
  const provider = createOpenAICompatibleProvider({ endpoint: 'https://example.invalid', model: 'fixture', timeoutMs: 10, fetchImpl });
  const outcome = provider.analyze(args).then(() => 'success', error => error.message);
  await Promise.resolve(); await Promise.resolve();
  // At equal virtual timestamps, explicitly settle the transport first.
  while (jobs.some(j => !j.done && !j.cleared)) {
    const job = jobs.filter(j => !j.done && !j.cleared).sort((a, b) => a.at - b.at || (a.at === 10 ? b.id - a.id : a.id - b.id))[0];
    now = job.at; job.done = true; job.fn();
    for (let i = 0; i < 5; i++) await Promise.resolve();
  }
  const message = await outcome;
  observations.push({ phase, delta, abortAware, aborted: signal.aborted, message });
  assert.match(message, delta <= 0 || !abortAware || phase === 'text' ? /HTTP 500/ : /timed out/);
}

try {
  for (const phase of ['fetch', 'text']) for (const delta of [-1, 0, 1]) for (const abortAware of [false, true]) await scenario(phase, delta, abortAware);
  console.log(JSON.stringify({ passed: observations.length, observations }, null, 2));
} finally {
  globalThis.setTimeout = originalSet;
  globalThis.clearTimeout = originalClear;
}
