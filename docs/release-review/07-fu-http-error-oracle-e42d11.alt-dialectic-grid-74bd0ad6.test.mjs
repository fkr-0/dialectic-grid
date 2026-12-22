import { test } from "node:test";
import assert from "node:assert/strict";
import { analyzeGrid, createOpenAICompatibleProvider } from "../../web/analysis.mjs";

const snapshot = Object.freeze({
  title: "HTTP error diagnostic oracle",
  rows: 1,
  columns: 1,
  revision: 7,
  cells: [{
    thesis: "Remote analysis should preserve local results when a provider fails.",
    antithesis: "A remote failure can still disclose sensitive diagnostic text.",
    synthesis: "Keep the local analysis and expose only a controlled fallback.",
  }],
});

const localReport = { summary: "local baseline", totals: {}, cells: [] };
const oneMiB = 1024 * 1024;

function provider(fetchImpl, timeoutMs = 30) {
  return createOpenAICompatibleProvider({
    endpoint: "https://provider.example.invalid/v1",
    model: "offline-fixture",
    apiKey: "fixture-api-key-never-emit",
    fetchImpl,
    timeoutMs,
  });
}

function largeErrorResponse(status, observations) {
  const chunk = new Uint8Array(64 * 1024).fill(0x44); // ASCII D
  const chunkCount = 32;
  let emitted = 0;
  const body = new ReadableStream({
    pull(controller) {
      if (emitted === chunkCount) {
        controller.close();
        return;
      }
      emitted += 1;
      observations.streamBytes += chunk.byteLength;
      controller.enqueue(chunk.slice());
    },
  });
  const response = new Response(body, { status });
  const readText = response.text.bind(response);
  Object.defineProperty(response, "text", {
    configurable: true,
    value: async () => {
      const completeBody = await readText();
      observations.textChars = completeBody.length;
      observations.textResolved = true;
      return completeBody;
    },
  });
  return response;
}

async function directProviderCall(instance) {
  return instance.analyze({ snapshot, localReport });
}

test("HTTP 400 eagerly materializes the complete 2 MiB diagnostic before excerpting", async () => {
  const observations = { streamBytes: 0, textChars: 0, textResolved: false };
  const instance = provider(async () => largeErrorResponse(400, observations));

  await assert.rejects(directProviderCall(instance), (error) => {
    assert.match(error.message, /^AI endpoint failed with HTTP 400: /);
    assert.ok(error.message.length < 300, "only the bounded excerpt is retained in the thrown message");
    return true;
  });

  assert.equal(observations.streamBytes, 2 * oneMiB);
  assert.equal(observations.textChars, 2 * oneMiB);
  assert.equal(observations.textResolved, true, "excerpt() runs only after text() resolves the whole body");
});

test("HTTP 503 eagerly materializes the complete 2 MiB diagnostic before excerpting", async () => {
  const observations = { streamBytes: 0, textChars: 0, textResolved: false };
  const instance = provider(async () => largeErrorResponse(503, observations));

  await assert.rejects(directProviderCall(instance), (error) => {
    assert.match(error.message, /^AI endpoint failed with HTTP 503: /);
    assert.ok(error.message.length < 300, "only the bounded excerpt is retained in the thrown message");
    return true;
  });

  assert.equal(observations.streamBytes, 2 * oneMiB);
  assert.equal(observations.textChars, 2 * oneMiB);
  assert.equal(observations.textResolved, true, "excerpt() runs only after text() resolves the whole body");
});

test("a non-OK response without text() degrades to a status-only provider error", async () => {
  const instance = provider(async () => ({ ok: false, status: 400 }));
  await assert.rejects(directProviderCall(instance), (error) => {
    assert.equal(error.message, "AI endpoint failed with HTTP 400");
    return true;
  });
});

test("a rejected diagnostic stream is swallowed and does not replace the HTTP status", async () => {
  const instance = provider(async () => ({
    ok: false,
    status: 503,
    text: async () => { throw new Error("Authorization: Bearer stream-secret-should-not-escape"); },
  }));
  await assert.rejects(directProviderCall(instance), (error) => {
    assert.equal(error.message, "AI endpoint failed with HTTP 503");
    assert.doesNotMatch(error.message, /stream-secret/);
    return true;
  });
});

test("secret-bearing diagnostic text reaches the direct provider error but not analyzeGrid's public fallback", async () => {
  const secret = "sk-proj-oracle-secret-123456789";
  const diagnostic = "Authorization: Bearer " + secret + " upstream rejected the request";
  const direct = provider(async () => ({ ok: false, status: 400, text: async () => diagnostic }));

  await assert.rejects(directProviderCall(direct), (error) => {
    assert.match(error.message, new RegExp(secret));
    return true;
  });

  const publicProvider = provider(async () => ({ ok: false, status: 400, text: async () => diagnostic }));
  const report = await analyzeGrid(snapshot, { provider: publicProvider, now: () => "fixed" });
  assert.equal(report.engine.mode, "local");
  assert.equal(report.semanticProvider, null);
  assert.equal(
    report.providerError,
    "Remote analysis unavailable; local results preserved (invalid response or connection failure).",
  );
  assert.doesNotMatch(JSON.stringify(report), new RegExp(secret));
  assert.equal(report.grid.revision, snapshot.revision);
  assert.deepEqual(report.cells, (await analyzeGrid(snapshot)).cells);
});

test("an injected hanging text() outlives the configured abort timeout", async () => {
  let resolveText;
  let requestSignal;
  let settled = false;
  const instance = provider(async (_url, options) => {
    requestSignal = options.signal;
    return {
      ok: false,
      status: 503,
      text: () => new Promise((resolve) => { resolveText = resolve; }),
    };
  }, 15);

  const pending = directProviderCall(instance).finally(() => { settled = true; });
  await new Promise((resolve) => setTimeout(resolve, 45));
  assert.equal(requestSignal.aborted, true, "the provider's timeout does abort its request signal");
  assert.equal(settled, false, "the awaited text() has no independent deadline or abort race");

  resolveText("");
  await assert.rejects(pending, /AI endpoint failed with HTTP 503/);
});
