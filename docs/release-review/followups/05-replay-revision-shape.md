# DG05 replay revision-shape: independent hash-chain falsification

OCP: `DIALECTIC-GRID-DG05-REPLAY-REVISION-SHAPE-20261121-20261121-A15E80`; unique follow-up `DG05-REPLAY-FU-REVISION-SHAPE-20261120-A`. Pinned and observed HEAD: `25b4265de3afcd0847f22a4fe389b73e6662857a`. Host-only, no source edits.

## Public API fixture and reproducibility

```js
import {GridWorkspace,AuditTrail} from "./web/core.mjs";
import {createHash} from "node:crypto";
const t = "2026-11-20T00:00:00.000Z";
const w = await GridWorkspace.create({title:"Order replay",rows:1,columns:2,author:"probe",timestamp:t});
await w.editCell(1,{thesis:"alpha",antithesis:"beta",synthesis:"gamma"},{author:"probe",timestamp:t});
await w.resize(2,2,{author:"probe",timestamp:t});
await w.editCell(2,{thesis:"delta",antithesis:"",synthesis:""},{author:"probe",timestamp:t});
const golden = await w.exportDocument();
for (const [name, mutate] of cases) {
  const d = structuredClone(golden); if (mutate) mutate(d);
  let previous = "0".repeat(64);
  for (const r of d.provenance) {
    r.previousHash = previous;
    r.hash = createHash("sha256").update(JSON.stringify({
      sequence:r.sequence,timestamp:r.timestamp,author:r.author,
      description:r.description,change:r.change,previousHash:r.previousHash
    })).digest("hex");
    previous = r.hash;
  }
  d.chainTip = previous;
  // Catch e.message independently for AuditTrail.fromRecords(d.provenance)
  // and GridWorkspace.importDocument(d).
}
```

Execute with `node --input-type=module -e '<script above with cases below>'` from repository root. Authenticated `run_workspace_command` completed with **exit code 0**, no stderr, Node host. Each case was isolated and *all four* hashes independently recalculated.

Golden record hashes, ordered: `9064152aac162642cf576a6336f3a7ba08c944ef91f259acff8f2c74132765a2`, `a4c19fc11c29b6701c2fc7fddfbee58a13d5e05c79a2389ffca05972a4a277df`, `903eebcdecade13146f8874b24f04f5563c38114315f9a248b600353bc81b426`, `c0a2b95804e75f91ea4c3440494663b6ff98a6f2a5536b0625363c5125847401`.

## Exact stdout (table transcription, one row per output line)

All cases: `audit=ACCEPT`. The baseline also has `import=ACCEPT`; all other import values are the exact caught error message.

| Case | Rehashed SHA-256 chain tip | Exact import result |
|---|---|---|
| `baseline` | `c0a2b95804e75f91ea4c3440494663b6ff98a6f2a5536b0625363c5125847401` | `ACCEPT` |
| `edit-skip-base` | `145b8058504779f9b219b8d66f4d7fc800cff396f4afceba91cd9990cb4b4409` | `audit record 2 revision chain is invalid` |
| `edit-duplicate-rev` | `64a6efd0c826e68820a4f5ae92efa03d25801e2bc196dbc7f9fa386d908d1804` | `audit record 2 revision chain is invalid` |
| `edit-regress-rev` | `b4b751966b1c7acac499edbcaa988ad800959cd4436352bc6e11e8a7466b455b` | `audit record 2 revision chain is invalid` |
| `edit-equal` | `145b8058504779f9b219b8d66f4d7fc800cff396f4afceba91cd9990cb4b4409` | `audit record 2 revision chain is invalid` |
| `resize-skip-base` | `0dd9bbbec6d043641c66d8546912fa6b7fb7e473797335c229ed0d88b80dda4a` | `audit record 3 revision chain is invalid` |
| `resize-duplicate-rev` | `4c87d367ecd0c01e7abefd70d16326dd0dbc238526ae1e9542e5acb141799057` | `audit record 3 revision chain is invalid` |
| `resize-regress-rev` | `96df69d1a4b06a460eb28c2e510d4d78623baf062ce775d2f7e208f8c5387d78` | `audit record 3 revision chain is invalid` |
| `resize-equal` | `0dd9bbbec6d043641c66d8546912fa6b7fb7e473797335c229ed0d88b80dda4a` | `audit record 3 revision chain is invalid` |
| `last-skip-base` | `8fb324d29199414d9fb602fa90b800ab6592a71b058e6595f55dbbe9deec7656` | `audit record 4 revision chain is invalid` |
| `last-duplicate-rev` | `521222c726e5c1424006d1c79dd8aed0b329667185299836cc5a902cb2dfbe82` | `audit record 4 revision chain is invalid` |
| `last-regress-rev` | `ee7f9be9092f9ab05bd1cd8ca9afe2f5131a0cd35831e3b5f318451b15168096` | `audit record 4 revision chain is invalid` |
| `last-equal` | `ebd867f0b9aa6238384b126de8c4b0090ec69003c5e9659987357353080d7ade` | `audit record 4 revision chain is invalid` |
| `create-negative` | `a66b247fc8d16fa69e2e8b669f18ad2d9bfd7a50295e33568b85f9aa22f0c992` | `grid revision is invalid` |
| `create-positive` | `28d35767a7543cee25f431361060d6211d8908158b1449355b1595687c1ea933` | `audit record 2 revision chain is invalid` |
| `document-negative` | `c0a2b95804e75f91ea4c3440494663b6ff98a6f2a5536b0625363c5125847401` | `grid revision is invalid` |
| `document-equal` | `c0a2b95804e75f91ea4c3440494663b6ff98a6f2a5536b0625363c5125847401` | `document state does not match immutable provenance replay` |

The command additionally printed `gold` followed by the comma-separated golden record hashes above.

Mutations: records 2/3/4 are `edit`/`resize`/`last`. `skip-base` sets `baseRevision` to 1/2/4 respectively; `duplicate-rev` sets `revision` to 0/1/2; `regress-rev` sets `revision` to -1/0/1; `equal` sets both `baseRevision` and `revision` to 1/1, 2/2, 3/3. `create-negative` and `create-positive` set record 1 `change.grid.revision` to -1 and 1; `document-negative` and `document-equal` set top-level `grid.revision` to -1 and 2. Baseline is unmodified.

## Code evidence and recommendation

- `web/core.mjs:68-85` fixes the hash preimage's outer key order and UTF-8 SHA-256.
- `web/core.mjs:86-165` validates hashes, predecessor links and record sequence, not revision semantics.
- `web/core.mjs:171-193,207-259` produces actual create/edit/resize/edit history and +1 revisions.
- `web/core.mjs:195-205,313-350` validates nonnegative document/create revisions and replays each edit/resize with `baseRevision === grid.revision` and `revision === grid.revision + 1`.

**Finding:** Entirely rehashed but semantically invalid revision histories pass `AuditTrail.fromRecords` and are rejected by `GridWorkspace.importDocument` with exact first-failing record. Hash chaining proves consistency, not authenticity. Preserve existing v1/v2 hash preimages and document that `fromRecords` is *not* a semantic replay validator. If standalone semantic verification is desired, add a distinct replay-qualified API rather than silently changing legacy hash behavior.

**Uncertainties and narrow nonduplicate followups:** Numeric coercion/overflow/noninteger revisions; v1/v2 schema-specific mismatch ordering; cross-runtime UTF-8/hash parity. No browser or cross-language oracle was run.
