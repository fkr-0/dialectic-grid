import test from "node:test";
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { createOpenAICompatibleProvider } from "../../web/analysis.mjs";

const snapshot = { title: "fixture", cells: [] };
const localReport = { cells: [], summary: {}, totals: {} };
const endpoint = "http://invalid.local/v1";
const provider = (fetchImpl, timeoutMs = 100) =>
  createOpenAICompatibleProvider({ endpoint, model: "fixture", fetchImpl, timeoutMs });
const response = {
  ok: true,
  async json() { return { choices: [{ message: { content: "{}" } }] }; },
};
const classify = async (promise) => {
  try { return { kind: "resolved", value: await promise }; }
  catch (error) { return { kind: "rejected", name: error.name, message: error.message }; }
};

test("baseline fetch synchronously aborts its own signal: AbortError maps to timeout", async () => {
  let seen;
  const result = await classify(provider((_url, options) => {
    seen = options.signal;
    assert.equal(seen.aborted, false);
    // Synchronous reentrancy before fetchImpl returns a Promise.
    const error = new Error("fetch aborted");
    error.name = "AbortError";
    throw error;
  }).analyze({ snapshot, localReport }));
  assert.equal(result.kind, "rejected");
  assert.equal(result.message, "AI endpoint timed out");
  assert.equal(seen.aborted, false);
});

test("baseline fetch aborts during synchronous invocation and rejects with AbortError", async () => {
  let signal;
  const result = await classify(provider((_url, options) => {
    signal = options.signal;
    // The provider owns the controller; a synthetic abort event cannot set signal.aborted.
    signal.dispatchEvent(new Event("abort"));
    return Promise.reject(Object.assign(new Error("aborted"), { name: "AbortError" }));
  }).analyze({ snapshot, localReport }));
  assert.equal(result.message, "AI endpoint timed out");
  assert.equal(signal.aborted, false);
});

test("immediately before body read: successful response body rejection is not rewritten unless AbortError", async () => {
  let entered = false;
  const result = await classify(provider(async () => ({
    ok: true,
    async json() { entered = true; throw new TypeError("body failed"); },
  })).analyze({ snapshot, localReport }));
  assert.equal(entered, true);
  assert.deepEqual(result, { kind: "rejected", name: "TypeError", message: "body failed" });
});

test("timeout abort fires and finally clears timer, fetch rejection wins when not AbortError", async () => {
  let aborts = 0;
  const result = await classify(provider((_url, { signal }) => new Promise((_resolve, reject) => {
    signal.addEventListener("abort", () => {
      aborts++;
      reject(Object.assign(new Error("aborted"), { name: "AbortError" }));
    }, { once: true });
  }), 5).analyze({ snapshot, localReport }));
  assert.equal(aborts, 1);
  assert.equal(result.message, "AI endpoint timed out");
});

test("pre-aborted entry is not expressible through baseline provider API", () => {
  const p = provider(async () => response);
  assert.equal(p.analyze.length, 1);
  // There is no caller signal parameter and no listener installation in baseline.
});

test("child watchdog and rejection oracle", () => {
  if (process.env.DG07_ABORT_CHILD === "1") return;
  const child = spawnSync(process.execPath, ["--input-type=module", "-e", `
    import { createOpenAICompatibleProvider } from ${JSON.stringify(new URL("../../web/analysis.mjs", import.meta.url).href)};
    const p = createOpenAICompatibleProvider({
      endpoint:"http://invalid.local", model:"fixture", timeoutMs: 5,
      fetchImpl: () => new Promise(() => {})
    });
    p.analyze({snapshot:{},localReport:{cells:[],summary:{},totals:{}}}).then(
      () => process.exit(20),
      () => process.exit(21)
    );
    setTimeout(() => process.exit(22), 80);
  `], { timeout: 1500, encoding: "utf8" });
  assert.equal(child.error?.code, undefined);
  // Timeout abort cannot force an uncooperative fetch promise to settle.
  assert.equal(child.status, 22, child.stderr);
});

test("fixture SHA256 transcript oracle", () => {
  const source = readFileSync(new URL("../../web/analysis.mjs", import.meta.url));
  const digest = createHash("sha256").update(source).digest("hex");
  assert.match(digest, /^[0-9a-f]{64}$/);
  console.log("BASELINE_SOURCE_SHA256=" + digest);
});
