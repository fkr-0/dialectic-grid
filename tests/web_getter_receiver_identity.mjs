import assert from "node:assert/strict";
import { test } from "node:test";

const moduleUrl = process.env.GRID_ANALYSIS_MODULE || new URL("../web/analysis.mjs", import.meta.url).href;
const { createOpenAICompatibleProvider } = await import(moduleUrl);
const candidateTextPath = process.env.GRID_EXPECT_TEXT === "1";

const semanticResult = {
  summary: "receiver oracle ok", unsupportedClaims: [], fallacies: [],
  counterarguments: [], evidenceAssessment: [], strengtheningSuggestions: [],
};
const responsePayload = { choices: [{ message: { content: JSON.stringify(semanticResult) } }] };
const rawPayload = JSON.stringify(responsePayload);
const requestArgs = {
  snapshot: { title: "fake", rows: 1, columns: 1, revision: 0, cells: [] },
  localReport: { summary: "local", totals: {}, cells: [] },
};

async function runFakeFetch(makeResponse) {
  const counts = { fetch: 0, method: 0, getter: 0, propertyGet: 0 };
  let response;
  const provider = createOpenAICompatibleProvider({
    endpoint: "https://fake.invalid/v1", model: "receiver-oracle", timeoutMs: 5000,
    fetchImpl: async () => { counts.fetch += 1; response = makeResponse(counts); return response; },
  });
  const result = await provider.analyze(requestArgs);
  return { result, counts, response };
}

test("own json data method receives the response as this exactly once", async () => {
  let response;
  const { result, counts } = await runFakeFetch((c) => {
    response = { ok: true, json() { c.method += 1; assert.equal(this, response); return responsePayload; } };
    return response;
  });
  assert.equal(result.summary, semanticResult.summary);
  assert.deepEqual(counts, { fetch: 1, method: 1, getter: 0, propertyGet: 0 });
});

test("inherited prototype json method receives the derived response instance", async () => {
  let response;
  const prototype = { json() { this.methodCalls += 1; assert.equal(this, response); return responsePayload; } };
  const { result, counts } = await runFakeFetch(() => {
    response = Object.assign(Object.create(prototype), { ok: true, methodCalls: 0 });
    return response;
  });
  assert.equal(result.summary, semanticResult.summary);
  assert.equal(counts.fetch, 1);
  assert.equal(response.methodCalls, 1);
});

test("inherited json getter and returned method each observe the response receiver once", async () => {
  let response;
  const prototype = Object.create(null, {
    json: { get() {
      this.getterCalls += 1; assert.equal(this, response);
      return function jsonMethod() { this.methodCalls += 1; assert.equal(this, response); return responsePayload; };
    } },
  });
  const { result, counts } = await runFakeFetch(() => {
    response = Object.assign(Object.create(prototype), { ok: true, getterCalls: 0, methodCalls: 0 });
    return response;
  });
  assert.equal(result.summary, semanticResult.summary);
  assert.equal(response.getterCalls, 1);
  assert.equal(response.methodCalls, 1);
  assert.equal(counts.fetch, 1);
});

test("bound json method retains its explicit bound receiver", async () => {
  const boundReceiver = { marker: "bound-this", calls: 0 };
  const json = function jsonMethod() { this.calls += 1; assert.equal(this, boundReceiver); return responsePayload; }.bind(boundReceiver);
  const { result, counts } = await runFakeFetch(() => ({ ok: true, json }));
  assert.equal(result.summary, semanticResult.summary);
  assert.equal(boundReceiver.calls, 1);
  assert.equal(counts.method, 0);
  assert.equal(counts.fetch, 1);
});

test("Proxy json get trap runs once and method receives the proxy receiver", async () => {
  let proxy;
  let methodReceiver;
  const { result, counts } = await runFakeFetch((c) => {
    const target = { ok: true, json() { c.method += 1; methodReceiver = this; return responsePayload; } };
    proxy = new Proxy(target, { get(object, key, receiver) {
      if (key === "json") c.propertyGet += 1;
      return Reflect.get(object, key, receiver);
    } });
    return proxy;
  });
  assert.equal(result.summary, semanticResult.summary);
  assert.equal(counts.propertyGet, 1);
  assert.equal(counts.method, 1);
  assert.equal(methodReceiver, proxy);
});

test("identity-changing json getter uses the single value it returned", async () => {
  let firstCalls = 0;
  let secondCalls = 0;
  const { result, counts } = await runFakeFetch((c) => ({ ok: true, get json() {
    c.getter += 1;
    return c.getter === 1
      ? function firstJson() { firstCalls += 1; return responsePayload; }
      : function secondJson() { secondCalls += 1; return responsePayload; };
  } }));
  assert.equal(result.summary, semanticResult.summary);
  assert.equal(counts.getter, 1);
  assert.equal(firstCalls, 1);
  assert.equal(secondCalls, 0);
});

test("non-callable json property is rejected without a network retry", async () => {
  let fetchCalls = 0;
  const provider = createOpenAICompatibleProvider({ endpoint: "https://fake.invalid/v1", model: "receiver-oracle", timeoutMs: 5000,
    fetchImpl: async () => { fetchCalls += 1; return { ok: true, json: 17 }; } });
  await assert.rejects(() => provider.analyze(requestArgs));
  assert.equal(fetchCalls, 1);
});

test("throwing json accessor method is invoked once with the response receiver", async () => {
  let response;
  let calls = 0;
  const provider = createOpenAICompatibleProvider({ endpoint: "https://fake.invalid/v1", model: "receiver-oracle", timeoutMs: 5000,
    fetchImpl: async () => {
      response = { ok: true, json() { calls += 1; assert.equal(this, response); throw new Error("synthetic json throw"); } };
      return response;
    } });
  await assert.rejects(() => provider.analyze(requestArgs), /synthetic json throw/);
  assert.equal(calls, 1);
});

test("successful own text method receives the response as this", { skip: !candidateTextPath }, async () => {
  let response;
  let calls = 0;
  const { result, counts } = await runFakeFetch(() => {
    response = { ok: true, text() { calls += 1; assert.equal(this, response); return rawPayload; } };
    return response;
  });
  assert.equal(result.summary, semanticResult.summary);
  assert.equal(calls, 1);
  assert.equal(counts.fetch, 1);
});

test("successful inherited text getter is read once and its returned method is invoked", { skip: !candidateTextPath }, async () => {
  let response;
  const counts = { getter: 0, method: 0 };
  const prototype = Object.create(null, { text: { get() {
    counts.getter += 1; assert.equal(this, response);
    return function textMethod() { counts.method += 1; assert.equal(this, response); return rawPayload; };
  } } });
  const { result } = await runFakeFetch(() => { response = Object.assign(Object.create(prototype), { ok: true }); return response; });
  assert.equal(result.summary, semanticResult.summary);
  assert.deepEqual(counts, { getter: 1, method: 1 });
});

test("successful identity-changing text getter calls the original returned method", { skip: !candidateTextPath }, async () => {
  let firstCalls = 0;
  let secondCalls = 0;
  const { result, counts } = await runFakeFetch((c) => ({ ok: true, get text() {
    c.getter += 1;
    return c.getter === 1
      ? function firstText() { firstCalls += 1; return rawPayload; }
      : function secondText() { secondCalls += 1; return rawPayload; };
  } }));
  assert.equal(result.summary, semanticResult.summary);
  assert.equal(counts.getter, 1);
  assert.equal(firstCalls, 1);
  assert.equal(secondCalls, 0);
});

test("successful Proxy text lookup is performed once and preserves the proxy receiver", { skip: !candidateTextPath }, async () => {
  let proxy;
  let methodReceiver;
  const { result, counts } = await runFakeFetch((c) => {
    const target = { ok: true, text() { c.method += 1; methodReceiver = this; return rawPayload; } };
    proxy = new Proxy(target, { get(object, key, receiver) {
      if (key === "text") c.propertyGet += 1;
      return Reflect.get(object, key, receiver);
    } });
    return proxy;
  });
  assert.equal(result.summary, semanticResult.summary);
  assert.equal(counts.propertyGet, 1);
  assert.equal(counts.method, 1);
  assert.equal(methodReceiver, proxy);
});

test("bound text method keeps its explicit receiver", { skip: !candidateTextPath }, async () => {
  const boundReceiver = { calls: 0 };
  const text = function textMethod() { this.calls += 1; assert.equal(this, boundReceiver); return rawPayload; }.bind(boundReceiver);
  const { result, counts } = await runFakeFetch(() => ({ ok: true, text }));
  assert.equal(result.summary, semanticResult.summary);
  assert.equal(boundReceiver.calls, 1);
  assert.equal(counts.fetch, 1);
});
