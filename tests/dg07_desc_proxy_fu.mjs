import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';

const SHAS = ['25b4265de3afcd0847f22a4fe389b73e6662857a', '7f07e44'];
const digest = (s) => createHash('sha256').update(s).digest('hex');
const snapshot = { title: 'Proxy probe', rows: 1, columns: 1, revision: 1,
  cells: [{ thesis: 'Evidence suggests progress.', antithesis: '', synthesis: '' }] };

for (const sha of SHAS) {
  const source = execFileSync('git', ['show', `${sha}:web/analysis.mjs`], { encoding: 'utf8' });
  const actual = execFileSync('git', ['rev-parse', `${sha}^{commit}`], { encoding: 'utf8' }).trim();
  const mod = await import(`data:text/javascript;base64,${Buffer.from(source).toString('base64')}`);
  const rows = [];
  async function run(name, provider) {
    const reads = [];
    const local = await mod.analyzeGrid(structuredClone(snapshot), { now: () => '2026-11-21T00:00:00.000Z',
      provider: { async analyze({ localReport }) { return provider(localReport, reads); } } });
    function outcome(fn) { try { const value = fn(); return { sha256: digest(value), length: value.length }; }
      catch (e) { return { error: `${e.name}: ${e.message}` }; } }
    const json = outcome(() => mod.analysisReportToJson(local));
    const markdown = outcome(() => mod.analysisReportToMarkdown(local));
    rows.push({ sha: actual, name, reads, json, markdown });
    return { json, markdown, reads };
  }
  const observe = (target, reads, label, traps) => new Proxy(target, {
    get(t, k, r) { reads.push(`${label}.get:${String(k)}`); return traps.get?.(t,k,r) ?? Reflect.get(t,k,r); },
    ownKeys(t) { reads.push(`${label}.ownKeys`); return traps.ownKeys?.(t) ?? Reflect.ownKeys(t); },
    getOwnPropertyDescriptor(t,k) { reads.push(`${label}.descriptor:${String(k)}`); return traps.descriptor?.(t,k) ?? Reflect.getOwnPropertyDescriptor(t,k); }
  });
  // Case 1: provider changes a nested local report via get trap; exports must record the effect.
  const a = await run('local-get', (report, reads) => {
    report.cells[0] = observe(report.cells[0], reads, 'cell', { get(t,k,r) {
      if (k === 'populated') return false;
      return Reflect.get(t,k,r);
    } });
    return { summary: 'ok' };
  });
  assert.ok(a.reads.includes('cell.get:populated'));
  // Case 2: ownKeys trap during provider-result sanitization is observable independently.
  const b = await run('result-ownkeys', (_report, reads) => observe({ summary: 'ok' }, reads, 'result', {
    ownKeys(t) { return Reflect.ownKeys(t); }
  }));
  assert.equal(b.reads.some(x => x.includes('ownKeys')), sha !== SHAS[0]);
  // Case 3: descriptor trap on returned provider result can remove an enumerable summary.
  const c = await run('result-descriptor', (_report, reads) => observe({ summary: 'ok' }, reads, 'result', {
    descriptor(t,k) { if(k === 'summary') return { value: 'ok', writable: true, configurable: true, enumerable: false };
      return Reflect.getOwnPropertyDescriptor(t,k); }
  }));
  assert.equal(c.reads.some(x => x.includes('descriptor:summary')), sha !== SHAS[0]);
  // Case 4: hostile array iterator/filter access on local report produces distinct export outcomes.
  const d = await run('local-filter', (report, reads) => {
    report.cells = observe(report.cells, reads, 'cells', { get(t,k,r) {
      if (k === 'filter') return () => { throw new TypeError('filter trap sentinel'); };
      return Reflect.get(t,k,r);
    } });
    return { summary: 'ok' };
  });
  assert.match(d.markdown.error ?? '', /filter trap sentinel/);
  assert.ok(d.json.sha256);
  // Case 5: a poisoned array iterator affects JSON enumeration differently from Markdown filter.
  const e = await run('local-iterator', (report, reads) => {
    report.cells = observe(report.cells, reads, 'cells', { get(t,k,r) {
      if(k === Symbol.iterator) return function* () { throw new Error('iterator sentinel'); };
      return Reflect.get(t,k,r);
    } });
    return { summary: 'ok' };
  });
  assert.ok(e.json.sha256 && e.markdown.sha256);
  assert.ok(!e.reads.includes('cells.get:Symbol(Symbol.iterator)'));
  console.log(JSON.stringify({ sourceSha: actual, sourceHash: digest(source), cases: rows }, null, 2));
}
