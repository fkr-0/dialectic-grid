# DG05 multi-record chain tamper and replay falsification

- Canonical OCP: `DIALECTIC-GRID-20261120-DG05-C1-B-02-20261120-CBEB26`
- Unique identity: `DG05-C1-B-FU-MULTIRECORD-20261120-B`
- Parent: `DIALECTIC-GRID-02-CHAIN-TAMPER-MATRIX-20261120-57B7AA`
- Pinned HEAD: `25b4265de3afcd0847f22a4fe389b73e6662857a` (observed via `git rev-parse HEAD`)
- Runtime: Node.js v26.13.1; host-only, repository source untouched.
- Input baseline: five records: create 1×2 (revision 0), edit cell 0, resize 2×2, edit cell 3, resize 2×3 (revision 4). Fixed timestamp `2026-11-20T00:00:00Z`; author `probe`.
- Baseline exported via `GridWorkspace.exportDocument()`, copied using `structuredClone`. Hash recomputation uses Node `createHash("sha256")` on the ordered six-field JSON payload from the source; for full rechain, recompute each mutated record and every successor's `previousHash` and `hash`, then set document `chainTip`.

## Exact reproduction command

Run in `/home/user/code/dialectic-grid`. The full bounded command is reproduced below and does not write files:

~~~bash
node --input-type=module -e '
import {createHash} from "node:crypto";
import {GridWorkspace,AuditTrail} from "./web/core.mjs";
const o={author:"probe",timestamp:"2026-11-20T00:00:00Z"};
const w=await GridWorkspace.create({rows:1,columns:2,...o});
await w.editCell(0,{thesis:"alpha",antithesis:"",synthesis:""},o);
await w.resize(2,2,o);
await w.editCell(3,{thesis:"omega",antithesis:"",synthesis:""},o);
await w.resize(2,3,o);
const b=await w.exportDocument();
const h=r=>createHash("sha256").update(JSON.stringify({
  sequence:r.sequence,timestamp:r.timestamp,author:r.author,
  description:r.description,change:r.change,previousHash:r.previousHash
})).digest("hex");
const fix=(x,start=0)=>{
  for(let i=start;i<x.provenance.length;i++){
    if(i)x.provenance[i].previousHash=x.provenance[i-1].hash;
    x.provenance[i].hash=h(x.provenance[i]);
  }
  x.chainTip=x.provenance.at(-1).hash;
};
const t=[
 ["baseline",x=>{}],
 ["create-raw",x=>x.provenance[0].change.grid.title="bad"],
 ["create-hash-only",x=>{x.provenance[0].change.grid.title="bad";x.provenance[0].hash=h(x.provenance[0])}],
 ["create-full-chain",x=>{x.provenance[0].change.grid.title="bad";fix(x)}],
 ["create-full-chain-and-grid",x=>{x.provenance[0].change.grid.title="bad";x.grid.title="bad";fix(x)}],
 ["edit-raw",x=>x.provenance[1].change.after.thesis="bad"],
 ["edit-hash-only",x=>{x.provenance[1].change.after.thesis="bad";x.provenance[1].hash=h(x.provenance[1])}],
 ["edit-full-chain",x=>{x.provenance[1].change.after.thesis="bad";fix(x,1)}],
 ["edit-full-chain-and-grid",x=>{x.provenance[1].change.after.thesis="bad";x.grid.cells[0].thesis="bad";fix(x,1)}],
 ["resize-before",x=>{x.provenance[2].change.before.columns=3;fix(x,2)}],
 ["resize-after",x=>{x.provenance[2].change.after.columns=3;fix(x,2)}],
 ["resize-revision",x=>{x.provenance[2].change.baseRevision=99;fix(x,2)}],
 ["edit-before",x=>{x.provenance[3].change.before.thesis="bad";fix(x,3)}],
 ["link-raw",x=>x.provenance[3].previousHash="f".repeat(64)],
 ["link-hash-only",x=>{x.provenance[3].previousHash="f".repeat(64);x.provenance[3].hash=h(x.provenance[3])}],
 ["link-suffix",x=>{x.provenance[3].previousHash="f".repeat(64);x.provenance[3].hash=h(x.provenance[3]);fix(x,4)}],
 ["last-resize",x=>{x.provenance[4].change.after.columns=4;fix(x,4)}],
 ["tip-only",x=>x.chainTip="f".repeat(64)]
];
console.log("BASE",b.provenance.length,b.grid.rows,b.grid.columns,b.grid.revision);
for(const [name,fn] of t){
 let x=structuredClone(b);fn(x);let out=[];
 for(const [label,run] of [
   ["audit",()=>AuditTrail.fromRecords(x.provenance)],
   ["import",()=>GridWorkspace.importDocument(x)]
 ])try{await run();out.push(label+":ACCEPT")}
 catch(e){out.push(label+":"+e.message)}
 console.log(name+" | "+out.join(" | "));
}
'
~~~

## Observed output (exit 0)

~~~text
BASE 5 2 3 4
baseline | audit:ACCEPT | import:ACCEPT
create-raw | audit:audit record 1 hash mismatch | import:audit record 1 hash mismatch
create-hash-only | audit:audit record 2 predecessor hash mismatch | import:audit record 2 predecessor hash mismatch
create-full-chain | audit:ACCEPT | import:document state does not match immutable provenance replay
create-full-chain-and-grid | audit:ACCEPT | import:ACCEPT
edit-raw | audit:audit record 2 hash mismatch | import:audit record 2 hash mismatch
edit-hash-only | audit:audit record 3 predecessor hash mismatch | import:audit record 3 predecessor hash mismatch
edit-full-chain | audit:ACCEPT | import:document state does not match immutable provenance replay
edit-full-chain-and-grid | audit:ACCEPT | import:ACCEPT
resize-before | audit:ACCEPT | import:audit record 3 resize before-state mismatch
resize-after | audit:ACCEPT | import:audit record 5 resize before-state mismatch
resize-revision | audit:ACCEPT | import:audit record 3 revision chain is invalid
edit-before | audit:ACCEPT | import:audit record 4 before-state mismatch
link-raw | audit:audit record 4 predecessor hash mismatch | import:audit record 4 predecessor hash mismatch
link-hash-only | audit:audit record 4 predecessor hash mismatch | import:audit record 4 predecessor hash mismatch
link-suffix | audit:audit record 4 predecessor hash mismatch | import:audit record 4 predecessor hash mismatch
last-resize | audit:ACCEPT | import:document state does not match immutable provenance replay
tip-only | audit:ACCEPT | import:document chain tip does not match immutable provenance
~~~

## Interpretation with source citations

1. **Selective rehash fails closed.** The first record hash and predecessor link are checked in index order, so recomputing only record 1 causes record 2's predecessor mismatch; recomputing only record 2 causes record 3's mismatch (`web/core.mjs:148-163`). Altering any intermediate `previousHash` to an arbitrary value cannot be legitimized even by recomputing that record and later suffix, because the verifier compares it to its actual predecessor.
2. **Full rechain makes hash-valid but replay-invalid histories.** `AuditTrail.fromRecords` accepts rehashed create/edit/resize changes, because it has no grid state or replay layer (`web/core.mjs:100-114,148-163`). `GridWorkspace.importDocument` checks chain tip and replays against the document grid (`web/core.mjs:197-205`).
3. **Semantic failure points:** resize `before` dimensions are compared with current dimensions, resize revision links must increment, and edit `before` cells must equal the replayed state (`web/core.mjs:313-350`). An amended resize after-state can be detected by a *later* resize before-state (record 5 in this fixture).
4. **Complete rewriting can pass:** if the attacker rewrites a change, rehashes all affected successors, replaces the outer tip, and updates the materialized grid consistently, both APIs accept. The hash chain is internally verifiable but not independently authenticated; it needs an external trusted tip or signature for adversarial provenance. See also `docs/release-review/followups/05-unicode-tamper-matrix.md`.
5. **Preimage dependence:** `canonicalAuditPayload` serializes six fixed-order top-level keys, but retains nested change key order; hashes are computed over UTF-8 text (`web/core.mjs:68-84`). The test's Node hashing matches the source preimage order.

## Compatibility and uncertainty

- Preserve existing v1/v2 hash preimages and replay semantics. Do not silently reorder nested keys or normalize text; version any future canonicalization change.
- Do not weaken replay checks to accept a hash-valid record sequence without checking revision, before-state, resize semantics and materialized document state.
- This exercises five records and eighteen deterministic scenarios on one Node runtime; it is not exhaustive for invalid cell shapes, exceptions during shrink, unknown kinds, large histories, other JavaScript engines or hostile JSON transport. No independent signature or anchored tip was tested.
- Narrow follow-ups: (A) adversarial shrink/clear sequence with a rehashed resize crossing a populated cell; (B) malformed create-grid records and impossible initial revisions, full rechain; (C) Unicode nested-key/JSON serialization parity after multiple records, separating hash validity from replay. Assign distinct ownership and preserve host-only read-only-source boundaries.
