import test from "node:test";
import assert from "node:assert/strict";
import { createServer } from "node:http";
import { once } from "node:events";
import { setTimeout as delay } from "node:timers/promises";
import { createOpenAICompatibleProvider } from "../../web/analysis.mjs";

const snapshot = { title: "keepalive", rows: 1, columns: 1, revision: 1,
  cells: [{ thesis: "A", antithesis: "B", synthesis: "C" }] };
const localReport = { summary: "offline", cells: [] };
const success = JSON.stringify({ choices: [{ message: { content: '{"summary":"native"}' } }] });

function observeSignal(signal) {
  const originalAdd = signal.addEventListener.bind(signal);
  const originalRemove = signal.removeEventListener.bind(signal);
  const active = new Set();
  const events = [];
  signal.addEventListener = (type, handler, options) => {
    if (type === "abort") {
      active.add(handler);
      events.push({ op: "add", handler, stack: new Error().stack ?? "" });
    }
    return originalAdd(type, handler, options);
  };
  signal.removeEventListener = (type, handler, options) => {
    if (type === "abort") {
      active.delete(handler);
      events.push({ op: "remove", handler, stack: new Error().stack ?? "" });
    }
    return originalRemove(type, handler, options);
  };
  return { active, events };
}

async function loopback(run) {
  const sockets = new Map();
  const requests = [];
  let nextSocket = 0;
  const server = createServer((req, res) => {
    const socket = sockets.get(req.socket);
    const tag = new URL(req.url, "http://localhost").pathname.split("/")[1];
    requests.push({ tag, socket: socket.id, ordinal: requests.length + 1 });
    req.resume();
    if (tag.startsWith("slow")) {
      res.writeHead(200, { "content-type": "application/json" });
      res.write(" ");
    } else if (tag.startsWith("fail")) {
      res.writeHead(503, { "content-type": "text/plain" });
      res.end("offline");
    } else {
      res.writeHead(200, { "content-type": "application/json" });
      res.end(success);
    }
  });
  server.on("connection", socket => {
    sockets.set(socket, { id: ++nextSocket, closed: false });
    socket.on("close", () => { sockets.get(socket).closed = true; });
  });
  server.listen(0, "127.0.0.1");
  try {
    await once(server, "listening");
    const base = "http://127.0.0.1:" + server.address().port;
    return await run(base, requests, sockets);
  } finally {
    server.closeAllConnections();
    for (const socket of sockets.keys()) socket.destroy();
    await new Promise(resolve => server.close(resolve));
  }
}

function request(base, tag, timeoutMs = 1500) {
  const signals = [];
  const provider = createOpenAICompatibleProvider({
    endpoint: base + "/" + tag,
    model: "offline",
    timeoutMs,
    fetchImpl: (url, init) => {
      signals.push({ signal: init.signal, metric: observeSignal(init.signal) });
      return globalThis.fetch(url, init);
    },
  });
  return { tag, signals, run: () => provider.analyze({ snapshot, localReport }) };
}

function signalRows(items) {
  return items.map(({ tag, signals }) => {
    assert.equal(signals.length, 1, "one fetch signal per request");
    const { signal, metric } = signals[0];
    const adds = metric.events.filter(event => event.op === "add");
    const removes = metric.events.filter(event => event.op === "remove");
    assert.ok(removes.length <= adds.length);
    // The full stack includes analysis.mjs as an ancestor of fetchImpl;
    // attribute registration to its immediate caller, not any ancestor.
    assert.equal(adds.some(event => /at .*web\/analysis\.mjs/.test(
      event.stack.split("\n")[2] ?? "")), false);
    return { tag, aborted: signal.aborted, add: adds.length,
      remove: removes.length, active: metric.active.size };
  });
}

function socketRows(requests, sockets) {
  const uses = new Map();
  for (const { socket, tag } of requests) {
    if (!uses.has(socket)) uses.set(socket, []);
    uses.get(socket).push(tag);
  }
  return [...uses].map(([id, tags]) => ({
    id, tags, closed: [...sockets.values()].find(value => value.id === id)?.closed,
  }));
}

test("sequential success/failure requests: distinguish socket reuse and signal state", async t => {
  await loopback(async (base, requests, sockets) => {
    const items = ["ok1", "ok2", "fail3", "ok4", "fail5"].map(tag => request(base, tag));
    const outcomes = [];
    for (const item of items) {
      try {
        outcomes.push((await item.run()).summary);
      } catch (error) {
        assert.match(error.message, /HTTP 503/);
        outcomes.push("HTTP 503");
      }
    }
    assert.deepEqual(outcomes, ["native", "native", "HTTP 503", "native", "HTTP 503"]);
    assert.deepEqual(requests.map(value => value.tag), items.map(value => value.tag));
    const immediate = signalRows(items);
    await delay(30);
    const delayed = signalRows(items);
    const socketMatrix = socketRows(requests, sockets);
    assert.equal(socketMatrix.flatMap(row => row.tags).length, items.length);
    t.diagnostic(JSON.stringify({ phase: "sequential", node: process.version,
      outcomes, immediate, delayed, sockets: socketMatrix,
      reused: socketMatrix.some(row => row.tags.length > 1) }));
  });
});

test("parallel mixed success/HTTP 503/abort: unique signals and socket attribution", async t => {
  await loopback(async (base, requests, sockets) => {
    const items = [request(base, "okA"), request(base, "failB"), request(base, "slowC", 80),
      request(base, "okD"), request(base, "failE")];
    const outcomes = await Promise.allSettled(items.map(item => item.run()));
    assert.deepEqual(outcomes.map(item => item.status),
      ["fulfilled", "rejected", "rejected", "fulfilled", "rejected"]);
    assert.match(outcomes[2].reason.message, /timed out/);
    assert.equal(new Set(items.map(item => item.signals[0].signal)).size, items.length);
    const immediate = signalRows(items);
    await delay(30);
    const delayed = signalRows(items);
    assert.equal(requests.length, items.length);
    t.diagnostic(JSON.stringify({ phase: "parallel", node: process.version,
      outcomes: outcomes.map(item => item.status), immediate, delayed,
      sockets: socketRows(requests, sockets) }));
  });
});

test("sequential post-abort success: no inference from retained keep-alive connections", async t => {
  await loopback(async (base, requests, sockets) => {
    const slow = request(base, "slowFirst", 80);
    await assert.rejects(slow.run(), /timed out/);
    const after = request(base, "okAfter");
    assert.deepEqual(await after.run(), { summary: "native" });
    const immediate = signalRows([slow, after]);
    await delay(30);
    const delayed = signalRows([slow, after]);
    assert.equal(requests.length, 2);
    assert.notEqual(requests[0].tag, requests[1].tag);
    t.diagnostic(JSON.stringify({ phase: "post-abort", node: process.version,
      immediate, delayed, sockets: socketRows(requests, sockets),
      sameSocket: requests[0].socket === requests[1].socket }));
  });
});
