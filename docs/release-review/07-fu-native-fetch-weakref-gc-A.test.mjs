import test from "node:test";
import assert from "node:assert/strict";
import { createServer } from "node:http";
import { once } from "node:events";
import { spawn } from "node:child_process";
import { setTimeout as delay } from "node:timers/promises";
import { fileURLToPath } from "node:url";

const scenarios = ["http200", "http503"];
const maxRounds = 24;
async function probe(scenario) {
  assert.equal(typeof globalThis.gc, "function");
  const sockets = new Set();
  const server = createServer((req, res) => {
    req.resume();
    res.writeHead(scenario === "http200" ? 200 : 503, { "content-type": "text/plain", connection: "close" });
    res.end("local " + scenario);
  });
  server.on("connection", s => { sockets.add(s); s.on("close", () => sockets.delete(s)); });
  const weak = {};
  const finalizations = [];
  const registry = new FinalizationRegistry(label => finalizations.push(label));
  let outcome;
  try {
    server.listen(0, "127.0.0.1");
    await once(server, "listening");
    // No signal, controller, response, or fetch promise escapes this invocation.
    async function fetchAndRelease() {
      const controller = new AbortController();
      const signal = controller.signal;
      for (const [name, obj] of [["controller", controller], ["signal", signal]]) {
        weak[name] = new WeakRef(obj);
        registry.register(obj, name);
      }
      const response = await fetch("http://127.0.0.1:" + server.address().port, {
        signal, headers: { connection: "close" },
      });
      weak.response = new WeakRef(response);
      registry.register(response, "response");
      const status = response.status;
      const body = await response.text();
      return { status, bytes: Buffer.byteLength(body) };
    }
    outcome = await fetchAndRelease();
  } finally {
    server.closeAllConnections?.();
    for (const s of sockets) s.destroy();
    await new Promise(resolve => server.close(resolve));
  }
  assert.equal(outcome.status, scenario === "http200" ? 200 : 503);
  assert.ok(outcome.bytes > 0);
  const rounds = [];
  for (let i = 0; i < maxRounds; i++) {
    globalThis.gc();
    await delay(20); // task boundary permits previous WeakRef derefs to expire
    const alive = Object.fromEntries(Object.entries(weak).map(([k, ref]) => [k, ref.deref() !== undefined]));
    rounds.push({ round: i + 1, alive, finalized: [...finalizations] });
    if (Object.values(alive).every(v => !v)) break;
  }
  const last = rounds.at(-1);
  process.stdout.write(JSON.stringify({
    scenario, node: process.version, outcome, gcExposed: true, attempts: rounds.length,
    first: rounds[0], last, finalizations,
    observedUnreachable: Object.fromEntries(Object.keys(weak).map(k => [k, rounds.some(r => !r.alive[k])])),
    classification: Object.values(last.alive).every(v => !v) ? "all-weak-unreachable-observed" : "inconclusive-at-bound",
    listenerRemovalProven: false,
  }) + "\n");
}
if (process.argv[2]?.startsWith("--probe=")) {
  const scenario = process.argv[2].slice(8);
  assert.ok(scenarios.includes(scenario));
  await probe(scenario);
} else {
  for (const scenario of scenarios) {
    test("isolated native fetch GC: " + scenario, async t => {
      const child = spawn(process.execPath, ["--expose-gc", fileURLToPath(import.meta.url), "--probe=" + scenario], {
        stdio: ["ignore", "pipe", "pipe"], env: { ...process.env, NODE_OPTIONS: "" },
      });
      let stdout = "", stderr = "";
      child.stdout.on("data", x => { stdout += x; });
      child.stderr.on("data", x => { stderr += x; });
      let watchdog;
      const timeout = new Promise(resolve => {
        watchdog = setTimeout(() => { child.kill("SIGKILL"); resolve({ timeout: true }); }, 12000);
      });
      const exit = await Promise.race([
        once(child, "close").then(([code, signal]) => ({ code, signal })),
        timeout,
      ]);
      clearTimeout(watchdog);
      assert.equal(exit.timeout, undefined, "bounded process timeout");
      assert.equal(exit.code, 0, stderr);
      const result = JSON.parse(stdout.trim());
      assert.equal(result.outcome.status, scenario === "http200" ? 200 : 503);
      assert.ok(result.attempts >= 1 && result.attempts <= maxRounds);
      assert.equal(result.listenerRemovalProven, false);
      t.diagnostic(JSON.stringify(result));
    });
  }
}
