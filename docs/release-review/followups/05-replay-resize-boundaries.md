# DG05 replay resize boundaries — host-only falsification

- OCP: `DIALECTIC-GRID-DG05-REPLAY-RESIZE-BOUNDARIES-20261121-20261121-7490D2`
- Unique owner: `DG05-REPLAY-FU-RESIZE-BOUNDARIES-20261120-B`
- Parent: `DIALECTIC-GRID-20261120-DG05-C1-B-03-B-20261120-033921`
- Pinned HEAD: `25b4265de3afcd0847f22a4fe389b73e6662857a` (verified by `git rev-parse HEAD`, stdout exactly that SHA followed by newline, exit 0).
- Runtime: Node `v26.13.1`; read `web/core.mjs` and `docs/release-review/followups/05-order-grid-replay.md` before tests; no source edits, Git mutation, network, browser or device operation.

## Real public-API fixture

Fixed timestamp `2026-11-20T00:00:00.000Z`, author `probe`:

1. `GridWorkspace.create({title:"Resize boundaries",rows:2,columns:2,author:"probe",timestamp:t})`
2. `editCell(0,{thesis:"keep",antithesis:"",synthesis:""},opts)` (retained)
3. `editCell(2,{thesis:"drop",antithesis:"",synthesis:""},opts)` (displaced)
4. Try `resize(1,2,opts)`; correctly throws `cannot shrink grid across non-empty cells; clear or move those cells first`. This rejected call creates no record.
5. `editCell(2,{thesis:"",antithesis:"",synthesis:""},opts)`
6. `resize(1,2,opts)`
7. `editCell(1,{thesis:"after",antithesis:"",synthesis:""},opts)`
8. `exportDocument()`: final 1×2, revision 5, six records. Independent rehash uses Node `createHash("sha256")` of the exact six-field `JSON.stringify` preimage and recursively updates `previousHash` and `chainTip`.

Golden record hashes in order (unmodified fixture):

1. `0438b926731a2f4bf1c0a9cee4d015972e5a9bb44b1d22d921335b4f830096b9`
2. `04ca4bd22a62b2cc09574fcdd7f12271b7778ebad82da478e923a25f16cc5ba3`
3. `a2cd34790a04649212283da1c2b794826d3b943be7cdd48739f101acf528a75c`
4. `a91113086c97bbf3bfaca658371638ce0a4317a631d7b0a1c06f1a5f27753638`
5. `f3770c5b5348e42331960002648ed5284b81c18ac8fc7724ddc104b310aa99a0`
6. `39a2568db88b841bb9ab4a6ddfc3560987551a588368e4c0af4bd4c5a8eaa383` (golden chain tip)

## Observed matrix (verbatim stdout; command exit 0)

The separate `audit` and `import` values are actual `AuditTrail.fromRecords(d.provenance)` and `GridWorkspace.importDocument(d)` results, not inferred. Every case except `unhashed-nonempty` recomputes the *entire* chain, including the final tip. Each row is an independent clone of the exported real fixture.

~~~text
node v26.13.1 live-reject cannot shrink grid across non-empty cells; clear or move those cells first
golden ["0438b926731a2f4bf1c0a9cee4d015972e5a9bb44b1d22d921335b4f830096b9","04ca4bd22a62b2cc09574fcdd7f12271b7778ebad82da478e923a25f16cc5ba3","a2cd34790a04649212283da1c2b794826d3b943be7cdd48739f101acf528a75c","a91113086c97bbf3bfaca658371638ce0a4317a631d7b0a1c06f1a5f27753638","f3770c5b5348e42331960002648ed5284b81c18ac8fc7724ddc104b310aa99a0","39a2568db88b841bb9ab4a6ddfc3560987551a588368e4c0af4bd4c5a8eaa383"] size 1x2 revision 5
valid-shrink audit="ACCEPT" import="ACCEPT" tip=39a2568db88b841bb9ab4a6ddfc3560987551a588368e4c0af4bd4c5a8eaa383
drop-nonempty audit="ACCEPT" import="cannot shrink grid across non-empty cells; clear or move those cells first" tip=b10fbbeaf9f24ea61e0854a53ced63d21ae906e8cd2fcbbce7eb85a4bcdcce9c
after-rows-zero audit="ACCEPT" import="audit record 5 resize after rows must be an integer 1..24" tip=ce436e0c172548433e9775a6afab77099561990ff58be597ac54975d67cd8245
after-rows-fraction audit="ACCEPT" import="audit record 5 resize after rows must be an integer 1..24" tip=de2d6d6e10ba1a955850205e31002684973f6a6e80fbf1975203cf99aa586fdf
after-columns-nan audit="ACCEPT" import="audit record 5 resize after columns must be an integer 1..24" tip=a672a5468818e6c4f27bb2eb7187eb07e6f9e1d6148f9df31cb5f3a58c9d7287
after-columns-overflow audit="ACCEPT" import="audit record 5 resize after columns must be an integer 1..24" tip=bf203e0f2d8cc0eac0a4d89b2df9a3dfe15b676a41c5a85d06c8239a114147d0
after-rows-huge audit="ACCEPT" import="audit record 5 resize after rows must be an integer 1..24" tip=0b14858ef67134eab8e153036f88f2b03d8e243209ac035c8e59adce051bdac2
after-rows-string audit="ACCEPT" import="audit record 5 resize after rows must be an integer 1..24" tip=f9630c0541f9c6421f2a221327bcddad9817ba0eeb32f743446497cda01140a7
before-rows-zero audit="ACCEPT" import="audit record 5 resize before rows must be an integer 1..24" tip=c8d2ebbe8ea814e66f674972e1e31085660197de0873f6118312ecbbc670ead8
before-rows-mismatch audit="ACCEPT" import="audit record 5 resize before-state mismatch" tip=adc1a99fc15756a68b04ab361aa0509ec320f1fe8fcbc951ee84a23d1df667b9
before-cols-mismatch audit="ACCEPT" import="audit record 5 resize before-state mismatch" tip=6f5bca85d49ba6e6990fb1d33d126931e1da25e6f2682269eb6a6c26a6f88ee0
before-extra-key audit="ACCEPT" import="audit record 5 resize before fields are invalid" tip=34888e2f7581505002d4045cdf2ee6cd646322ad8263f2fddbaadee84db457a1
after-extra-key audit="ACCEPT" import="audit record 5 resize after fields are invalid" tip=57db0344475910bd54eb0b533c4968ca1eff5b2ee637857b2d47c592fa5dd54a
resize-before-edit-mutation audit="ACCEPT" import="document state does not match immutable provenance replay" tip=39670017981194ddd3897e0f3b1532c17102d1a5486121d257f197e00b862a0b
resize-after-edit-mutation audit="ACCEPT" import="document state does not match immutable provenance replay" tip=69f776ea3081bb3dae83dde4752f8784f270d86f7085f1babde9625db6c9345c
document-rows-mismatch audit="ACCEPT" import="grid cell count does not match dimensions" tip=39a2568db88b841bb9ab4a6ddfc3560987551a588368e4c0af4bd4c5a8eaa383
schema-v1 audit="ACCEPT" import="legacy web-v1 documents cannot contain resize-grid provenance" tip=39a2568db88b841bb9ab4a6ddfc3560987551a588368e4c0af4bd4c5a8eaa383
unhashed-nonempty audit="audit record 4 hash mismatch" import="audit record 4 hash mismatch" tip=39a2568db88b841bb9ab4a6ddfc3560987551a588368e4c0af4bd4c5a8eaa383
~~~

Note `after-columns-nan` deliberately assigns **null** to emulate JSON round-trip of `NaN`; no actual NaN is inserted. `after-rows-huge` assigns `Number.MAX_SAFE_INTEGER` (9007199254740991), not Infinity.

## Reproduction

Run from repository root using the following complete command, which imports the *actual* exported public classes:

~~~bash
node --input-type=module <<'JS'
import {GridWorkspace,AuditTrail} from "./web/core.mjs";
import {createHash} from "node:crypto";
const t="2026-11-20T00:00:00.000Z",opts={author:"probe",timestamp:t};
const w=await GridWorkspace.create({title:"Resize boundaries",rows:2,columns:2,...opts});
await w.editCell(0,{thesis:"keep",antithesis:"",synthesis:""},opts);
await w.editCell(2,{thesis:"drop",antithesis:"",synthesis:""},opts);
let liveError;try{await w.resize(1,2,opts)}catch(e){liveError=e.message}
await w.editCell(2,{thesis:"",antithesis:"",synthesis:""},opts);
await w.resize(1,2,opts);
await w.editCell(1,{thesis:"after",antithesis:"",synthesis:""},opts);
const base=await w.exportDocument();
console.log("node",process.version,"live-reject",liveError);
console.log("golden",JSON.stringify(base.provenance.map(r=>r.hash)),"size",base.grid.rows+"x"+base.grid.columns,"revision",base.grid.revision);
const digest=(r)=>createHash("sha256").update(JSON.stringify({sequence:r.sequence,timestamp:r.timestamp,author:r.author,description:r.description,change:r.change,previousHash:r.previousHash})).digest("hex");
function rehash(d){let prev="0".repeat(64);for(const r of d.provenance){r.previousHash=prev;r.hash=digest(r);prev=r.hash}d.chainTip=prev}
async function test(label,fn,{rehashAll=true}={}){const d=structuredClone(base);fn(d);if(rehashAll)rehash(d);let a="ACCEPT",i="ACCEPT";try{await AuditTrail.fromRecords(d.provenance)}catch(e){a=e.message}try{await GridWorkspace.importDocument(d)}catch(e){i=e.message}console.log(label,"audit="+JSON.stringify(a),"import="+JSON.stringify(i),"tip="+d.chainTip)}
const rz=d=>d.provenance[4].change;
await test("valid-shrink",()=>{});
await test("drop-nonempty",d=>{d.provenance[3].change.after.thesis="drop"});
await test("after-rows-zero",d=>{rz(d).after.rows=0});
await test("after-rows-fraction",d=>{rz(d).after.rows=1.5});
await test("after-columns-nan",d=>{rz(d).after.columns=null});
await test("after-columns-overflow",d=>{rz(d).after.columns=25});
await test("after-rows-huge",d=>{rz(d).after.rows=Number.MAX_SAFE_INTEGER});
await test("after-rows-string",d=>{rz(d).after.rows="1"});
await test("before-rows-zero",d=>{rz(d).before.rows=0});
await test("before-rows-mismatch",d=>{rz(d).before.rows=1});
await test("before-cols-mismatch",d=>{rz(d).before.columns=1});
await test("before-extra-key",d=>{rz(d).before.extra=1});
await test("after-extra-key",d=>{rz(d).after.extra=1});
await test("resize-before-edit-mutation",d=>{d.provenance[1].change.after.thesis="OTHER"});
await test("resize-after-edit-mutation",d=>{d.provenance[5].change.after.thesis="OTHER"});
await test("document-rows-mismatch",d=>{d.grid.rows=2});
await test("schema-v1",d=>{d.schema="dialectic-grid/web-v1"});
await test("unhashed-nonempty",d=>{d.provenance[3].change.after.thesis="drop"},{rehashAll:false});
JS
~~~

**Exact command exit:** 0, no stderr. The stdout block above is complete.

## Source anchoring and assessment

- `web/core.mjs:15-19,34-41`: all dimensions must be integer 1..24, independently checked for before and after; exact two-field shape.
- `web/core.mjs:44-61`: relocated cells use row-major coordinates; out-of-bounds non-empty cells reject shrink; blank cells can be dropped.
- `web/core.mjs:68-85,86-165`: chained hashes cover six outer audit fields; verification is purely record structure/link/preimage integrity, **not semantic grid replay**.
- `web/core.mjs:171-193,207-259`: genuine create, edit, resize and live mutation behavior.
- `web/core.mjs:195-205,313-350`: import validates final document, chain, web-v2 replay revision/resize semantics, and exact final state; web-v1 cannot replay resize.
- The unchanged `05-order-grid-replay.md` sibling separately covers nested key-order and general before-state mismatch; this report covers dropped-cell and dimensional resize boundaries only.

**Compatibility recommendation:** Keep historical v1/v2 JSON hash preimages unchanged and continue rejecting legacy v1 resize. Treat `AuditTrail.fromRecords` as chain-integrity only; require full `GridWorkspace.importDocument` or an explicitly exported semantic replay verifier before accepting provenance as authoritative. Continue enforcing the 1..24 bound before any allocation, including proposed cross-runtime loaders.

**Uncertainty:** Tests are host-only Node v26; no browser, other JS engines, non-JSON numeric wire values, malicious authorship signature, or exhaustive overflow search. Since an oversized side is rejected before multiplication, no multiplication overflow was observed on the supported path.

## Nonduplicate, narrower follow-up prompts (operator dispatch pending)

These are proposed independent verification seams distinct from the existing revision-shape, structural-extras and general order-grid lanes. Only this report path is authorized for writes; creating three additional prompt files in `agent-prompts/` would violate the explicit **ONLY write report** ownership restriction. To perform actual `chatgpt-ops run`, those files need explicit task-scoped exception or existing catalog IDs. No unverified dispatch is claimed.

1. `DG05-RESIZE-FU-ROW-MAJOR-20261121-A`: read-only public API fixture with 3×3→2×2 and 2×3→3×2; independently prove row-major preserved-cell coordinate correspondence vs accidental linear-index copy, with asymmetric sentinel values; own only `docs/release-review/followups/05-resize-coordinate-preservation.md`; hash/tip evidence and separate audit/import results; host only.
2. `DG05-RESIZE-FU-EDGE-COERCION-20261121-B`: test `NaN`, `Infinity`, `-0`, `BigInt`, proxy/object dimensions at live API and JSON round-trip separately, including clone/serialization error classes; own only `docs/release-review/followups/05-resize-numeric-coercion.md`; exact command/stdout/exit and preflight allocations; host only.
3. `DG05-RESIZE-FU-REPLAY-ROLLBACK-20261121-C`: test failed shrink does not append audit or mutate revision/tip, then successful clear-shrink and no-op resize; test rehashed prior edit and resize after-state deviation independently; own only `docs/release-review/followups/05-resize-transactionality.md`; exact public API traces, hashes, audit/import classifications; host only.

All follow-ups require the pinned HEAD, no source edits, no Git mutations, no CI/merge/push/deploy, no browser UI or device actions, independent ownership/claims, and final exact OCP checkpoint. Each child must inherit unchanged the original **MANDATORY RECURSIVE DELEGATION CONTRACT** and **SPECIAL CAMPAIGN RULE** included in the dispatch prompt, but must not recurse into duplicate low-value tasks solely to satisfy a count.
