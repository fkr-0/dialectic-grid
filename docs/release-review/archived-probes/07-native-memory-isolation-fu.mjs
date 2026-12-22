import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import v8 from 'node:v8';
import { createOpenAICompatibleProvider } from '../web/analysis.mjs';

const MiB = 1024 * 1024;
const cases = [1, 16].flatMap(mib => [200, 503].map(status => ({ mib, status })));
const snapshot = { title: 'isolation', rows: 1, columns: 1, revision: 0,
  cells: [{ thesis: '', antithesis: '', synthesis: '' }] };
const localReport = { cells: [], summary: '', totals: {} };
const valid = JSON.stringify({ choices: [{ message: { content: '{"ok":true}' } }] });
const fields = ['rss', 'external', 'heapUsed', 'arrayBuffers', 'heapTotal',
  'v8UsedHeapSize', 'v8TotalHeapSize', 'v8HeapSizeLimit'];
function measure() {
  const m = process.memoryUsage();
  const h = v8.getHeapStatistics();
  return { rss: m.rss, external: m.external, heapUsed: m.heapUsed,
    arrayBuffers: m.arrayBuffers, heapTotal: m.heapTotal,
    v8UsedHeapSize: h.used_heap_size, v8TotalHeapSize: h.total_heap_size,
    v8HeapSizeLimit: h.heap_size_limit };
}
function maxima(samples) {
  return Object.fromEntries(fields.map(field =>
    [field, Math.max(...samples.map(s => s.memory[field]))]));
}
async function child(mib, status) {
  assert.ok(global.gc, 'requires --expose-gc');
  global.gc();
  const started = process.hrtime.bigint();
  const samples = [];
  const sample = stage => samples.push({
    stage, elapsedMs: Number(process.hrtime.bigint() - started) / 1e6,
    memory: measure(),
  });
  sample('baseline');
  // Sample during allocation and consumption; timer sampling is observational,
  // not a guarantee of catching allocator spikes between event-loop turns.
  const timer = setInterval(() => sample('interval'), 5);
  let body = (status === 200 ? valid : 'unavailable');
  const size = mib * MiB;
  assert.ok(Buffer.byteLength(body) < size);
  body += ' '.repeat(size - Buffer.byteLength(body));
  let encoded = new TextEncoder().encode(body);
  sample('encoded');
  let pulls = 0, cancels = 0, emittedBytes = 0, empties = 0, sent = false;
  const stream = new ReadableStream({
    pull(controller) {
      pulls++;
      if (empties++ < 32) { controller.enqueue(new Uint8Array(0)); return; }
      if (!sent) {
        sent = true;
        emittedBytes += encoded.byteLength;
        controller.enqueue(encoded);
        return;
      }
      controller.close();
    },
    cancel() { cancels++; },
  });
  let response = new Response(stream, { status, headers: { 'content-type': 'application/json' } });
  const provider = createOpenAICompatibleProvider({
    endpoint: 'https://offline.invalid', model: 'fake',
    fetchImpl: async () => response, timeoutMs: 2000,
  });
  let value = null, error = null;
  try { value = await provider.analyze({ snapshot, localReport }); }
  catch (e) { error = e.message; }
  sample('afterRead');
  clearInterval(timer);
  assert.equal(emittedBytes, size);
  assert.equal(pulls, 34);
  assert.equal(cancels, 0);
  if (status === 200) {
    assert.equal(error, null);
    assert.deepEqual(value, { ok: true });
  } else {
    assert.equal(value, null);
    assert.match(error, /HTTP 503: unavailable/);
  }
  // Only local references are released. Closures/undici may retain allocations.
  body = null;
  encoded = null;
  response = null;
  value = null;
  global.gc();
  sample('afterGC');
  const report = { case: 'native ' + status + ' ' + mib + 'MiB',
    status, requestedFixtureBytes: size, bytesEnqueuedNotWireBytes: emittedBytes,
    pulls, cancels, gcExposed: true, sampleIntervalRequestedMs: 5,
    sampleCount: samples.length, baseline: samples[0].memory,
    maxObserved: maxima(samples), afterRead: samples.find(s => s.stage === 'afterRead').memory,
    afterGC: samples.at(-1).memory,
    stages: samples.map(s => ({ stage: s.stage, elapsedMs: Math.round(s.elapsedMs * 1000) / 1000 })) };
  console.log(JSON.stringify(report));
}
if (process.argv[2] === '--child') {
  const mib = Number(process.argv[3]);
  const status = Number(process.argv[4]);
  assert.ok([1, 16].includes(mib) && [200, 503].includes(status));
  await child(mib, status);
} else {
  const executable = fileURLToPath(import.meta.url);
  const results = [];
  for (const { mib, status } of cases) {
    const run = spawnSync(process.execPath, ['--expose-gc', executable,
      '--child', String(mib), String(status)], {
      encoding: 'utf8', timeout: 30000, maxBuffer: 1024 * 1024,
    });
    assert.equal(run.error, undefined, String(run.error));
    assert.equal(run.status, 0, 'child ' + status + '/' + mib + 'MiB: ' + run.stderr);
    assert.equal(run.signal, null);
    const lines = run.stdout.trim().split('\n');
    assert.equal(lines.length, 1, 'unexpected child stdout: ' + run.stdout);
    const report = JSON.parse(lines[0]);
    assert.equal(report.bytesEnqueuedNotWireBytes, mib * MiB);
    assert.equal(report.status, status);
    assert.equal(report.sampleCount >= 3, true);
    results.push({ ...report, childExitCode: run.status, childSignal: run.signal });
  }
  console.log(JSON.stringify({
    node: process.version, isolatedChildProcesses: results.length,
    note: 'Sampled process memory, not exact peak, transfer bytes, or wire bytes.',
    results,
  }, null, 2));
}
