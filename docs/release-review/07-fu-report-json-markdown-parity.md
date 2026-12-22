# DG07 report sink: JSON/Markdown parity (2026-11-20)

- OCP: `DIALECTIC-GRID-DG07-REPORT-SINK-FU-JSON-MARKDOWN-PARITY-2026112-20261120-AE2EE8`
- Unique review identity: `DG07-REPORT-SINK-FU-JSON-MARKDOWN-PARITY-20261120-A`
- Parent: `DIALECTIC-GRID-DG07-DUAL-FU-REPORT-SINK-20261120-C-20261120-008D9A`
- Isolated worktree: `/home/user/.ws-bridge/worktrees/dialectic-grid-05a2490c` at `25b4265de3afcd0847f22a4fe389b73e6662857a`
- Compared immutable Git objects `25b4265` and `7f07e44`; neither source tree edited.
- Execution: HOST-only Node.js; synthetic transports, no network or browser.

## Observed source boundaries

| Boundary | Baseline 25b4265 | Implementation 7f07e44 |
|---|---|---|
| Transport accessor | `web/analysis.mjs:627` calls `response.json()` | `web/analysis.mjs:638-642` prefers `response.text()`, otherwise `response.json()` |
| Accepted advisory | `web/analysis.mjs:520-523` | `web/analysis.mjs:525-528` |
| Schema allowlist and normalized arrays | `web/analysis.mjs:466-479` (offset ~-5) | `web/analysis.mjs:466-479` |
| JSON sink | `web/analysis.mjs:643-646` | `web/analysis.mjs:657-660` |
| Markdown sink | `web/analysis.mjs:648-730` | `web/analysis.mjs:662-744` |
| UI exports | `web/app.mjs:459-468` | `web/app.mjs:459-468` |

The candidate's transport **does not merge** conflicting valid `text()` and `json()` bodies. Once one accessor wins, `analyzeGrid` installs its sanitized result in `report.semanticProvider`; both export functions consume that same report. JSON uses `JSON.stringify(report)`. Markdown emits the semantic summary once and emits each nonempty advisory array in a named subsection with one bullet per item, objects rendered by `JSON.stringify`.

## Deterministic evidence

Two complete, schema-valid advisories were constructed:
`TEXT_SUMMARY` and `JSON_SUMMARY`, each with distinct strings and objects in all five arrays (`unsupportedClaims`, `fallacies`, `counterarguments`, `evidenceAssessment`, `strengtheningSuggestions`). Eight deterministic case repetitions alternate which valid summary is returned by the two accessor methods; every assertion checks accessor counts, selected semantic summary, JSON identity, exactly-one Markdown summary, absence of the losing summary, exactly-one subsection per nonempty array, and every object/string present in Markdown.

Observed command/result:

```text
node --input-type=module <<'JS'   # self-contained harness below
...
JS
25b4265 parity=8/8 textCalls=0 jsonCalls=8
7f07e44 parity=8/8 textCalls=8 jsonCalls=0
TOTAL 16/16 PASS
```

Reproducible self-contained harness (run at repository root; no files written):

```javascript
import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
const keys=['unsupportedClaims','fallacies','counterarguments','evidenceAssessment','strengtheningSuggestions'];
const fixture=(tag)=>({summary:tag+'_SUMMARY',...Object.fromEntries(keys.map((key,i)=>[key,[{label:tag+'_'+key,score:i},tag+'_STRING_'+key]]))});
const A=fixture('TEXT'), B=fixture('JSON');
const snap={title:'X',rows:1,columns:1,revision:0,cells:[{thesis:'All arguments are valid.',antithesis:'Some are false.',synthesis:'Test both.'}]};
for(const rev of ['25b4265','7f07e44']) {
  const source=execFileSync('git',['show',rev+':web/analysis.mjs']);
  const mod=await import('data:text/javascript;base64,'+source.toString('base64'));
  let pass=0;
  for(let n=0;n<8;n++) {
    const t=n%2?B:A, j=n%2?A:B;
    const wrap=x=>({choices:[{message:{content:JSON.stringify(x)}}]});
    let tc=0,jc=0;
    const response={ok:true,text:async()=>{tc++;return JSON.stringify(wrap(t))},json:async()=>{jc++;return wrap(j)}};
    const provider=mod.createOpenAICompatibleProvider({endpoint:'https://example.invalid/v1',model:'fake',fetchImpl:async()=>response});
    const report=await mod.analyzeGrid(snap,{provider,now:()=> 'fixed'});
    const expected=rev==='25b4265'?j:t;
    const json=JSON.parse(mod.analysisReportToJson(report)), md=mod.analysisReportToMarkdown(report);
    assert.deepEqual(json.semanticProvider,report.semanticProvider);
    assert.equal(report.semanticProvider.summary,expected.summary);
    assert.equal(md.split(expected.summary).length-1,1);
    assert.equal(md.includes((rev==='25b4265'?t:j).summary),false);
    for(const key of keys) {
      assert.equal(md.split('### '+key+'\n').length-1,1);
      for(const x of expected[key])
        assert.ok(md.includes(typeof x==='string'?x:JSON.stringify(x)));
    }
    assert.equal(tc,rev==='25b4265'?0:1);
    assert.equal(jc,rev==='25b4265'?1:0);
    pass++;
  }
  console.log(rev+' parity='+pass+'/8 textCalls='+(rev==='25b4265'?0:8)+' jsonCalls='+(rev==='25b4265'?8:0));
}
```

Additional command: `node --test tests/web_core.mjs` on the pinned baseline: **24 tests, 24 passed, 0 failed**. An exploratory ten-case pass initially reported baseline 8/10 because two assertions incorrectly expected headings for **empty** arrays. Those are harness expectation errors, not exporter exceptions: Markdown intentionally skips empty arrays (`web/analysis.mjs:732-733` candidate; baseline :719). The corrected eight-case matrix above is fully green.

## Observed vs inferred

**Observed:** Baseline calls `json()` eight times and never `text()`; candidate calls `text()` eight times and never `json()`. When the two methods represent different *valid* messages, the selected `semanticProvider.summary` differs across revisions. In each revision JSON and Markdown agree with the selected accessor result, including all five populated advisory arrays. No duplication of nonempty array sections observed.

**Observed limitation:** Empty advisory arrays exist in JSON but are omitted in Markdown, so strict field-presence parity is **not** guaranteed. Markdown also exposes human-readable strings without a reversible structured contract; this audit checks visibility of values, not Markdown-to-JSON reconstruction.

**Inference:** The divergent summary is a precedence change, not evidence of an intra-report race. Whether a real HTTP response can expose different values through both accessor methods depends on the transport; browser-native Response bodies are one-shot and this fixture is specifically a dual-capability test object.

## Neighboring OCP inspection and follow-up boundaries

Before proposing children, `chatgpt-ops ps --project dialectic-grid --json` showed already assigned work including `DG07-REPORT-SINK-FU-HISTORY-IDENTITY`, `DG07-JSON-WIRE-NORMALIZATION`, `DG07-DUAL-FU-GETTER-BOUND`, transport Unicode parity, and DG05 export tasks. Follow-ups must avoid those scopes.

Suggested nonoverlapping follow-ups:
1. **Markdown semantic heading injection:** Valid advisory strings containing Markdown headings, list starts and fence delimiters; verify human interpretation without claiming structural equivalence.
2. **Empty-array disclosure parity:** Review whether Markdown should explicitly show all five empty advisory sections; report only, no implementation edits.
3. **Scalar display fidelity:** Arrays containing allowed numbers/booleans/null and shallow structured objects; test Markdown visibility and non-reversible type encoding without touching transport accessors.

## Canonical operator follow-ups (observed receipts)

Invoked `chatgpt-ops run .ws-bridge/evidence/heading-injection.md .ws-bridge/evidence/empty-array.md .ws-bridge/evidence/scalar-fidelity.md --project dialectic-grid`, after inspecting existing OCP work.

- **Delivered:** `DG07-REPORT-MD-HEADING-INJECTION-20261120-A` -> operator ref `cc972`, state `running`.
- **Blocked (operator fail-closed):** `DIALECTIC-GRID-EMPTY-ARRAY-20261120-957DFA` and `DIALECTIC-GRID-SCALAR-FIDELITY-20261120-8F8278`. Exact failure for each: `ABC RPC remote error: fleet chatgpt/0 requires 1 safe target removals to heal window 774437957 but only 0 non-active targets are proven recyclable; refusing destructive mutation`.
- Three preserved prompt artifacts (no manual browser retry): `.ws-bridge/evidence/heading-injection.md` SHA256 `f244cc9b9afc11995cde05f514de9480d6f5d0f42f061b42643bde9d7900e70b`; `.ws-bridge/evidence/empty-array.md` SHA256 `957dfaaa0342ec1ea084005e58b74a352f3ba0b070a304a90ea7119d044c21d7`; `.ws-bridge/evidence/scalar-fidelity.md` SHA256 `8f8278915257dac73b4dec95a50536e1016c05b3b0bd6a342eb67aa20e626317`.
- Only one of three sends was confirmed; the two refused sends must be reconciled by the operator after safe fleet capacity is available. No forced cleanup, replacement dispatch, or alternate browser route attempted.

No implementation edit, browser/GPU/npm/network Git/device/deploy/CI/release action was performed.
