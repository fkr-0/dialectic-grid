import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import vm from 'node:vm';
import { analyzeGrid, analysisReportToJson, analysisReportToMarkdown, createOpenAICompatibleProvider } from '../web/analysis.mjs';

const appSource = readFileSync(new URL('../web/app.mjs', import.meta.url), 'utf8');
const snapshot = { title: 'Fixture', rows: 1, columns: 1, revision: 1, cells: [{ thesis: 'Evidence should be tested.', antithesis: 'Evidence may be incomplete.', synthesis: 'Test and qualify evidence.' }] };

function take(start, end) {
  const a = appSource.indexOf(start), b = appSource.indexOf(end, a);
  assert.ok(a >= 0 && b > a, `source boundaries ${start}`);
  return appSource.slice(a, b);
}

function uiHarness() {
  const elements = new Map();
  const blobs = [];
  class Element {
    constructor() { this.textContent = ''; this.dataset = {}; this.disabled = false; this.children = []; }
    replaceChildren(...children) { this.children = children; }
    append(...children) { this.children.push(...children); }
    click() { this.clicked = true; }
    remove() {}
  }
  const $ = (id) => { if (!elements.has(id)) elements.set(id, new Element()); return elements.get(id); };
  const document = { createElement: () => new Element(), body: { append() {} } };
  let fetchFn = null;
  const provider = (options) => createOpenAICompatibleProvider({ ...options, fetchImpl: (...args) => fetchFn(...args) });
  const context = vm.createContext({ $, document, Blob, URL: { createObjectURL: (blob) => { blobs.push(blob); return 'blob:fake'; }, revokeObjectURL() {} }, window: { setTimeout() {} }, analyzeGrid, analysisReportToJson, analysisReportToMarkdown, createOpenAICompatibleProvider: provider });
  vm.runInContext(`let analysisReport = null; let workspace; const statusElement = $('#status');\n${take('function status(', 'function multiplayerActive(')}\n${take('function download(', 'function analysisProvider(')}\n${take('function analysisProvider(', 'function syncAnalysisProviderControls(')}\n${take('function analysisList(', 'function cellLabel(')}\nfunction setWorkspace(w) { workspace = w; }\nfunction state() { return analysisReport; }`, context);
  context.setFetch = (fn) => { fetchFn = fn; };
  context.setWorkspace({ snapshot: () => snapshot });
  $('#analysis-provider').value = 'api';
  $('#analysis-endpoint').value = 'https://invalid.example/v1';
  $('#analysis-model').value = 'fake';
  $('#analysis-api-key').value = 'not-a-real-key';
  return { context, $, blobs };
}

function fake(response) { return async () => response; }
const good = { ok: true, status: 200, json: async () => ({ choices: [{ message: { content: JSON.stringify({ summary: 'SAFE_SUCCESS', counterarguments: ['A counterpoint'] }) } }] }) };
const failed = (status, text) => ({ ok: false, status, text: async () => text });
const run = async (h, response) => { h.context.setFetch(fake(response)); await h.context.runAnalysis(); };
const exported = async (h, button) => { h.context[button](); return h.blobs.at(-1)?.text(); };

function assertFallbackShown(h, secret) {
  assert.match(h.$('#status').textContent, /Remote analysis unavailable; local results preserved/);
  assert.equal(h.$('#status').dataset.kind, 'error');
  assert.doesNotMatch(h.$('#status').textContent, secret);
  assert.equal(h.context.state().engine.mode, 'local');
}

test('HTTP error body never reaches the status line or exports', async () => {
  const h = uiHarness(); await run(h, failed(401, 'server_secret=ALPHA_TOKEN'));
  assertFallbackShown(h, /ALPHA_TOKEN/);
  assert.doesNotMatch(await exported(h, 'exportAnalysisJson'), /ALPHA_TOKEN/);
  assert.doesNotMatch(await exported(h, 'exportAnalysisMarkdown'), /ALPHA_TOKEN/);
});

test('a later failure replaces the earlier semantic supplement', async () => {
  const h = uiHarness(); await run(h, good);
  await run(h, failed(503, 'LEAK_BETA'));
  assertFallbackShown(h, /LEAK_BETA/);
  assert.equal(h.context.state().semanticProvider, null);
  assert.doesNotMatch(await exported(h, 'exportAnalysisJson'), /SAFE_SUCCESS|LEAK_BETA/);
});

test('failed network fetch is reported without its error text', async () => {
  const h = uiHarness();
  h.context.setFetch(async () => { throw Error('NETWORK_SENTINEL'); });
  await h.context.runAnalysis();
  assertFallbackShown(h, /NETWORK_SENTINEL/);
});

test('explicit invalidateAnalysis clears report and disables exports', async () => {
  const h = uiHarness(); await run(h, good);
  h.context.invalidateAnalysis();
  assert.equal(h.context.state(), null);
  assert.equal(h.$('#export-analysis-json').disabled, true);
  assert.equal(h.$('#export-analysis-markdown').disabled, true);
  const before = h.blobs.length;
  h.context.exportAnalysisJson(); h.context.exportAnalysisMarkdown();
  assert.equal(h.blobs.length, before);
});
