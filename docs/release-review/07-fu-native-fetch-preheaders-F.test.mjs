import test from "node:test";
import assert from "node:assert/strict";
import { createServer } from "node:http";
import { once } from "node:events";
import { performance } from "node:perf_hooks";
import { createOpenAICompatibleProvider } from "../../web/analysis.mjs";

const snapshot = { title: "preheaders", rows: 1, columns: 1, revision: 1,
  cells: [{ thesis: "a", antithesis: "b", synthesis: "c" }] };
const localReport = { summary: "offline", cells: [] };
const pause = ms => new Promise(resolve => setTimeout(resolve, ms));

async function fixture(kind, run) {
  const events = [];
  const sockets = new Set();
  const server = createServer((req, res) => {
    events.push("request");
    req.on("close", () => events.push("request-close"));
    res.on("close", () => events.push("response-close"));
    req.resume();
    if (kind === "disconnect") {
      // Close the TCP connection without ever writing an HTTP status line.
      setTimeout(() => req.socket.destroy(), 15);
    }
    // "silent" intentionally leaves both status and headers unwritten.
  });
  server.on("connection", socket => {
    sockets.add(socket);
    events.push("socket-open");
    socket.on("close", hadError => {
      events.push(hadError ? "socket-close-error" : "socket-close");
      sockets.delete(socket);
    });
  });
  server.listen(0, "127.0.0.1");
  await once(server, "listening");
  try {
    return await run("http://127.0.0.1:" + server.address().port, events);
  } finally {
    server.closeAllConnections();
    for (const socket of sockets) socket.destroy();
    await new Promise(resolve => server.close(resolve));
    assert.equal(sockets.size, 0, "all server sockets must close");
  }
}

function instrument(base, timeoutMs) {
  const observations = [];
  const instance = createOpenAICompatibleProvider({
    endpoint: base, model: "offline", timeoutMs,
    fetchImpl: (url, init) => {
      const signal = init.signal;
      const events = [];
      const active = new Set();
      const add = signal.addEventListener.bind(signal);
      const remove = signal.removeEventListener.bind(signal);
      signal.addEventListener = (type, listener, opts) => {
        if (type === "abort") { events.push("add"); active.add(listener); }
        return add(type, listener, opts);
      };
      signal.removeEventListener = (type, listener, opts) => {
        if (type === "abort") { events.push("remove"); active.delete(listener); }
        return remove(type, listener, opts);
      };
      signal.addEventListener("abort", () => events.push("abort-event"), { once: true });
      const record = { signal, events, active, settled: false, fetchOutcome: null };
      observations.push(record);
      const pending = globalThis.fetch(url, init);
      return pending.then(
        value => { record.fetchOutcome = "fulfilled"; record.settled = true; return value; },
        error => { record.fetchOutcome = "rejected:" + error.name; record.settled = true; throw error; },
      );
    },
  });
  return { observations, analyze: () => instance.analyze({ snapshot, localReport }) };
}

function inspect(record, events) {
  const additions = record.events.filter(x => x === "add").length;
  const removals = record.events.filter(x => x === "remove").length;
  assert.ok(additions >= 1, "real fetch should register at least one visible listener on this Node runtime");
  assert.ok(removals <= additions);
  assert.equal(record.settled, true);
  assert.equal(events.filter(x => x === "request").length, 1);
  assert.equal(events.filter(x => x === "request-close").length, 1);
  assert.equal(events.filter(x => x.startsWith("socket-close")).length, 1);
  return { adds: additions, removes: removals, active: record.active.size,
    fetchOutcome: record.fetchOutcome, signalAborted: record.signal.aborted,
    requestClose: 1, socketClose: 1 };
}

test("no headers: provider timer aborts native fetch and closes request", async t => {
  await fixture("silent", async (base, events) => {
    const p = instrument(base, 90);
    const start = performance.now();
    await assert.rejects(p.analyze(), /AI endpoint timed out/);
    const elapsedMs = performance.now() - start;
    assert.ok(elapsedMs >= 50 && elapsedMs < 2000, "timeout settlement must be bounded");
    await pause(40);
    const record = p.observations[0];
    assert.equal(record.signal.aborted, true);
    assert.equal(record.events.filter(x => x === "abort-event").length, 1);
    assert.match(record.fetchOutcome, /^rejected:AbortError$/);
    t.diagnostic(JSON.stringify({ scenario: "silent-timeout", elapsedMs: Math.round(elapsedMs), ...inspect(record, events) }));
  });
});

test("server disconnect before status: fetch rejects without aborting signal", async t => {
  await fixture("disconnect", async (base, events) => {
    const p = instrument(base, 1500);
    const start = performance.now();
    await assert.rejects(p.analyze(), /fetch failed|terminated|socket/i);
    const elapsedMs = performance.now() - start;
    assert.ok(elapsedMs < 1200, "server disconnect must settle before provider timer");
    await pause(40);
    const record = p.observations[0];
    assert.equal(record.signal.aborted, false);
    assert.equal(record.events.filter(x => x === "abort-event").length, 0);
    assert.match(record.fetchOutcome, /^rejected:TypeError$/);
    t.diagnostic(JSON.stringify({ scenario: "server-disconnect", elapsedMs: Math.round(elapsedMs), ...inspect(record, events) }));
  });
});

test("explicit client abort before headers: native fetch rejects and closes socket", async t => {
  await fixture("silent", async (base, events) => {
    const controller = new AbortController();
    const observed = { signal: controller.signal, events: [], active: new Set(),
      settled: false, fetchOutcome: null };
    const add = controller.signal.addEventListener.bind(controller.signal);
    const remove = controller.signal.removeEventListener.bind(controller.signal);
    controller.signal.addEventListener = (type, listener, options) => {
      if (type === "abort") { observed.events.push("add"); observed.active.add(listener); }
      return add(type, listener, options);
    };
    controller.signal.removeEventListener = (type, listener, options) => {
      if (type === "abort") { observed.events.push("remove"); observed.active.delete(listener); }
      return remove(type, listener, options);
    };
    controller.signal.addEventListener("abort", () => observed.events.push("abort-event"), { once: true });
    const start = performance.now();
    const pending = globalThis.fetch(base + "/silent", { method: "POST", signal: controller.signal })
      .then(value => {
        observed.settled = true;
        observed.fetchOutcome = "fulfilled";
        return value;
      }, error => {
        observed.settled = true;
        observed.fetchOutcome = "rejected:" + error.name;
        throw error;
      });
    setTimeout(() => controller.abort(), 80);
    await assert.rejects(pending, { name: "AbortError" });
    const elapsedMs = performance.now() - start;
    assert.ok(elapsedMs >= 40 && elapsedMs < 2000);
    await pause(40);
    assert.equal(observed.signal.aborted, true);
    assert.equal(observed.events.filter(x => x === "abort-event").length, 1);
    t.diagnostic(JSON.stringify({ scenario: "explicit-client-abort", elapsedMs: Math.round(elapsedMs), ...inspect(observed, events) }));
  });
});
