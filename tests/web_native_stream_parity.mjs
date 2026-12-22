import { after, test } from "node:test";
import assert from "node:assert/strict";
import { createServer } from "node:http";
import { performance } from "node:perf_hooks";
import { createOpenAICompatibleProvider } from "../web/analysis.mjs";

// Every native-fetch test uses this bounded, in-process fixture. No network
// names, DNS, external provider, browser, or production-source changes.
const fixture = createServer();
const sockets = new Set();
const events = [];
let origin;
const started = performance.now();
const mark = (name, details = {}) => events.push({ name, atMs: +(performance.now() - started).toFixed(2), ...details });

fixture.on("connection", (socket) => {
  sockets.add(socket);
  socket.once("close", () => sockets.delete(socket));
});
fixture.on("request", (request, response) => {
  const route = "/" + request.url.split("/")[1];
  mark("request", { route });
  response.once("finish", () => mark("response-finish", { route }));
  response.once("close", () => mark("response-close", { route, writableEnded: response.writableEnded }));

  if (route === "/fetch-stall") {
    // Intentionally never send headers. Client cancellation must close it.
    return;
  }
  if (route === "/body-stall") {
    response.writeHead(200, { "content-type": "application/json", "cache-control": "no-store" });
    response.flushHeaders();
    mark("headers-sent", { route });
    response.write('{"choices":[{"message":{"content":"partial');
    mark("body-first-chunk", { route });
    return;
  }
  if (route === "/empty") {
    response.writeHead(204);
    response.end();
    return;
  }
  response.writeHead(404);
  response.end();
});

await new Promise((resolve, reject) => {
  fixture.once("error", reject);
  fixture.listen(0, "127.0.0.1", resolve);
});
origin = `http://127.0.0.1:${fixture.address().port}`;

after(async () => {
  // Stop accepting work, destroy any deliberately stalled keep-alive sockets,
  // then wait for the server close callback (bounded by Node's close behavior).
  await new Promise((resolve) => {
    fixture.close(resolve);
    fixture.closeAllConnections();
    for (const socket of sockets) socket.destroy();
  });
  await waitFor(() => sockets.size === 0, "all fixture sockets to close");
  mark("fixture-shutdown", { openSockets: sockets.size });
  assert.equal(sockets.size, 0, "all fixture sockets must be closed at shutdown");
  console.log("STREAM_SHUTDOWN_EVIDENCE=" + JSON.stringify(events.at(-1)));
});

function provider(path, timeoutMs = 120, fetchImpl = globalThis.fetch) {
  return createOpenAICompatibleProvider({
    endpoint: `${origin}${path}`,
    model: "fixture-model",
    timeoutMs,
    fetchImpl,
  });
}

function event(name, route) {
  return events.find((entry) => entry.name === name && (!route || entry.route === route));
}

async function waitFor(predicate, label, timeoutMs = 1800) {
  const deadline = performance.now() + timeoutMs;
  while (performance.now() < deadline) {
    if (predicate()) return;
    await new Promise((resolve) => setTimeout(resolve, 5));
  }
  assert.fail(`timed out waiting for ${label}; events=${JSON.stringify(events)}`);
}

test("native fetch timeout before response headers aborts the pending request", async () => {
  const before = events.length;
  const at = performance.now();
  await assert.rejects(provider("/fetch-stall").analyze({ snapshot: { title: "fixture", cells: [] }, localReport: { summary: "", totals: {}, cells: [] } }), /timed out/);
  const elapsedMs = +(performance.now() - at).toFixed(2);
  await waitFor(() => event("response-close", "/fetch-stall"), "fetch-stall socket close");
  const slice = events.slice(before).filter((entry) => entry.route === "/fetch-stall");
  assert.ok(event("request", "/fetch-stall"));
  assert.ok(!slice.some((entry) => entry.name === "headers-sent"));
  assert.ok(slice.some((entry) => entry.name === "response-close" && !entry.writableEnded));
  assert.ok(elapsedMs >= 80 && elapsedMs < 1500, `fetch timeout elapsed ${elapsedMs}ms`);
  mark("assertion-fetch-timeout", { elapsedMs, route: "/fetch-stall" });
});

test("native fetch resolves headers first, then abort cancels a stalled response body", async () => {
  const before = events.length;
  const at = performance.now();
  await assert.rejects(provider("/body-stall").analyze({ snapshot: { title: "fixture", cells: [] }, localReport: { summary: "", totals: {}, cells: [] } }), /timed out/);
  const elapsedMs = +(performance.now() - at).toFixed(2);
  await waitFor(() => event("response-close", "/body-stall"), "body-stall socket close");
  const slice = events.slice(before).filter((entry) => entry.route === "/body-stall");
  const headers = slice.find((entry) => entry.name === "headers-sent");
  const firstChunk = slice.find((entry) => entry.name === "body-first-chunk");
  const closed = slice.find((entry) => entry.name === "response-close");
  assert.ok(headers && firstChunk && closed);
  assert.ok(headers.atMs <= firstChunk.atMs && firstChunk.atMs < closed.atMs);
  assert.equal(closed.writableEnded, false, "client disconnected before response settlement");
  assert.ok(!slice.some((entry) => entry.name === "response-finish"), "stalled body must not finish normally");
  assert.ok(elapsedMs >= 80 && elapsedMs < 1500, `body timeout elapsed ${elapsedMs}ms`);
  mark("assertion-body-cancel", { elapsedMs, route: "/body-stall" });
});

test("injected transport receives the same deadline and must implement its own body cancellation", async () => {
  const injected = [];
  let signal;
  const fetchImpl = async (_url, options) => {
    signal = options.signal;
    injected.push({ name: "fetch-return", atMs: +(performance.now() - started).toFixed(2) });
    return {
      ok: true,
      async text() {
        injected.push({ name: "body-read-start", atMs: +(performance.now() - started).toFixed(2) });
        return new Promise((_resolve, reject) => {
          signal.addEventListener("abort", () => {
            injected.push({ name: "transport-body-cancel", atMs: +(performance.now() - started).toFixed(2) });
            reject(new DOMException("aborted by fixture deadline", "AbortError"));
          }, { once: true });
        });
      },
    };
  };
  const at = performance.now();
  await assert.rejects(provider("/injected-not-requested", 120, fetchImpl).analyze({ snapshot: { title: "fixture", cells: [] }, localReport: { summary: "", totals: {}, cells: [] } }), /timed out/);
  const elapsedMs = +(performance.now() - at).toFixed(2);
  assert.equal(signal.aborted, true);
  assert.deepEqual(injected.map((entry) => entry.name), ["fetch-return", "body-read-start", "transport-body-cancel"]);
  assert.ok(injected[0].atMs < injected[1].atMs && injected[1].atMs < injected[2].atMs);
  assert.ok(elapsedMs >= 80 && elapsedMs < 1500, `injected timeout elapsed ${elapsedMs}ms`);
  mark("assertion-injected-cancel", { elapsedMs, route: "injected" });
});

test("an injected body reader that ignores AbortSignal remains pending after its deadline", async () => {
  let signal;
  let resolveBody;
  let settled = false;
  const fetchImpl = async (_url, options) => {
    signal = options.signal;
    return {
      ok: true,
      text: () => new Promise((resolve) => { resolveBody = resolve; }),
    };
  };
  const pending = provider("/injected-ignores-abort", 120, fetchImpl)
    .analyze({ snapshot: { title: "fixture", cells: [] }, localReport: { summary: "", totals: {}, cells: [] } })
    .then((value) => { settled = true; return value; }, (error) => { settled = true; throw error; });
  await waitFor(() => typeof resolveBody === "function", "injected body reader start");
  await new Promise((resolve) => setTimeout(resolve, 180));
  assert.equal(signal.aborted, true, "deadline still aborts the supplied signal");
  assert.equal(settled, false, "provider cannot force an injected reader that ignores abort to settle");
  resolveBody(JSON.stringify({ choices: [{ message: { content: "{}" } }] }));
  assert.deepEqual(await pending, {});
  mark("assertion-injected-ignores-abort", { signalAborted: signal.aborted, bodySettledAfterExplicitResolve: settled });
});

test("empty native response settles without cancellation; no-body is not a cancel event", async () => {
  const before = events.length;
  // A 204 empty response has no body. The provider's JSON parser rejects it,
  // but the request/response have already completed well before the deadline.
  await assert.rejects(provider("/empty", 500).analyze({ snapshot: { title: "fixture", cells: [] }, localReport: { summary: "", totals: {}, cells: [] } }), SyntaxError);
  await waitFor(() => event("response-finish", "/empty"), "empty response finish");
  const slice = events.slice(before).filter((entry) => entry.route === "/empty");
  assert.ok(slice.some((entry) => entry.name === "response-finish"));
  assert.ok(slice.some((entry) => entry.name === "response-close" && entry.writableEnded));
  assert.ok(!slice.some((entry) => entry.name === "assertion-body-cancel"));

  let signal;
  const noBodyInjected = provider("/unused", 500, async (_url, options) => {
    signal = options.signal;
    return { ok: true, async text() { return ""; } };
  });
  await assert.rejects(noBodyInjected.analyze({ snapshot: { title: "fixture", cells: [] }, localReport: { summary: "", totals: {}, cells: [] } }), SyntaxError);
  assert.equal(signal.aborted, false, "settled empty body must not be described as cancellation");
  await new Promise((resolve) => setTimeout(resolve, 520));
  assert.equal(signal.aborted, false, "provider must clear the deadline after no-body settlement");
  mark("assertion-no-body-settlement", { route: "/empty", injectedSignalAborted: signal.aborted });
});

test("fixture records shutdown cleanup and emits request/response timing evidence", async () => {
  assert.ok(events.some((entry) => entry.name === "request" && entry.route === "/fetch-stall"));
  assert.ok(events.some((entry) => entry.name === "request" && entry.route === "/body-stall"));
  assert.ok(events.some((entry) => entry.name === "response-finish" && entry.route === "/empty"));
  assert.ok(events.every((entry) => Number.isFinite(entry.atMs) && entry.atMs >= 0));
  console.log("STREAM_TIMING_EVIDENCE=" + JSON.stringify(events));
});
