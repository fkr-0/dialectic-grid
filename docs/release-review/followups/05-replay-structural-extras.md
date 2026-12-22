# DG05 replay structural extras — independent qualification

Canonical OCP: `DIALECTIC-GRID-DG05-REPLAY-STRUCTURAL-EXTRAS-20261121-20261121-0DE041`. Unique field ID: `DG05-REPLAY-FU-STRUCTURAL-EXTRAS-20261120-C`. Parent: `DIALECTIC-GRID-20261120-DG05-C1-B-03-B-20261120-033921`.

Pinned **and verified** HEAD `25b4265de3afcd0847f22a4fe389b73e6662857a` (git rev-parse HEAD, exit 0). Node `v26.13.1`. Read `web/core.mjs` and `docs/release-review/followups/05-order-grid-replay.md` before tests. Host only, no network, device, Git mutation or UI. Existing untracked paths preserved. Exclusive report path claim `b6370213-f79d-47f9-b943-66ac311ab4c0`.

## Real API fixture and reproduction

Timestamp `2026-11-20T00:00:00.000Z`, author `probe`. Call actual `GridWorkspace.create({title:"Order replay",rows:1,columns:2,author:"probe",timestamp:t})`; then `editCell(1,{thesis:"alpha",antithesis:"beta",synthesis:"gamma"},{author:"probe",timestamp:t})`, `resize(2,2,{author:"probe",timestamp:t})`, `editCell(2,{thesis:"delta",antithesis:"",synthesis:""},{author:"probe",timestamp:t})`, and `exportDocument()`.

For every case below, `structuredClone` the golden document, add one enumerable `x_unknown:42` field at the named position, and for mutations *within change* recompute the entire audit hash chain using:

```js
import { createHash } from "node:crypto";
const sha = r => createHash("sha256").update(JSON.stringify({
  sequence:r.sequence, timestamp:r.timestamp, author:r.author,
  description:r.description, change:r.change, previousHash:r.previousHash
})).digest("hex");
let previous="0".repeat(64);
for(const r of d.provenance) {
  r.previousHash=previous; r.hash=sha(r); previous=r.hash;
}
d.chainTip=previous;
```

Document-only and outer audit-record extras retain golden hashes. Test `await AuditTrail.fromRecords(d.provenance)` and `await GridWorkspace.importDocument(d)`. For accepted imports, `await imported.exportDocument()` checks whether the named extra remains. This is the exact algorithm run through authenticated `run_workspace_command` with `node --input-type=module -e '<module JS>'`; **exit code 0, stderr empty**, no stdout truncation.

Reproducible golden baseline command (exit 0):

```bash
node --input-type=module -e 'import {GridWorkspace,AuditTrail} from "./web/core.mjs";const t="2026-11-20T00:00:00.000Z",w=await GridWorkspace.create({title:"Order replay",rows:1,columns:2,author:"probe",timestamp:t});await w.editCell(1,{thesis:"alpha",antithesis:"beta",synthesis:"gamma"},{author:"probe",timestamp:t});await w.resize(2,2,{author:"probe",timestamp:t});await w.editCell(2,{thesis:"delta",antithesis:"",synthesis:""},{author:"probe",timestamp:t});const d=await w.exportDocument();console.log(d.provenance.map(r=>r.hash));console.log((await AuditTrail.fromRecords(d.provenance)).chainTip);await GridWorkspace.importDocument(d);'
```

Golden hashes, ordered: `9064152aac162642cf576a6336f3a7ba08c944ef91f259acff8f2c74132765a2`, `a4c19fc11c29b6701c2fc7fddfbee58a13d5e05c79a2389ffca05972a4a277df`, `903eebcdecade13146f8874b24f04f5563c38114315f9a248b600353bc81b426`, `c0a2b95804e75f91ea4c3440494663b6ff98a6f2a5536b0625363c5125847401`.

## Exact test results (stdout fields, full SHA-256)

The result rows below reproduce exact case labels, `audit` error messages, `import` error messages and `tip` digest values; `extra` indicates post-import/export preservation. For accepted imports `export` equalled `tip` in every case; for rejected imports it was `-`.

```text
node v26.13.1 golden c0a2b95804e75f91ea4c3440494663b6ff98a6f2a5536b0625363c5125847401 records 9064152aac162642cf576a6336f3a7ba08c944ef91f259acff8f2c74132765a2,a4c19fc11c29b6701c2fc7fddfbee58a13d5e05c79a2389ffca05972a4a277df,903eebcdecade13146f8874b24f04f5563c38114315f9a248b600353bc81b426,c0a2b95804e75f91ea4c3440494663b6ff98a6f2a5536b0625363c5125847401
baseline | audit=ACCEPT | import=ACCEPT | tip=c0a2b95804e75f91ea4c3440494663b6ff98a6f2a5536b0625363c5125847401 | export=c0a2b95804e75f91ea4c3440494663b6ff98a6f2a5536b0625363c5125847401 | extra=no
create-grid-extra | audit=ACCEPT | import=ACCEPT | tip=31f41dddf3557ab58f27a96e90414f190a6aa9a530ad6f75613513778da31c6d | export=31f41dddf3557ab58f27a96e90414f190a6aa9a530ad6f75613513778da31c6d | extra=yes
create-cell-extra | audit=ACCEPT | import=ACCEPT | tip=b16beabddd0a3aa968cbb4bf090b7d0a6411f3466eee301e44221386aa65ca0f | export=b16beabddd0a3aa968cbb4bf090b7d0a6411f3466eee301e44221386aa65ca0f | extra=yes
create-change-extra | audit=ACCEPT | import=ACCEPT | tip=c3fd7dff968ba2a9204d8a6f44eec62a3b477758ccc5820d212071f86d3ef180 | export=c3fd7dff968ba2a9204d8a6f44eec62a3b477758ccc5820d212071f86d3ef180 | extra=yes
edit-before-extra | audit=ACCEPT | import=ACCEPT | tip=bb39c0b9b473f3f69317428e407bb489a247f8fcb497bf48fb702755401663f8 | export=bb39c0b9b473f3f69317428e407bb489a247f8fcb497bf48fb702755401663f8 | extra=yes
edit-after-extra | audit=ACCEPT | import=ACCEPT | tip=09e32528b14d66526e51e5f14814f0ed130fdca1d10e98d2189fd55373e26bfd | export=09e32528b14d66526e51e5f14814f0ed130fdca1d10e98d2189fd55373e26bfd | extra=yes
edit-change-extra | audit=ACCEPT | import=ACCEPT | tip=88b23afd7eba1136a70b9625c91e978e396e695a8885a7d995d2039f26cd1e78 | export=88b23afd7eba1136a70b9625c91e978e396e695a8885a7d995d2039f26cd1e78 | extra=yes
resize-before-extra | audit=ACCEPT | import=audit record 3 resize before fields are invalid | tip=32ba3c615c5344ba9b20eca50522bd392461a8d280af92c2872716912b331053 | export=- | extra=-
resize-after-extra | audit=ACCEPT | import=audit record 3 resize after fields are invalid | tip=ce1f5bcffa2eb6ab73a77b05fe497e6a7548a91d1baaa314bdfec890d522ac3e | export=- | extra=-
resize-change-extra | audit=ACCEPT | import=ACCEPT | tip=813a7c306440ea36b6d58b457b84fb5bbc59da28fbbea6e4007832f4018ed8fd | export=813a7c306440ea36b6d58b457b84fb5bbc59da28fbbea6e4007832f4018ed8fd | extra=yes
document-grid-extra | audit=ACCEPT | import=ACCEPT | tip=c0a2b95804e75f91ea4c3440494663b6ff98a6f2a5536b0625363c5125847401 | export=c0a2b95804e75f91ea4c3440494663b6ff98a6f2a5536b0625363c5125847401 | extra=no
document-cell-extra | audit=ACCEPT | import=ACCEPT | tip=c0a2b95804e75f91ea4c3440494663b6ff98a6f2a5536b0625363c5125847401 | export=c0a2b95804e75f91ea4c3440494663b6ff98a6f2a5536b0625363c5125847401 | extra=no
document-root-extra | audit=ACCEPT | import=ACCEPT | tip=c0a2b95804e75f91ea4c3440494663b6ff98a6f2a5536b0625363c5125847401 | export=c0a2b95804e75f91ea4c3440494663b6ff98a6f2a5536b0625363c5125847401 | extra=no
audit-root-extra | audit=audit record 2 fields are invalid | import=audit record 2 fields are invalid | tip=c0a2b95804e75f91ea4c3440494663b6ff98a6f2a5536b0625363c5125847401 | export=- | extra=-
```

## Source evidence and conclusion

- `web/core.mjs:7-9,68-85`: JSON cloning and SHA-256 of six fixed outer canonical keys with all nested `change` keys as given; nested extras alter hash preimages.
- `web/core.mjs:86-165`: exact seven-field outer audit record gate; `fromRecords` checks chain integrity but not change schemas.
- `web/core.mjs:25-31,313-322`: grid/cell validators return newly constructed known-field objects; document root/grid/cell extras are silently dropped on export.
- `web/core.mjs:34-39,329-345`: resize before/after exact `rows`, `columns` field sets; fully rehashed extras rejected with exact errors above.
- `web/core.mjs:195-205,323-350`: import validates normalized document grid, then audit, tip and replay; extra-bearing provenance remains in audit history and survives export.

**Compatibility:** Existing v1/v2 hashes bind unknown provenance fields despite replay ignoring many such fields; preserve original nested key order and extras when verifying historical chains. Do not silently canonicalize/rewrite legacy payloads. Hash-chain consistency does not authenticate an author or establish semantic safety. If stricter schema becomes necessary, version it and retain old verification.

**Uncertainties:** Only Node v26, not browser/other languages; no duplicate JSON keys, Unicode normalization or malicious non-JSON inputs tested. No forgery-resistance claim. Already-running sibling lanes own ordering, revision shape and resize boundaries.

## Three distinct narrowly scoped follow-ups

1. `DG05-STRUCT-EXTRAS-JSONL-ROUNDTRIP-20261121-A`: verify immutable extra-bearing provenance through `exportAuditJsonl`, line parsing, `AuditTrail.fromRecords`, exact bytes/hashes and retained nested fields. Own a dedicated report, no source changes.
2. `DG05-STRUCT-EXTRAS-V1-COMPAT-20261121-B`: compare edit-only v1/v2 documents carrying nested extras; isolate schema gates from v1 resize prohibition, exact error messages/hash tips. Own separate report.
3. `DG05-STRUCT-EXTRAS-VALUE-TYPES-20261121-C`: independent JSON-representable unknown value types (`null`, array, object, string, number) across create/edit/resize change; rehash and compare import/export, exact errors/tips. Own separate report.

All remain host-only with pinned HEAD and nonoverlapping ownership. Require full propagation of parent recursive contract and special campaign rule; do not duplicate existing sibling tasks.
