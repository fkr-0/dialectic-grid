import test from 'node:test';
import assert from 'node:assert/strict';
import { createServer } from 'node:http';
import { once, getEventListeners } from 'node:events';
import { setImmediate as immediate, setTimeout as delay } from 'node:timers/promises';
import { performance } from 'node:perf_hooks';
import { createOpenAICompatibleProvider } from '../../web/analysis.mjs';

const snapshot = { title: 'preheaders B', rows: 1, columns: 1, revision: 1, cells: [{ thesis: 'a', antithesis: 'b', synthesis: 'c' }] };
const localReport = { summary: 'offline', cells: [] };

async function fixture(scenario, run) {
  const sockets = new Set(), events = [];
  const server = createServer((req, res) => {
    events.push('request');
    req.on('close', () => events.push('request-close'));
    res.on('close', () => events.push('response-close'));
    req.resume();
    if (scenario === 'disconnect') setTimeout(() => req.socket.destroy(), 20);
    // Never write status or headers.
  });
  server.on('connection', socket => {
    sockets.add(socket); events.push('socket-open');
    socket.on('close', () => { sockets.delete(socket); events.push('socket-close'); });
  });
  server.listen(0, '127.0.0.1');
  await once(server, 'listening');
  try { await run('http://127.0.0.1:' + server.address().port, events, sockets); }
  finally {
    server.closeAllConnections();
    for (const socket of sockets) socket.destroy();
    await new Promise(resolve => server.close(resolve));
    assert.equal(sockets.size, 0);
  }
}

function instrument(signal) {
  const add = signal.addEventListener.bind(signal), remove = signal.removeEventListener.bind(signal);
  const registered = new Set();
  let additions = 0, removals = 0;
  signal.addEventListener = (name, listener, options) => {
    if (name === 'abort') { additions++; registered.add(listener); }
    return add(name, listener, options);
  };
  signal.removeEventListener = (name, listener, options) => {
    if (name === 'abort') { removals++; registered.delete(listener); }
    return remove(name, listener, options);
  };
  return label => ({ label, at: new Date().toISOString(), additions, removals,
    wrapperActive: registered.size, nativeActive: getEventListeners(signal, 'abort').length, aborted: signal.aborted });
}
async function stages(sample) {
  const rows = [sample('settlement')];
  await Promise.resolve(); rows.push(sample('microtask'));
  await new Promise(resolve => process.nextTick(resolve)); rows.push(sample('nextTick'));
  await immediate(); rows.push(sample('immediate'));
  await delay(0); rows.push(sample('timer0'));
  await delay(25); rows.push(sample('timer25'));
  await delay(100); rows.push(sample('timer125'));
  return rows;
}

for (const scenario of ['timeout', 'disconnect']) {
  test('native pre-header fetch: ' + scenario, async t => {
    await fixture(scenario, async (endpoint, events, sockets) => {
      const unhandled = [], onUnhandled = error => unhandled.push(String(error));
      process.on('unhandledRejection', onUnhandled);
      try {
        let sample, fetchOutcome = 'pending';
        const provider = createOpenAICompatibleProvider({
          endpoint, model: 'offline', timeoutMs: scenario === 'timeout' ? 100 : 1500,
          fetchImpl(url, init) {
            sample = instrument(init.signal);
            return globalThis.fetch(url, init).then(
              response => { fetchOutcome = 'fulfilled'; return response; },
              error => { fetchOutcome = error.name + ': ' + error.message; throw error; });
          },
        });
        const start = performance.now();
        const error = await provider.analyze({ snapshot, localReport }).then(
          () => { throw new Error('unexpected success'); }, reason => reason);
        const elapsedMs = performance.now() - start;
        assert.ok(elapsedMs < 1200, 'bounded settlement: ' + elapsedMs);
        assert.ok(sample);
        if (scenario === 'timeout') {
          assert.match(error.message, /AI endpoint timed out/);
          assert.match(fetchOutcome, /^AbortError:/);
        } else {
          assert.match(error.message, /fetch failed|socket|terminated/i);
          assert.match(fetchOutcome, /^TypeError:/);
        }
        const rows = await stages(sample);
        for (const row of rows) {
          assert.ok(row.additions >= row.removals);
          assert.ok(row.wrapperActive >= 0 && row.nativeActive >= 0);
          assert.equal(row.aborted, scenario === 'timeout');
        }
        assert.equal(events.filter(x => x === 'request').length, 1);
        assert.equal(events.filter(x => x === 'request-close').length, 1);
        assert.equal(events.filter(x => x === 'socket-close').length, 1);
        assert.equal(sockets.size, 0);
        assert.deepEqual(unhandled, []);
        t.diagnostic(JSON.stringify({ scenario, node: process.version, timestamp: new Date().toISOString(),
          elapsedMs: Math.round(elapsedMs), providerError: error.message, fetchOutcome,
          socketEvents: events, openSockets: sockets.size, unhandled, rows }));
      } finally { process.removeListener('unhandledRejection', onUnhandled); }
    });
  });
}
