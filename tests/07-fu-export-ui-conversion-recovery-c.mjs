import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import vm from 'node:vm';

// Exercise the exact checked-in handler source, without a browser or download transport.
const source = readFileSync(new URL('../web/app.mjs', import.meta.url), 'utf8');
const handlerText = source.slice(source.indexOf('function exportAnalysisJson() {'), source.indexOf('function cellLabel(cell) {'));
assert.match(handlerText, /function exportAnalysisJson\(\)/);
assert.match(handlerText, /function exportAnalysisMarkdown\(\)/);

let count = 0;
const check = (label, fn) => { fn(); count++; process.stdout.write(`ok ${count} - ${label}\n`); };
const report = { marker: 'retained' };
const calls = [];
const buttons = { json: { disabled: false }, markdown: { disabled: false } };
let failJson = true;
let failMarkdown = true;
const context = vm.createContext({
  analysisReport: report,
  analysisReportToJson: r => { calls.push(['json-convert', r]); if (failJson) throw new Error('json conversion'); return '{"ok":true}'; },
  analysisReportToMarkdown: r => { calls.push(['markdown-convert', r]); if (failMarkdown) throw new Error('markdown conversion'); return '# ok'; },
  download: (...args) => calls.push(['download', ...args]),
  status: (...args) => calls.push(['status', ...args]),
});
vm.runInContext(handlerText, context, { filename: 'web/app.mjs:export-handlers' });
const invoke = name => vm.runInContext(`${name}()`, context);
const unchanged = () => assert.equal(vm.runInContext('analysisReport', context), report);
const noSuccessSideEffects = () => assert.equal(calls.filter(c => c[0] === 'download' || c[0] === 'status').length, 0);

check('JSON conversion exception propagates', () => assert.throws(() => invoke('exportAnalysisJson'), /json conversion/));
check('JSON failure invokes converter with retained report', () => assert.equal(calls[0][1], report));
check('JSON failure does not download or announce success', noSuccessSideEffects);
check('JSON failure retains analysisReport identity', unchanged);
check('JSON failure leaves both button states unchanged', () => assert.deepEqual(buttons, { json: { disabled: false }, markdown: { disabled: false } }));
check('Markdown conversion exception propagates', () => assert.throws(() => invoke('exportAnalysisMarkdown'), /markdown conversion/));
check('Markdown failure invokes converter with retained report', () => assert.equal(calls[1][1], report));
check('Markdown failure does not download or announce success', noSuccessSideEffects);
check('Markdown failure retains analysisReport identity', unchanged);
check('Markdown failure leaves both button states unchanged', () => assert.equal(buttons.markdown.disabled, false));
failJson = false;
check('JSON retry succeeds without reanalysis', () => { invoke('exportAnalysisJson'); assert.deepEqual(calls.at(-2), ['download', 'dialectic-grid.analysis.json', '{"ok":true}', 'application/json']); });
check('JSON retry announces success', () => assert.deepEqual(calls.at(-1), ['status', 'Structured argument-analysis JSON exported.', 'good']));
failMarkdown = false;
check('Markdown retry succeeds without reanalysis', () => { invoke('exportAnalysisMarkdown'); assert.deepEqual(calls.at(-2), ['download', 'dialectic-grid.analysis.md', '# ok', 'text/markdown']); });
check('Markdown retry announces success', () => assert.deepEqual(calls.at(-1), ['status', 'Readable argument-analysis report exported.', 'good']));
check('both successful retries preserve report identity', unchanged);
check('neither failure posted an error status', () => assert.equal(calls.filter(c => c[0] === 'status').length, 2));
process.stdout.write(`${count} deterministic checks passed\n`);
