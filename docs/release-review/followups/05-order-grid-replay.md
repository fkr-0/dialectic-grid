# Full-grid order and replay qualification — DG05-C1-B-C

- Canonical OCP: `DIALECTIC-GRID-20261120-DG05-C1-B-03-B-20261120-033921`
- Unique task: `DG05-C1-B-C-FU-FULLGRID-REPLAY-20261120-B`
- Parent: `DIALECTIC-GRID-20261120-DG05-C1-B-03-20261120-CD3605`
- HEAD: `25b4265de3afcd0847f22a4fe389b73e6662857a` (exact `git rev-parse HEAD` stdout, exit 0).
- Host-only Node `v26.13.1`; source, sibling reports and Git read-only. The three required files were read before testing.

## Genuine public-API fixture

At timestamp `2026-11-20T00:00:00.000Z`, author `probe`, execute:

1. `GridWorkspace.create({title:"Order replay",rows:1,columns:2,author:"probe",timestamp:t})`
2. `editCell(1,{thesis:"alpha",antithesis:"beta",synthesis:"gamma"},{author:"probe",timestamp:t})`
3. `resize(2,2,{author:"probe",timestamp:t})`
4. `editCell(2,{thesis:"delta",antithesis:"",synthesis:""},{author:"probe",timestamp:t})`

The final grid has 2×2 cells and revision 3, with four genuine audit records. The golden SHA-256 sequence is:

| Record | Golden SHA-256 |
| --- | --- |
| 1 create | `9064152aac162642cf576a6336f3a7ba08c944ef91f259acff8f2c74132765a2` |
| 2 edit | `a4c19fc11c29b6701c2fc7fddfbee58a13d5e05c79a2389ffca05972a4a277df` |
| 3 resize | `903eebcdecade13146f8874b24f04f5563c38114315f9a248b600353bc81b426` |
| 4 edit/tip | `c0a2b95804e75f91ea4c3440494663b6ff98a6f2a5536b0625363c5125847401` |

Hash recomputation independently used Node `createHash("sha256")` over `JSON.stringify({sequence,timestamp,author,description,change,previousHash})`, iterating predecessor hashes and replacing `chainTip` on full-chain changes.

## Observed API matrix

All errors below are the exact `Error.message` from the authenticated host command, exit 0, not an inferred class. `same` means the identical literal error for both.

| Independent mutation | `AuditTrail.fromRecords` | `GridWorkspace.importDocument` |
| --- | --- | --- |
| Baseline | ACCEPT | ACCEPT |
| Reverse top-level audit record fields | ACCEPT | ACCEPT |
| Reverse record 1 `change` fields | `audit record 1 hash mismatch` | same |
| Reverse record 1 `change.grid` fields | `audit record 1 hash mismatch` | same |
| Reverse record 1 `change.grid.cells[0]` fields | `audit record 1 hash mismatch` | same |
| Reverse record 2 `change` fields | `audit record 2 hash mismatch` | same |
| Reverse record 2 edit `before` fields | `audit record 2 hash mismatch` | same |
| Reverse record 2 edit `after` fields | `audit record 2 hash mismatch` | same |
| Reverse record 3 resize `change` fields | `audit record 3 hash mismatch` | same |
| Reverse record 3 resize `before` fields | `audit record 3 hash mismatch` | same |
| Reverse record 3 resize `after` fields | `audit record 3 hash mismatch` | same |
| Reverse only document `grid` fields | ACCEPT | ACCEPT |
| Reverse only document `grid.cells[1]` fields | ACCEPT | ACCEPT |
| Reverse create nested grid/cell keys, fully rehash | ACCEPT | ACCEPT |
| Reverse edit `change`/`before`/`after` keys, fully rehash | ACCEPT | ACCEPT |
| Reverse resize-after fields, fully rehash | ACCEPT | ACCEPT |
| Change only document cell thesis to `OTHER` | ACCEPT | `document state does not match immutable provenance replay` |
| Change edit-after thesis to `OTHER`, fully rehash | ACCEPT | `document state does not match immutable provenance replay` |
| Change edit-before thesis to `OTHER`, fully rehash | ACCEPT | `audit record 2 before-state mismatch` |
| Change resize-before rows to 2, fully rehash | ACCEPT | `audit record 3 resize before-state mismatch` |
| Change create-grid title to `OTHER`, fully rehash | ACCEPT | `document state does not match immutable provenance replay` |
| Change document `chainTip` to 64 `f` characters | ACCEPT | `document chain tip does not match immutable provenance` |

### Golden tips after independent whole-chain recomputation

| Mutation | New final SHA-256 |
| --- | --- |
| create-grid key order | `f181c1fdf0c71c4d2400f2961afb2b53d4d76075a840d272bfaa83f508af01a2` |
| create-cell key order | `005cf700c85a7d68d4a0faf092c275996ae3aa23d9acc1a72c37210866d8f1a1` |
| edit-before key order | `00e923df79944655d01daf51fe615723160b3b9c6a31a6199441ac34720e79b5` |
| edit-after key order | `e27843a115917d21226cf9ecafd9faa3dc93464bb481251b27d149ec8001bc90` |
| resize-after key order | `367220488a7e3a4a777e42a5309b857d5796f20fdfd218b16d6bcb7f5354e029` |
| edit-change key order | `f688debc95c72e8be455e2bb96bdcf56e70d229507db3dee9cf31d1d86cb48d5` |
| edit-after value changed | `06774661736ff504967833bd8e4da831ad6e5c0fcd0c7045f9ad33af8f9f84b6` |
| edit-before value changed | `bb1b05a765ee664bca3bf224bc42a3a7df87298e38b25ac7c5a2ae4a1e8079ed` |
| resize-before rows changed | `ba3fe095bc01b64e44270dab7e2ab5d855e0b8516183d250c16df4d80b395655` |
| create title changed | `9e0886dadf0ca914c3db8cf045a154f41be76e54555aca5f101d18d43dfb725c` |

## Exact source evidence and interpretation

- `web/core.mjs:7-9,68-85`: JSON clone; six fixed outer payload keys; nested `change` keeps JS property order; UTF-8 SHA-256.
- `web/core.mjs:86-165`: exact **field sets** (not outer order), sequence/link/hash verification; `fromRecords` has no grid.
- `web/core.mjs:171-193,207-259`: genuine create/edit/resize records with revisions and before/after values.
- `web/core.mjs:195-205,313-350`: document grid/cell key order is normalized by validation; import first verifies provenance, then tip, then replay and normalized final grid equality.

Thus outer record and document field order is transport-irrelevant. Nested provenance field insertion order **is** part of the v1/v2 hash preimage. Recomputing a whole hash chain makes reordered-but-semantically-equivalent records acceptable; recomputing a semantically altered chain can pass `fromRecords` but fail import on replay. SHA-256 chaining is self-consistency, **not an authorship signature**.

**Compatibility:** Do not sort nested historical provenance keys, normalize Unicode, or replace legacy JSON serialization under current v1/v2 hashes. For a future canonical verifier, introduce versioned hash semantics and retain a v1/v2 verifier; authenticate tips separately if authorship is required.

## Reproduction / exact command and selected stdout

Authenticated `run_workspace_command` at repository root ran `node --input-type=module <<'JS' ... JS`; the inline JS imported the two exported classes plus `node:crypto`, created the four public-API operations, cloned baseline via `structuredClone`, reordered via `Object.fromEntries(Object.entries(value).reverse())`, recomputed whole-chain hashes where indicated, and printed caught `e.message` for both APIs. Both verification commands exited **0**, with no stderr. Selected verbatim stdout:

~~~text
runtime v26.13.1 records 4 baseline-tip c0a2b95804e75f91ea4c3440494663b6ff98a6f2a5536b0625363c5125847401
baseline audit:ACCEPT | import:ACCEPT tip=c0a2b95804e75f91ea4c3440494663b6ff98a6f2a5536b0625363c5125847401
record-top-level audit:ACCEPT | import:ACCEPT tip=c0a2b95804e75f91ea4c3440494663b6ff98a6f2a5536b0625363c5125847401
create-grid-fields audit:audit record 1 hash mismatch | import:audit record 1 hash mismatch tip=c0a2b95804e75f91ea4c3440494663b6ff98a6f2a5536b0625363c5125847401
rehashed-create-grid-order audit:ACCEPT | import:ACCEPT tip=f181c1fdf0c71c4d2400f2961afb2b53d4d76075a840d272bfaa83f508af01a2
grid-value-only audit:ACCEPT | import:document state does not match immutable provenance replay tip=c0a2b95804e75f91ea4c3440494663b6ff98a6f2a5536b0625363c5125847401
rehash-before-value audit:ACCEPT | import:audit record 2 before-state mismatch tip=bb1b05a765ee664bca3bf224bc42a3a7df87298e38b25ac7c5a2ae4a1e8079ed
rehash-resize-before-value audit:ACCEPT | import:audit record 3 resize before-state mismatch tip=ba3fe095bc01b64e44270dab7e2ab5d855e0b8516183d250c16df4d80b395655
~~~

Executable baseline command:

~~~bash
node --input-type=module -e 'import {GridWorkspace,AuditTrail} from "./web/core.mjs";const t="2026-11-20T00:00:00.000Z",w=await GridWorkspace.create({title:"Order replay",rows:1,columns:2,author:"probe",timestamp:t});await w.editCell(1,{thesis:"alpha",antithesis:"beta",synthesis:"gamma"},{author:"probe",timestamp:t});await w.resize(2,2,{author:"probe",timestamp:t});await w.editCell(2,{thesis:"delta",antithesis:"",synthesis:""},{author:"probe",timestamp:t});const d=await w.exportDocument();console.log(d.provenance.map(r=>r.hash));console.log((await AuditTrail.fromRecords(d.provenance)).chainTip);await GridWorkspace.importDocument(d);'
~~~

## Uncertainties and narrow nonduplicate follow-up work

Node v26 only; no cross-language or browser evidence, no invalid byte transport, no collision testing. Existing sibling lanes own array-index enumeration and cross-runtime serialization. The documentation deliverable is **this report**; the separately requested operator dispatch uses three executable prompt inputs, recorded below.

Three independently dispatched follow-up OCP prompt identities, distinct from the sibling work identified at task start:

1. `DG05-REPLAY-FU-REVISION-SHAPE-20261120-A` — real create/edit/resize history; independently rehash edit baseRevision/revision mutations (skip, duplicate, regression), report precise audit/import errors and golden hashes in `docs/release-review/followups/05-replay-revision-shape.md`.
2. `DG05-REPLAY-FU-RESIZE-BOUNDARIES-20261120-B` — real 2×2→1×2 resize after clearing displaced cells; classify valid and rehashed-invalid resize boundary/dimension/drop behavior, complete hashes and error messages in `docs/release-review/followups/05-replay-resize-boundaries.md`.
3. `DG05-REPLAY-FU-STRUCTURAL-EXTRAS-20261120-C` — add unknown keys in nested create/edit/resize payloads, cells and outer audit records; rehash where valid; compare verification/replay/export field normalization with exact stdout and hashes in `docs/release-review/followups/05-replay-structural-extras.md`.

Each requires pinned HEAD, host-only source read-only, no Git/network/CI/merge/push/deploy/device/browser UI mutation, exact independent ownership, operator receipt, and verbatim propagation of the parent mandatory recursive delegation and special campaign contract.

### Operator dispatch evidence (2026-11-21)

The three independent follow-ups were admitted and sent using the canonical operator. Delivery is **not** worker completion; their reports and checkpoints remain subject to review.

~~~text
command: chatgpt-ops run agent-prompts/dg05-replay-revision-shape-20261121.md agent-prompts/dg05-replay-resize-boundaries-20261121.md agent-prompts/dg05-replay-structural-extras-20261121.md --project dialectic-grid --priority 75
exitCode: 0
stdout:
sent d61c3 DG05-REPLAY-FU-REVISION-SHAPE-20261120-A -> running
sent 78696 DG05-REPLAY-FU-RESIZE-BOUNDARIES-20261120-B -> running
sent 26d44 DG05-REPLAY-FU-STRUCTURAL-EXTRAS-20261120-C -> running
~~~

The three uniquely identified executable prompt files are in `agent-prompts/` as operator inputs, distinct from the report deliverable. The independent 2026-11-21 public-API baseline rerun returned exit 0 and exactly the four golden hashes and final tip shown above. No source or sibling report was changed.
