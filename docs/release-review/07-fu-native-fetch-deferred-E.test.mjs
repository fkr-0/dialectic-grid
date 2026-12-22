import test from "node:test";
import assert from "node:assert/strict";
import { createServer } from "node:http";
import { once, getEventListeners } from "node:events";
import { setImmediate as immediate } from "node:timers/promises";
import { setTimeout as delay } from "node:timers/promises";
import { createOpenAICompatibleProvider } from "../../web/analysis.mjs";

const snapshot = {
  title: "deferred native fetch", rows: 1, columns: 1, revision: 1,
  cells: [{ thesis: "A thesis", antithesis: "A challenge", synthesis: "A synthesis" }],
};
const localReport = { summary: "offline", cells: [{ coordinate: "A1", strength: {}, structure: {}, fallacies: [] }] };
const reply = JSON.stringify({ choices: [{ message: { content: '{"summary":"native"}' } }] });

async function withServer(run) {
  const sockets = new Set();
  const server = createServer((req, res) => {
    req.resume();
    if (req.url === "/error/chat/completions") {
      res.writeHead(503, { "content-type": "text/plain" });
      res.end("offline simulated failure");
    } else {
      res.writeHead(200, { "content-type": "application/json" });
      res.end(reply);
    }
  });
  server.on("connection", socket => {
    sockets.add(socket);
    socket.on("close", () => sockets.delete(socket));
  });
  server.listen(0, "127.0.0.1");
  try {
    await once(server, "listening");
    await run("http://127.0.0.1:" + server.address().port);
  } finally {
    server.closeAllConnections?.();
    for (const socket of sockets) socket.destroy();
    await new Promise(resolve => server.close(resolve));
  }
}

function instrument(signal) {
  const originalAdd = signal.addEventListener.bind(signal);
  const originalRemove = signal.removeEventListener.bind(signal);
  const observed = new Set();
  let adds = 0;
  let removes = 0;
  signal.addEventListener = (type, listener, options) => {
    if (type === "abort") { adds++; observed.add(listener); }
    return originalAdd(type, listener, options);
  };
  signal.removeEventListener = (type, listener, options) => {
    if (type === "abort") { removes++; observed.delete(listener); }
    return originalRemove(type, listener, options);
  };
  const introspectionSupported = typeof getEventListeners === "function";
  function count(name) {
    let nativeCount = null;
    if (introspectionSupported) {
      try { nativeCount = getEventListeners(signal, "abort").length; }
      catch { nativeCount = null; }
    }
    return { at: name, adds, removes, wrapperActive: observed.size, nativeCount, aborted: signal.aborted };
  }
  return { count };
}

async function checkpoints(metrics) {
  const result = [metrics.count("settled")];
  await Promise.resolve();
  result.push(metrics.count("microtask"));
  await new Promise(resolve => process.nextTick(resolve));
  result.push(metrics.count("nextTick"));
  await immediate();
  result.push(metrics.count("immediate"));
  await delay(0);
  result.push(metrics.count("timer0"));
  await delay(25);
  result.push(metrics.count("timer25ms"));
  await delay(100);
  result.push(metrics.count("timer125ms"));
  if (typeof globalThis.gc === "function") {
    globalThis.gc();
    await immediate();
    result.push(metrics.count("postExplicitGC"));
  }
  return result;
}

for (const scenario of ["success", "http503"]) {
  test("real Node fetch deferred abort listeners: " + scenario, async t => {
    await withServer(async base => {
      let metrics;
      const provider = createOpenAICompatibleProvider({
        endpoint: base + (scenario === "success" ? "/ok" : "/error"),
        model: "offline",
        timeoutMs: 2000,
        fetchImpl: (url, init) => {
          assert.equal(init.signal instanceof AbortSignal, true);
          metrics = instrument(init.signal);
          return globalThis.fetch(url, init);
        },
      });
      const run = provider.analyze({ snapshot, localReport });
      if (scenario === "success") assert.deepEqual(await run, { summary: "native" });
      else await assert.rejects(run, /HTTP 503/);
      assert.ok(metrics, "native fetch received a signal");
      const observations = await checkpoints(metrics);
      for (const observation of observations) {
        assert.ok(observation.adds >= observation.removes);
        assert.ok(observation.wrapperActive >= 0);
        if (observation.nativeCount !== null) assert.ok(observation.nativeCount >= 0);
        assert.equal(observation.aborted, false);
      }
      assert.equal(observations[0].at, "settled");
      assert.equal(observations.at(-1).at, typeof globalThis.gc === "function" ? "postExplicitGC" : "timer125ms");
      t.diagnostic(JSON.stringify({
        scenario, node: process.version, gcExposed: typeof globalThis.gc === "function",
        strongSignalReferenceHeld: true, observations,
      }));
    });
  });
}
