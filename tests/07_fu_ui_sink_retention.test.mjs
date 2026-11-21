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

test('HTTP 401 secret body appears as plain UI status text', async () => {
  const h = uiHarness(); await run(h, failed(401, 'server_secret=ALPHA_TOKEN'));
  assert.match(h.$('#status').textContent, /HTTP 401: server_secret=ALPHA_TOKEN/);
  assert.equal(h.$('#status').dataset.kind, 'error');
  assert.equal(h.context.state(), null);
});

test('HTTP 500 markup is assigned via textContent, not parsed as HTML', async () => {
  const h = uiHarness(); await run(h, failed(500, '<img src=x onerror=alert(1)>'));
  assert.match(h.$('#status').textContent, /<img src=x onerror=alert\(1\)>/);
  assert.equal(h.$('#status').children.length, 0);
});

test('HTTP error detail is truncated, but prefix is still disclosed', async () => {
  const h = uiHarness(); await run(h, failed(429, 'TOKEN_PREFIX_' + 'Z'.repeat(600)));
  assert.match(h.$('#status').textContent, /TOKEN_PREFIX_/);
  assert.ok(h.$('#status').textContent.length < 310);
});

test('successful hybrid report survives later HTTP failure and both exports remain stale', async () => {
  const h = uiHarness(); await run(h, good);
  assert.equal(h.context.state().engine.mode, 'hybrid-api');
  assert.equal(h.$('#export-analysis-json').disabled, false);
  assert.equal(h.$('#export-analysis-markdown').disabled, false);
  await run(h, failed(503, 'LEAK_BETA'));
  assert.match(h.$('#status').textContent, /LEAK_BETA/);
  assert.equal(h.context.state().semanticProvider.summary, 'SAFE_SUCCESS');
  assert.equal(h.$('#analysis-semantic').children[1].textContent, 'SAFE_SUCCESS');
  assert.equal(h.$('#export-analysis-json').disabled, false);
  assert.equal(h.$('#export-analysis-markdown').disabled, false);
  assert.match(await exported(h, 'exportAnalysisJson'), /SAFE_SUCCESS/);
  assert.match(await exported(h, 'exportAnalysisMarkdown'), /SAFE_SUCCESS/);
  assert.equal(h.blobs.length, 2);
});

test('failed network fetch retains old report and both exports', async () => {
  const h = uiHarness(); await run(h, good);
  h.context.setFetch(async () => { throw Error('NETWORK_SENTINEL'); });
  await h.context.runAnalysis();
  assert.match(h.$('#status').textContent, /NETWORK_SENTINEL/);
  assert.match(await exported(h, 'exportAnalysisJson'), /SAFE_SUCCESS/);
  assert.match(await exported(h, 'exportAnalysisMarkdown'), /SAFE_SUCCESS/);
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
