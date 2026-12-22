import assert from 'node:assert/strict';
import { test } from 'node:test';
import { analyzeGrid, createOpenAICompatibleProvider, analysisReportToJson, analysisReportToMarkdown } from '../../../web/analysis.mjs';

const snapshot = { title: 'Sink oracle', rows: 1, columns: 1, revision: 7, cells: [{ thesis: 'Claim', antithesis: 'Challenge', synthesis: 'Resolution' }] };
const valid = (summary) => ({ summary, unsupportedClaims: [], fallacies: [], counterarguments: [], evidenceAssessment: [], strengtheningSuggestions: [] });
const envelope = (summary) => ({ choices: [{ message: { content: JSON.stringify(valid(summary)) } }] });
const fake = (textResult, jsonResult, textFailure = false) => {
  const counts = { fetch: 0, text: 0, json: 0 };
  const fetchImpl = async () => {
    counts.fetch++;
    return { ok: true, status: 200,
      async text() { counts.text++; if (textFailure) throw new Error('text accessor failed'); return textResult; },
      async json() { counts.json++; return jsonResult; } };
  };
  return { counts, provider: createOpenAICompatibleProvider({ endpoint: 'https://model.invalid/v1', model: 'oracle', fetchImpl }) };
};
async function check(name, transport, expectedMode, expectedSummary) {
  const report = await analyzeGrid(snapshot, { provider: transport.provider, now: () => '2026-11-20T12:00:00.000Z' });
  assert.equal(report.engine.mode, expectedMode, name);
  assert.equal(report.semanticProvider?.summary ?? null, expectedSummary, name);
  assert.equal(report.grid.revision, 7, name);
  assert.equal(report.totals.cells, 1, name);
  assert.equal(transport.counts.fetch, 1, name);
  assert.equal(transport.counts.text, 1, name);
  assert.equal(transport.counts.json, 0, name);
  const json = JSON.parse(analysisReportToJson(report));
  const markdown = analysisReportToMarkdown(report);
  assert.equal(json.engine.mode, expectedMode, name);
  assert.equal(json.semanticProvider?.summary ?? null, expectedSummary, name);
  assert.equal(markdown.includes('('+expectedMode+')'), true, name);
  assert.equal(markdown.includes('## Optional semantic provider'), expectedMode === 'hybrid-api', name);
  if (expectedSummary) assert.ok(markdown.includes(expectedSummary), name);
  if (expectedMode === 'local') assert.match(json.providerError, /local results preserved/);
  console.log(JSON.stringify({ name, calls: transport.counts, mode: expectedMode, summary: expectedSummary, jsonExport: true, markdownExport: true }));
}

test('01 conflicting valid summaries: text wins', async () => check('valid-conflict', fake(JSON.stringify(envelope('TEXT-A')), envelope('JSON-B')), 'hybrid-api', 'TEXT-A'));
test('02 reversed conflicting valid summaries: text wins', async () => check('valid-reverse', fake(JSON.stringify(envelope('TEXT-B')), envelope('JSON-A')), 'hybrid-api', 'TEXT-B'));
test('03 invalid JSON text but valid json accessor: local fallback', async () => check('invalid-text', fake('{broken', envelope('JSON-VALID')), 'local', null));
test('04 valid JSON but invalid envelope text: local fallback', async () => check('invalid-envelope', fake(JSON.stringify({ choices: [] }), envelope('JSON-VALID')), 'local', null));
test('05 text throws but json valid: local fallback', async () => check('text-throws', fake('', envelope('JSON-VALID'), true), 'local', null));
test('06 text null with valid json accessor: local fallback', async () => check('text-null', fake(null, envelope('JSON-VALID')), 'local', null));
test('07 text valid but json accessor throws if called: hybrid', async () => {
  const f = fake(JSON.stringify(envelope('TEXT-ONLY')), null);
  await check('text-only', f, 'hybrid-api', 'TEXT-ONLY');
});
test('08 text valid response nested content and different json: hybrid text', async () => check('nested', fake(JSON.stringify(envelope('NESTED-TEXT')), { error: 'JSON-ERROR' }), 'hybrid-api', 'NESTED-TEXT'));
test('09 previous hybrid report remains standalone after failing new analysis', async () => {
  const old = fake(JSON.stringify(envelope('OLD-HYBRID')), envelope('OLD-JSON'));
  const newer = fake('{bad', envelope('NEW-JSON'));
  const first = await analyzeGrid(snapshot, { provider: old.provider });
  const priorJson = analysisReportToJson(first);
  const priorMd = analysisReportToMarkdown(first);
  const second = await analyzeGrid(snapshot, { provider: newer.provider });
  assert.equal(second.engine.mode, 'local');
  assert.equal(second.semanticProvider, null);
  assert.equal(first.engine.mode, 'hybrid-api');
  assert.equal(first.semanticProvider.summary, 'OLD-HYBRID');
  assert.equal(analysisReportToJson(first), priorJson);
  assert.equal(analysisReportToMarkdown(first), priorMd);
  assert.ok(!analysisReportToJson(second).includes('OLD-HYBRID'));
  assert.ok(!analysisReportToMarkdown(second).includes('OLD-HYBRID'));
  assert.deepEqual(old.counts, { fetch: 1, text: 1, json: 0 });
  assert.deepEqual(newer.counts, { fetch: 1, text: 1, json: 0 });
  console.log(JSON.stringify({ name: 'stale-report', old: old.counts, newer: newer.counts, priorStable: true, nextLocal: true }));
});
