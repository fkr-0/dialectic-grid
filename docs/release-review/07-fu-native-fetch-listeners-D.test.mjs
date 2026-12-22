import test from "node:test";
import assert from "node:assert/strict";
import { createServer } from "node:http";
import { once } from "node:events";
import { createOpenAICompatibleProvider } from "../../web/analysis.mjs";

const snapshot = { title: "native fetch", rows: 1, columns: 1, revision: 1,
  cells: [{ thesis: "A thesis", antithesis: "A challenge", synthesis: "A synthesis" }] };
const localReport = { summary: "offline", cells: [{ coordinate: "A1", strength: {}, structure: {}, fallacies: [] }] };
const reply = JSON.stringify({ choices: [{ message: { content: '{"summary":"native"}' } }] });

function track(signal) {
  const originalAdd = signal.addEventListener.bind(signal);
  const originalRemove = signal.removeEventListener.bind(signal);
  const active = new Set();
  const events = [];
  signal.addEventListener = (type, handler, options) => {
    if (type === "abort") {
      active.add(handler);
      events.push({ op: "add", stack: new Error().stack?.split("\n").slice(2, 6).join(" | ") ?? "" });
    }
    return originalAdd(type, handler, options);
  };
  signal.removeEventListener = (type, handler, options) => {
    if (type === "abort") {
      active.delete(handler);
      events.push({ op: "remove", stack: new Error().stack?.split("\n").slice(2, 6).join(" | ") ?? "" });
    }
    return originalRemove(type, handler, options);
  };
  return { active, events };
}

async function withServer(run) {
  const sockets = new Set();
  const server = createServer((req, res) => {
    req.resume();
    if (req.url?.startsWith("/slow/")) {
      res.writeHead(200, { "content-type": "application/json" });
      res.write(" ");
      // Never finish: exercise abort during native fetch response consumption.
    } else if (req.url?.startsWith("/error/")) {
      res.writeHead(503, { "content-type": "text/plain" });
      res.end("offline simulated failure");
    } else {
      res.writeHead(200, { "content-type": "application/json" });
      res.end(reply);
    }
  });
  server.on("connection", socket => { sockets.add(socket); socket.on("close", () => sockets.delete(socket)); });
  server.listen(0, "127.0.0.1");
  try {
    await once(server, "listening");
    return await run("http://127.0.0.1:" + server.address().port);
  } finally {
    server.closeAllConnections();
    for (const socket of sockets) socket.destroy();
    await new Promise(resolve => server.close(resolve));
  }
}

function provider(url, timeoutMs = 1000) {
  const observations = [];
  const instance = createOpenAICompatibleProvider({
    endpoint: url, model: "offline", timeoutMs,
    fetchImpl: (target, init) => {
      const metrics = track(init.signal);
      observations.push({ signal: init.signal, metrics });
      return globalThis.fetch(target, init);
    },
  });
  return { observations, analyze: () => instance.analyze({ snapshot, localReport }) };
}

function validate(observations) {
  assert.ok(observations.length > 0);
  for (const { signal, metrics } of observations) {
    assert.equal(signal instanceof AbortSignal, true);
    const additions = metrics.events.filter(x => x.op === "add");
    const removals = metrics.events.filter(x => x.op === "remove");
    // The application never calls addEventListener; all observed registrations
    // occur after entering native fetch and belong to transport machinery.
    assert.equal(additions.filter(x => /web\/analysis\.mjs/.test(x.stack)).length, 0);
    assert.ok(removals.length <= additions.length);
    assert.ok(metrics.active.size <= additions.length);
  }
}

test("native fetch success: record transport listeners, parse JSON", async t => {
  await withServer(async base => {
    const p = provider(base + "/ok");
    assert.deepEqual(await p.analyze(), { summary: "native" });
    validate(p.observations);
    t.diagnostic(JSON.stringify({ scenario: "success", metrics: p.observations.map(o => ({
      adds: o.metrics.events.filter(e => e.op === "add").length,
      removes: o.metrics.events.filter(e => e.op === "remove").length,
      active: o.metrics.active.size })) }));
  });
});

test("native fetch HTTP 503: diagnostic body and transport listeners", async t => {
  await withServer(async base => {
    const p = provider(base + "/error");
    await assert.rejects(p.analyze(), /HTTP 503/);
    validate(p.observations);
    t.diagnostic(JSON.stringify({ scenario: "http503", events: p.observations[0].metrics.events.length,
      active: p.observations[0].metrics.active.size }));
  });
});

test("native fetch abort during response body: bounded settlement", async t => {
  await withServer(async base => {
    const p = provider(base + "/slow", 75);
    await assert.rejects(p.analyze(), /timed out/, { message: "abort should settle native body read" });
    validate(p.observations);
    assert.equal(p.observations[0].signal.aborted, true);
    t.diagnostic(JSON.stringify({ scenario: "abort", events: p.observations[0].metrics.events.length,
      active: p.observations[0].metrics.active.size }));
  });
});

test("parallel native fetch requests isolate controllers and outcomes", async t => {
  await withServer(async base => {
    const p = provider(base + "/ok");
    const q = provider(base + "/error");
    const r = provider(base + "/slow", 75);
    const outcomes = await Promise.allSettled([p.analyze(), q.analyze(), r.analyze()]);
    assert.deepEqual(outcomes.map(x => x.status), ["fulfilled", "rejected", "rejected"]);
    assert.equal(new Set([p, q, r].map(x => x.observations[0].signal)).size, 3);
    for (const x of [p, q, r]) validate(x.observations);
    t.diagnostic(JSON.stringify({ scenario: "parallel", statuses: outcomes.map(x => x.status),
      active: [p, q, r].map(x => x.observations[0].metrics.active.size) }));
  });
});
