import test from 'node:test';
import assert from 'node:assert/strict';
import http from 'node:http';
import { once } from 'node:events';
import { performance } from 'node:perf_hooks';
import { createOpenAICompatibleProvider } from '../../web/analysis.mjs';

const input = { snapshot: { title: 'fixture', cells: [] }, localReport: { cells: [] } };
const sleep = ms => new Promise(resolve => setTimeout(resolve, ms));
async function measured(promise) {
  const start = performance.now();
  const result = await Promise.race([
    promise.then(value => ({ value }), error => ({ error })),
    sleep(1500).then(() => { throw Error('test watchdog'); })
  ]);
  return { ...result, elapsedMs: performance.now() - start };
}
async function serverFixture(handler, check) {
  const sockets = new Set();
  const server = http.createServer(handler);
  server.on('connection', socket => {
    sockets.add(socket);
    socket.on('close', () => sockets.delete(socket));
  });
  server.listen(0, '127.0.0.1');
  await once(server, 'listening');
  const url = 'http://127.0.0.1:' + server.address().port + '/v1/chat/completions';
  try { await check(url); }
  finally {
    server.closeAllConnections();
    for (const socket of sockets) socket.destroy();
    await new Promise(resolve => server.close(resolve));
  }
}
const run = (url, timeoutMs) => createOpenAICompatibleProvider({
  endpoint: url, model: 'fixture', timeoutMs
}).analyze(input);
function expectQuick(result) {
  assert.ok(result.elapsedMs < 1000, 'settlement ' + result.elapsedMs + 'ms');
}
function report(name, properties) {
  console.log('MEASURE', name, JSON.stringify(properties));
}

test('provider: abort before HTTP headers settles as timeout and closes request', async () => {
  let closed = false;
  await serverFixture(req => req.on('close', () => { closed = true; }), async url => {
    const result = await measured(run(url, 65));
    assert.match(result.error?.message ?? '', /AI endpoint timed out/);
    expectQuick(result);
    await sleep(40);
    assert.equal(closed, true);
    report('preheaders', { elapsedMs: result.elapsedMs, bytes: 0, closed });
  });
});

test('provider: 503 headers without body timeout settles as HTTP 503', async () => {
  let closed = false;
  await serverFixture((req, res) => {
    res.writeHead(503); res.flushHeaders();
    res.on('close', () => { closed = true; });
  }, async url => {
    const result = await measured(run(url, 65));
    assert.equal(result.error?.message, 'AI endpoint failed with HTTP 503');
    expectQuick(result);
    await sleep(40);
    assert.equal(closed, true);
    report('header-only', { elapsedMs: result.elapsedMs, bytes: 0, closed });
  });
});

test('provider: partially chunked 503 body abort settles without exposing partial detail', async () => {
  let closed = false;
  await serverFixture((req, res) => {
    res.writeHead(503); res.write('partial-');
    res.on('close', () => { closed = true; });
  }, async url => {
    const result = await measured(run(url, 65));
    assert.equal(result.error?.message, 'AI endpoint failed with HTTP 503');
    expectQuick(result);
    await sleep(40);
    assert.equal(closed, true);
    report('partial', { elapsedMs: result.elapsedMs, bytesWritten: 8, closed });
  });
});

test('provider: complete delayed chunked 503 detail is included', async () => {
  await serverFixture((req, res) => {
    res.writeHead(503); res.write('detail-a ');
    setTimeout(() => res.end('detail-b'), 15);
  }, async url => {
    const result = await measured(run(url, 500));
    assert.equal(result.error?.message, 'AI endpoint failed with HTTP 503: detail-a detail-b');
    expectQuick(result);
    report('complete', { elapsedMs: result.elapsedMs, bytes: 17 });
  });
});

test('provider: abrupt socket close during 503 text read preserves HTTP status', async () => {
  await serverFixture((req, res) => {
    res.writeHead(503); res.write('half');
    setTimeout(() => res.socket?.destroy(), 15);
  }, async url => {
    const result = await measured(run(url, 500));
    assert.equal(result.error?.message, 'AI endpoint failed with HTTP 503');
    expectQuick(result);
    report('abrupt', { elapsedMs: result.elapsedMs, bytesWritten: 4 });
  });
});

test('control native fetch: abort after headers rejects body read and closes socket', async () => {
  let closed = false;
  await serverFixture((req, res) => {
    res.writeHead(503); res.write('first');
    res.on('close', () => { closed = true; });
  }, async url => {
    const controller = new AbortController();
    const response = await fetch(url, { signal: controller.signal });
    assert.equal(response.status, 503);
    assert.equal(response.bodyUsed, false);
    const pending = measured(response.text());
    await sleep(15);
    controller.abort();
    const result = await pending;
    assert.equal(result.error?.name, 'AbortError');
    assert.equal(response.bodyUsed, true);
    await sleep(40);
    assert.equal(closed, true);
    report('control-abort', { elapsedMs: result.elapsedMs, bytesWritten: 5, bodyUsed: response.bodyUsed, closed });
  });
});

test('control native fetch: delayed body completes and bodyUsed transitions', async () => {
  await serverFixture((req, res) => {
    res.writeHead(503); res.write('first');
    setTimeout(() => res.end('second'), 15);
  }, async url => {
    const response = await fetch(url);
    assert.equal(response.bodyUsed, false);
    const result = await measured(response.text());
    assert.equal(result.value, 'firstsecond');
    assert.equal(response.bodyUsed, true);
    report('control-complete', { elapsedMs: result.elapsedMs, bytesRead: Buffer.byteLength(result.value), bodyUsed: true });
  });
});
