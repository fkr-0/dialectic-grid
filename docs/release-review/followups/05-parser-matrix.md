# Lane05 negative JSON import parser matrix (host only)

- Canonical OCP: `DIALECTIC-GRID-DG05-UI-PARSER-MATRIX-20261120-B-20261120-78CA4B`
- Internal follow-up: `DG05-FU-UI-PARSER-MATRIX-20261120-B1`
- Parent: `DG05-FU-UI-ERROR-SEAM-20261120-B`; see [05-ui-seam.md](05-ui-seam.md).
- Pinned HEAD: `25b4265de3afcd0847f22a4fe389b73e6662857a`.
- Scope: read-only `web/core.mjs`, `web/app.mjs`, tests; this file is the only edited deliverable. No browser, network, production source, or shared test edits.

## Observed matrix

Node `v26.13.1`; fixture is a valid exported 3×3 workspace with an edited cell and two provenance records. Each trial separately executes `JSON.parse(text)` followed by `await GridWorkspace.importDocument(value)`. The live baseline workspace snapshot and chain tip were equal to the pre-trial snapshot/tip in **all 12 trials**.

| Case | Stage | Exact observed outcome |
| --- | --- | --- |
| malformed `{` | parse | `Expected property name or '}' in JSON at position 1 (line 1 column 2)` |
| truncated serialized document | parse | `Unterminated string in JSON at position 1897 (line 1 column 1898)` |
| duplicate schema key, last unsupported | import | `unsupported Dialectic Grid document schema` |
| nonobject `null` | import | `unsupported Dialectic Grid document schema` |
| nonobject `[]` | import | `unsupported Dialectic Grid document schema` |
| nonobject JSON string | import | `unsupported Dialectic Grid document schema` |
| unsupported schema | import | `unsupported Dialectic Grid document schema` |
| missing provenance | import | `provenance must be an array` |
| wrong chain tip | import | `document chain tip does not match immutable provenance` |
| tampered second audit record hash | import | `audit record 2 hash mismatch` |
| valid hash chain but forged grid title | import | `document state does not match immutable provenance replay` |
| unmodified valid control | import | **ACCEPT** |

**Important duplicate-key caveat:** JSON.parse does not reject duplicate object members. A second control with two `schema` members, first unsupported and last `dialectic-grid/web-v2`, was **ACCEPTED**. The first experiment reversed that order and was rejected. This is standard last-member-wins parsing, not evidence that the provenance/replay checks can be bypassed; it *does* mean a no-duplicate-keys grammar is not enforced. An explicit duplicate-key policy needs a raw-JSON/tokenizer boundary before `JSON.parse`, with separately scoped parser ownership.

## Reproduction

From the repository root at the pinned HEAD:

```sh
git rev-parse HEAD
node --test tests/web_core.mjs
node --input-type=module -e 'import {GridWorkspace} from "./web/core.mjs";const w=await GridWorkspace.create({timestamp:"2026-11-20T00:00:00Z"});const d=await w.exportDocument();const raw=JSON.stringify(d).replace(/"schema":"[^"]+"/,s=>JSON.stringify("schema")+":"+JSON.stringify("invalid")+","+s);const v=JSON.parse(raw);console.log("duplicate schema keys:",(raw.match(/"schema":/g)||[]).length,"last value:",v.schema,"import accepted:",!!(await GridWorkspace.importDocument(v)))'
```

Observed: `24/24` existing web core tests pass, `0` failures; duplicate schema keys: `2`, last value: `dialectic-grid/web-v2`, import accepted: `true`.

To reproduce the full matrix, run this single host-only command (test cases are intentionally transient and do not write files):

```sh
node --input-type=module -e 'import {GridWorkspace} from "./web/core.mjs";const b=await GridWorkspace.create({timestamp:"2026-11-20T00:00:00.000Z"});await b.editCell(0,{thesis:"alpha",antithesis:"beta",synthesis:"gamma"},{timestamp:"2026-11-20T00:00:01.000Z"});const d=await b.exportDocument();const j=JSON.stringify(d);const dup=j.replace(/"schema":"[^"]+"/,s=>s+","+JSON.stringify("schema")+":"+JSON.stringify("invalid"));const entries=[["malformed","{"],["truncated",j.slice(0,-17)],["duplicate-schema",dup],["null","null"],["array","[]"],["string",JSON.stringify("test")],["unsupported",JSON.stringify({...d,schema:"unknown"})],["missing-provenance",JSON.stringify({...d,provenance:undefined})],["wrong-tip",JSON.stringify({...d,chainTip:"f".repeat(64)})],["tampered-hash",JSON.stringify({...d,provenance:d.provenance.map((r,i)=>i===1?{...r,hash:"f".repeat(64)}:r)})],["replay-mismatch",JSON.stringify({...d,grid:{...d.grid,title:"forged"}})],["valid",j]];for(const [name,raw] of entries){let phase="parse",result;try{const parsed=JSON.parse(raw);phase="import";await GridWorkspace.importDocument(parsed);result="ACCEPT"}catch(e){result="REJECT "+phase+": "+e.message}console.log(name,result,"baseline="+(JSON.stringify(b.snapshot())===JSON.stringify(d.grid)&&b.chainTip===d.chainTip))}'
```

## Source locations and UI-state analysis

- `web/app.mjs:711-730`: `importGrid()` reads and parses inside `try`, awaits `GridWorkspace.importDocument`, **then** assigns `workspace` at line 719 and resets selection at 720. The `catch` at 725–727 reports `Import rejected: …`; `finally` at 727–729 clears the file input.
- `web/core.mjs:197-205`: schema check (198–199), grid validation (200), `AuditTrail.fromRecords` (201), tip check (202), deterministic replay comparison (203–204), new workspace construction only after all checks (205).
- `web/core.mjs:105-113`: provenance array shape, exact audit fields, hash-chain verification; `148-163`: sequence, predecessor and hash checks.
- `tests/web_core.mjs:45-86`: roundtrip plus state tampering, audit hash tampering, extra record field, wrong tip.
- **UI behavior conclusion (source-derived, not DOM-tested):** every negative case in the matrix throws *before* line 719, so the existing workspace reference and selection cannot be replaced in this handler; its catch displays rejection, finally resets file input, and no render/persist occurs along those rejection paths. The host matrix proves only the parser/core and original baseline instance; it does not simulate DOM storage, selection or handlers. A post-assignment render/persist exception is a different conditional bug addressed in `05-ui-seam.md`.

## Independent follow-ups: explicit ownership proposals

1. **Parser grammar oracle** — Own only `docs/release-review/followups/05-parser-duplicates.md`. Build host-only tests of duplicate nested JSON keys (including provenance and grid), prototype pollution key names, and order permutations; distinguish strict grammar policy from provenance safety. No production edit. Acceptance: reproducible command, input/output transcript, exact validation boundary and proposed parser-owner action.
2. **UI DOM-stub preservation oracle** — Own only `docs/release-review/followups/05-parser-dom-stub.md`. Build an external host-only DOM stub (without committing a shared test), inject file parse/core errors and assert reference, selection, status, input reset and storage write counts. No browser/network or source edits. Acceptance: executable Node harness and observed assertions; distinguish source inference from actual handler execution. App UI owner receives patch proposal.
3. **Replay/tip mutation oracle** — Own only `docs/release-review/followups/05-parser-replay-oracle.md`. Generate independent valid-hash/invalid-replay and invalid-predecessor variants, test `GridWorkspace.importDocument` read-only, verify baseline identity remains intact. No production or shared test changes. Acceptance: commands, outputs, source lines and independent assessment; avoid duplicating the core audit corpus follow-up.

### Follow-up owner patch proposal

UI app owner should guard `web/app.mjs:711-729` with an explicit *commit boundary*. Parsing and core validation errors should retain the existing `Import rejected` status. Once `workspace = imported` succeeds, set a committed flag and report later view/persist errors as `Import applied, but UI update failed`, not as rejected; add host DOM-stub tests for both phases. See exact proposed conditional and analysis export handler proposal in `05-ui-seam.md`. The parser/core owner alone should decide if duplicate member names are forbidden at the raw JSON layer, then add a token-aware parser test; a post-parse object inspection cannot recover duplicates.

No production patch is applied by this independent review.
