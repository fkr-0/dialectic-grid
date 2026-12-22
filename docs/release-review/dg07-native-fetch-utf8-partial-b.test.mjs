import test from 'node:test';
import assert from 'node:assert/strict';
import http from 'node:http';
import { once } from 'node:events';
import { performance } from 'node:perf_hooks';
import { createOpenAICompatibleProvider } from '../../web/analysis.mjs';

const input = { snapshot: { title: 'utf8 fixture', cells: [] }, localReport: { cells: [] } };
const pause = ms => new Promise(resolve => setTimeout(resolve, ms));
const enc = hex => Buffer.from(hex.replaceAll(' ', ''), 'hex');
const fixtures = [
  { name: 'split-valid', chunks: [enc('41 e2'), enc('82'), enc('ac 42')], finish: 'end', expected: 'A€B', bytes: 5 },
  { name: 'incomplete-eof', chunks: [enc('41 e2 82')], finish: 'end', expected: 'A�', bytes: 3 },
  { name: 'malformed-continuation', chunks: [enc('41 e2 28'), enc('a1 42')], finish: 'end', expected: 'A�(�B', bytes: 5 },
  { name: 'abort-after-prefix', chunks: [enc('41 e2')], finish: 'hold', expected: null, bytes: 2 },
  { name: 'abort-after-complete-codepoint', chunks: [enc('41 e2 82 ac')], finish: 'hold', expected: null, bytes: 4 },
  { name: 'destroy-after-lead', chunks: [enc('41 e2')], finish: 'destroy', expected: null, bytes: 2 },
];

async function withServer(fixture, callback) {
  const observations = [];
  const sockets = new Set();
  const server = http.createServer((request, response) => {
    const record = { emitted: 0, closed: false, ended: false };
    observations.push(record);
    response.on('close', () => { record.closed = true; });
    response.writeHead(503, { 'content-type': 'text/plain; charset=utf-8' });
    response.flushHeaders();
    void (async () => {
      for (const chunk of fixture.chunks) {
        if (record.closed) return;
        response.write(chunk);
        record.emitted += chunk.length; // bytes queued by server, not acknowledged by peer
        await pause(12);
      }
      if (record.closed) return;
      if (fixture.finish === 'end') {
        record.ended = true;
        response.end();
      } else if (fixture.finish === 'destroy') {
        response.socket?.destroy();
      }
    })();
  });
  server.on('connection', socket => {
    sockets.add(socket);
    socket.on('close', () => sockets.delete(socket));
  });
  server.listen(0, '127.0.0.1');
  await once(server, 'listening');
  try {
    await callback('http://127.0.0.1:' + server.address().port + '/v1/chat/completions', observations);
  } finally {
    server.closeAllConnections();
    for (const socket of sockets) socket.destroy();
    await new Promise(resolve => server.close(resolve));
  }
}

async function settled(promise) {
  const start = performance.now();
  let watchdog;
  try {
    const result = await Promise.race([
      promise.then(value => ({ value }), error => ({ error })),
      new Promise((_, reject) => { watchdog = setTimeout(() => reject(Error('watchdog')), 1500); })
    ]);
    return { ...result, elapsedMs: Math.round((performance.now() - start) * 10) / 10 };
  } finally { clearTimeout(watchdog); }
}

async function nativeControl(url, fixture) {
  const controller = new AbortController();
  const response = await fetch(url, { method: 'POST', signal: controller.signal, body: '{}' });
  assert.equal(response.status, 503);
  const reader = response.body.getReader();
  let bytesConsumed = 0;
  let text = '';
  const decoder = new TextDecoder('utf-8');
  let readError = null;
  const start = performance.now();
  try {
    for (;;) {
      const { value, done } = await reader.read();
      if (done) break;
      bytesConsumed += value.byteLength;
      text += decoder.decode(value, { stream: true });
      if (fixture.finish === 'hold' && bytesConsumed >= fixture.bytes) {
        controller.abort();
        await assert.rejects(reader.read(), error => error.name === 'AbortError');
        readError = 'AbortError';
        break;
      }
    }
    if (!readError) text += decoder.decode();
  } catch (error) {
    readError = error.name;
  }
  return { bytesConsumed, text, readError, elapsedMs: Math.round((performance.now() - start) * 10) / 10, bodyUsed: response.bodyUsed };
}

for (const fixture of fixtures) {
  test('native UTF-8 HTTP 503: ' + fixture.name, async () => {
    await withServer(fixture, async (url, records) => {
      const timeoutMs = fixture.finish === 'hold' ? 75 : 500;
      const provider = await settled(createOpenAICompatibleProvider({
        endpoint: url, model: 'fixture', timeoutMs
      }).analyze(input));
      assert.ok(provider.elapsedMs < 1000);
      const expectedMessage = 'AI endpoint failed with HTTP 503' + (fixture.expected === null ? '' : ': ' + fixture.expected);
      assert.equal(provider.error?.message, expectedMessage);
      const control = await settled(nativeControl(url, fixture));
      assert.ifError(control.error);
      assert.equal(control.value.bytesConsumed, fixture.bytes);
      assert.equal(control.value.bodyUsed, true);
      if (fixture.expected === null) {
        assert.equal(control.value.readError, fixture.finish === 'hold' ? 'AbortError' : 'TypeError');
      } else {
        assert.equal(control.value.readError, null);
        assert.equal(control.value.text, fixture.expected);
      }
      await pause(35);
      assert.equal(records.length, 2);
      for (const record of records) {
        assert.equal(record.emitted, fixture.bytes);
        assert.equal(record.closed, true);
      }
      if (fixture.finish === 'end') assert.ok(records.every(record => record.ended));
      else assert.ok(records.every(record => !record.ended));
      console.log('MEASURE', JSON.stringify({
        case: fixture.name, emittedProvider: records[0].emitted,
        emittedControl: records[1].emitted, consumedControl: control.value.bytesConsumed,
        decodedControl: control.value.text, controlError: control.value.readError,
        providerError: provider.error.message, providerMs: provider.elapsedMs,
        controlMs: control.value.elapsedMs,
        providerClosed: records[0].closed, controlClosed: records[1].closed
      }));
    });
  });
}
