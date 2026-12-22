import assert from "node:assert/strict";
import { test } from "node:test";
import { execFileSync } from "node:child_process";
import { pathToFileURL } from "node:url";
import { mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

// Exact comparison source, loaded as an isolated .mjs (no source edits or network).
const source = execFileSync("git", ["show", "7f07e44:web/analysis.mjs"], { encoding: "utf8" });
const fixtureDir = mkdtempSync(join(tmpdir(), "dg07-status-shape-"));
const fixtureFile = join(fixtureDir, "analysis.mjs");
writeFileSync(fixtureFile, source);
const { createOpenAICompatibleProvider } = await import(pathToFileURL(fixtureFile).href);
const snapshot = {
  title: "Status probe", rows: 1, columns: 1, revision: 0,
  cells: [{ thesis: "One", antithesis: "Two", synthesis: "Three" }],
};
const localReport = { summary: "Local", totals: {}, cells: [] };

async function probe(response) {
  const counts = { fetch: 0, text: 0 };
  const fetchImpl = async () => {
    counts.fetch++;
    return response(counts);
  };
  const provider = createOpenAICompatibleProvider({
    endpoint: "https://fake.invalid/v1", model: "fake", fetchImpl, timeoutMs: 500,
  });
  let outcome;
  try {
    await provider.analyze({ snapshot, localReport });
    outcome = "resolved";
  } catch (error) {
    outcome = error?.name + ": " + error?.message;
  }
  return { ...counts, outcome };
}

const cases = [
  ["NaN", NaN, "HTTP NaN"],
  ["Infinity", Infinity, "HTTP Infinity"],
  ["negative", -1, "HTTP -1"],
  ["zero", 0, "HTTP 0"],
  ["above 599", 600, "HTTP 600"],
  ["fractional", 418.5, "HTTP 418.5"],
  ["numeric string", "401", "HTTP 401"],
  ["object coercion", { toString: () => "SECRET-STATUS" }, "HTTP SECRET-STATUS"],
];
for (const [name, value, expected] of cases) {
  test("false ok / " + name + " is interpolated unvalidated after one text read", async () => {
    const observed = await probe((counts) => ({
      ok: false, status: value,
      async text() { counts.text++; return ""; },
    }));
    assert.deepEqual(observed, { fetch: 1, text: 1, outcome: "Error: AI endpoint failed with " + expected });
  });
}

test("throwing status getter surfaces original exception after body read", async () => {
  const observed = await probe((counts) => ({
    ok: false,
    get status() { throw new TypeError("status getter fault"); },
    async text() { counts.text++; return ""; },
  }));
  assert.deepEqual(observed, { fetch: 1, text: 1, outcome: "TypeError: status getter fault" });
});

test("throwing ok getter prevents body read and surfaces exception", async () => {
  const observed = await probe((counts) => ({
    get ok() { throw new TypeError("ok getter fault"); },
    async text() { counts.text++; return ""; },
  }));
  assert.deepEqual(observed, { fetch: 1, text: 0, outcome: "TypeError: ok getter fault" });
});

test("proxy status trap surfaces error after body read", async () => {
  const observed = await probe((counts) => new Proxy({
    ok: false,
    async text() { counts.text++; return ""; },
  }, {
    get(target, property, receiver) {
      if (property === "status") throw new RangeError("proxy status trap");
      return Reflect.get(target, property, receiver);
    },
  }));
  assert.deepEqual(observed, { fetch: 1, text: 1, outcome: "RangeError: proxy status trap" });
});

test("throwing text body is swallowed, status still interpolated once", async () => {
  const observed = await probe((counts) => ({
    ok: false, status: 503,
    async text() { counts.text++; throw new Error("body fault"); },
  }));
  assert.deepEqual(observed, { fetch: 1, text: 1, outcome: "Error: AI endpoint failed with HTTP 503" });
});

test("null response does not read a body and prints undefined status", async () => {
  const observed = await probe(() => null);
  assert.deepEqual(observed, { fetch: 1, text: 0, outcome: "Error: AI endpoint failed with HTTP undefined" });
});

test("object status toString throwing propagates after text read", async () => {
  const observed = await probe((counts) => ({
    ok: false,
    status: { toString() { throw new SyntaxError("coercion fault"); } },
    async text() { counts.text++; return ""; },
  }));
  assert.deepEqual(observed, { fetch: 1, text: 1, outcome: "SyntaxError: coercion fault" });
});
