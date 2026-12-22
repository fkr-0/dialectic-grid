import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { test } from 'node:test';

// Load immutable Git objects rather than either worktree's mutable working copy.
const SHAS = ['25b4265de3afcd0847f22a4fe389b73e6662857a', '7f07e44'];
const sha = text => createHash('sha256').update(text).digest('hex');
const snapshot = Object.freeze({ title: 'Descriptor await', rows: 1, columns: 1, revision: 1,
  cells: [{ thesis: 'Evidence suggests a test.', antithesis: 'Yet evidence can be incomplete.', synthesis: 'Measure cautiously.' }] });
const cases = [
  ['sync-getter', async report => Object.defineProperty(report, 'summary', { enumerable: true, configurable: true, get() { return 'SYNC_DESCRIPTOR'; } })],
  ['await-getter', async report => { await Promise.resolve(); Object.defineProperty(report, 'summary', { enumerable: true, configurable: true, get() { return 'ASYNC_DESCRIPTOR'; } }); }],
  ['throwing-getter', async report => { await Promise.resolve(); Object.defineProperty(report, 'summary', { enumerable: true, configurable: true, get() { throw new Error('injected getter'); } }); }],
  ['deleted-summary', async report => { await Promise.resolve(); delete report.summary; }],
  ['nonenumerable-summary', async report => { await Promise.resolve(); Object.defineProperty(report, 'summary', { value: 'HIDDEN_DESCRIPTOR', enumerable: false, configurable: true }); }],
  ['provider-throws', async () => { await Promise.resolve(); throw new Error('injected provider rejection'); }],
];

for (const ref of SHAS) {
  const source = execFileSync('git', ['show', `${ref}:web/analysis.mjs`], { encoding: 'utf8' });
  const module = await import('data:text/javascript;base64,' + Buffer.from(source).toString('base64'));
  for (const [name, mutate] of cases) {
    test(`${ref} / ${name}`, async () => {
      let sameAtEntry = false, sameAfterAwait = false, beforeAwaitDescriptor = null, afterAwaitDescriptor = null;
      let captured;
      const provider = { async analyze({ localReport }) {
        captured = localReport;
        sameAtEntry = captured === localReport;
        beforeAwaitDescriptor = Object.getOwnPropertyDescriptor(localReport, 'summary');
        try { await mutate(localReport); }
        finally {
          afterAwaitDescriptor = Object.getOwnPropertyDescriptor(captured, 'summary');
          await Promise.resolve();
          sameAfterAwait = captured === localReport;
        }
        return { summary: 'Provider finished', unsupportedClaims: [], fallacies: [], counterarguments: [], evidenceAssessment: [], strengtheningSuggestions: [] };
      } };
      let result, failure = null;
      try { result = await module.analyzeGrid(snapshot, { provider, now: () => '2026-11-21T00:00:00.000Z' }); }
      catch (error) { failure = `${error.name}: ${error.message}`; }
      const render = fn => { if (!result) return { hash: null, error: 'analysis rejected' }; try { return { hash: sha(fn(result)), error: null }; } catch (error) { return { hash: null, error: `${error.name}: ${error.message}` }; } };
      const json = render(module.analysisReportToJson);
      const markdown = render(module.analysisReportToMarkdown);
      assert.equal(sameAtEntry, true);
      assert.equal(sameAfterAwait, true);
      assert.equal(beforeAwaitDescriptor?.enumerable, true);
      if (name === 'deleted-summary') assert.equal(afterAwaitDescriptor, undefined);
      if (name === 'nonenumerable-summary') assert.equal(afterAwaitDescriptor?.enumerable, false);
      if (name === 'throwing-getter') assert.equal(json.error?.includes('injected getter'), true);
      if (name === 'provider-throws') assert.equal(Boolean(failure), ref.startsWith('25b4265'));
      console.log(JSON.stringify({ ref, sourceSha256: sha(source), case: name, sameAtEntry, sameAfterAwait,
        beforeDescriptor: { enumerable: beforeAwaitDescriptor?.enumerable, configurable: beforeAwaitDescriptor?.configurable },
        afterDescriptor: { exists: !!afterAwaitDescriptor, enumerable: afterAwaitDescriptor?.enumerable, getter: typeof afterAwaitDescriptor?.get === 'function' },
        failure, resultMode: result?.engine.mode ?? null, providerError: result?.providerError ?? null, json, markdown }));
    });
  }
}
