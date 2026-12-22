# DG05 Unicode tamper and immutable-chain replay matrix — C1-B

- OCP: `DIALECTIC-GRID-02-CHAIN-TAMPER-MATRIX-20261120-57B7AA`
- Unique identity: `DG05-UNICODE-C1-B-CHAIN-TAMPER-20261120`
- Parent: `DIALECTIC-GRID-DG05-FU-UNICODE-CANON-20261120-C1-20261120-161905`
- Pinned HEAD: `25b4265de3afcd0847f22a4fe389b73e6662857a` (confirmed with `git rev-parse HEAD`).
- Scope: host-only Node; original source and sibling reports untouched; no network, Git mutations, device, browser or CI mutations.

## Source contract and classification

- `web/core.mjs:7-16`: cloning is JSON stringify/parse; validation uses JS UTF-16 `length`, rejects NUL, but does **not** normalize Unicode or reject unpaired surrogates.
- `web/core.mjs:68-84`: the hash preimage is JSON serialization of six explicitly ordered *top-level* fields; nested `change` retains property order. The digest is SHA-256 of the UTF-8-encoded serialization.
- `web/core.mjs:86-113,148-163`: provenance imports enforce exact record field *sets* (not insertion order), sequence, predecessor linkage and each record hash.
- `web/core.mjs:197-205,313-350`: document import validates grid, verifies provenance, checks the supplied chain tip, replays changes, then compares JSON-serialized replayed grid with supplied grid. The separate `AuditTrail.fromRecords` does not compare document grid/tip.
- `docs/release-review/followups/05-unicode-canonical.md`: parent C1's UTF-16 limits, NFC/NFD distinct hashes and surrogate-escaping findings corroborate these results.

**Key distinction:** equivalent JSON *transport* encodings are parsed into the same values and accepted. Altering a committed record value or nested key insertion order without recomputing hashes is rejected. This is hash-chain integrity, **not** independently authenticated authorship: an attacker able to rewrite the entire document can recompute all hashes and the chain tip (not tested as a forgery proof).

## Reproducible host-only command

Run from the repository root with Node supporting global Web Crypto:

~~~bash
node --input-type=module -e 'import {GridWorkspace,AuditTrail} from "./web/core.mjs"; const ts="2026-11-20T00:00:00.000Z";const w=await GridWorkspace.create({rows:1,columns:1,author:"probe",timestamp:ts});await w.editCell(0,{thesis:"é 😀 \uD800",antithesis:"",synthesis:""},{author:"probe",timestamp:ts});const base=await w.exportDocument();const copy=()=>JSON.parse(JSON.stringify(base));const trials=[["baseline",x=>x],["NFC-to-NFD",x=>{x.provenance[1].change.after.thesis=x.provenance[1].change.after.thesis.normalize("NFD");return x}],["lone-to-FFFD",x=>{x.provenance[1].change.after.thesis=x.provenance[1].change.after.thesis.replace("\uD800","\uFFFD");return x}],["grid-only-NFD",x=>{x.grid.cells[0].thesis=x.grid.cells[0].thesis.normalize("NFD");return x}],["reorder-change",x=>{let c=x.provenance[1].change;x.provenance[1].change={revision:c.revision,baseRevision:c.baseRevision,after:c.after,before:c.before,index:c.index,kind:c.kind};return x}],["chain-tip",x=>{x.chainTip="f".repeat(64);return x}],["edited-hash",x=>{x.provenance[1].hash="f".repeat(64);return x}],["edited-predecessor",x=>{x.provenance[1].previousHash="f".repeat(64);return x}],["reordered-top-record",x=>{let r=x.provenance[1];x.provenance[1]={hash:r.hash,change:r.change,author:r.author,timestamp:r.timestamp,sequence:r.sequence,description:r.description,previousHash:r.previousHash};return x}]];for(const [name,mutate] of trials){let x=mutate(copy());for(const [api,fn] of [["import",()=>GridWorkspace.importDocument(x)],["audit",()=>AuditTrail.fromRecords(x.provenance)]]){try{await fn();console.log(name,api,"ACCEPT")}catch(e){console.log(name,api,"REJECT",e.message)}}}const raw=JSON.stringify(base);for(const [name,json] of [["pretty",JSON.stringify(base,null,4)],["escaped-e",raw.replaceAll("é","\\u00e9")],["escaped-astral",raw.replaceAll("😀","\\ud83d\\ude00")],["escaped-slash",raw.replaceAll("/","\\/")],["raw-lone-vs-escaped",raw.replaceAll("\\ud800","\uD800")]]){try{const v=JSON.parse(json);await GridWorkspace.importDocument(v);console.log("transport",name,"ACCEPT",JSON.stringify(v)===raw)}catch(e){console.log("transport",name,"REJECT",e.message)}}'
~~~

## Observed matrix

| Change | `GridWorkspace.importDocument` | `AuditTrail.fromRecords` |
| --- | --- | --- |
| Untouched baseline | ACCEPT | ACCEPT |
| NFC `é` → NFD `e + U+0301` in edit after | `audit record 2 hash mismatch` | same |
| Raw lone `U+D800` → `U+FFFD` in edit after | `audit record 2 hash mismatch` | same |
| NFD only in document grid | `document state does not match immutable provenance replay` | ACCEPT |
| Reorder nested `change` keys, preserve values | `audit record 2 hash mismatch` | same |
| Replace document chain tip | `document chain tip does not match immutable provenance` | ACCEPT |
| Replace edit record hash | `audit record 2 hash mismatch` | same |
| Replace edit predecessor hash | `audit record 2 predecessor hash mismatch` | same |
| Reorder top-level record keys, preserve values | ACCEPT | ACCEPT |

Each rejection string is the observed `Error.message`, no prefix added by caller.

| Equivalent transport JSON encoding | Parsed import result | `JSON.stringify(parsed) === original compact JSON` |
| --- | --- | --- |
| Pretty whitespace/indentation | ACCEPT | true |
| Escape literal `é` as `\\u00e9` | ACCEPT | true |
| Escape literal astral glyph as surrogate escape pair | ACCEPT | true |
| Escape slashes | ACCEPT | true |
| JSON lexical raw lone surrogate vs `\\ud800` escape | ACCEPT | true |

The last row relies on Node accepting an unpaired UTF-16 code unit in the *in-memory JSON string*; it is **not** evidence that raw invalid UTF-8 survives a byte transport. `AuditTrail.fromRecords` takes objects, not raw JSON, and thus has no lexical representation to inspect.

## Compatibility recommendations

1. Keep existing v1/v2 hash verification byte-identical after JSON parsing: do not introduce implicit NFC normalization, surrogate repair, nested-key sorting or alternate JSON serialization.
2. Treat semantic equality and chain integrity separately. Outer record field order and whitespace/escape style are transport details; nested change-property order is part of the historical hash preimage, even when logically equivalent.
3. For a future canonical-v3, define Unicode validity, normalization, deterministic object-key order and a migration/version marker; retain the legacy verifier for preexisting documents.
4. Document that SHA-256 chain hashes are not signatures. If hostile provenance authenticity matters, bind signed/anchored chain tips to an external trust root.

## Uncertainty and three narrow follow-ups

- Verification used the host's Node runtime only. No browser, cross-engine, non-JS serializer, storage, network or signature verification.
- `GridWorkspace.importDocument` is not a byte parser. Malformed UTF-8 transport and parser replacement behavior remain outside this test.
- Whole-chain recomputation, partial edits to early records and interactions with multiple edits/resizes remain untested here.

1. **C1-B-FU1 — wire Unicode decoding:** independent Node `TextDecoder` strict/fatal versus replacement semantics for invalid UTF-8 and raw surrogate bytes, feeding parsed documents; record exact results, no production edits.
2. **C1-B-FU2 — multi-record atomic replay:** mutate record 1, record 2, intermediate links, recompute selective suffixes, compare import and `fromRecords`; verify that chain-consistent but replay-inconsistent documents are rejected.
3. **C1-B-FU3 — lexical/order parity:** independent JSON escaping and nested-key insertion-order matrix across numeric keys, Unicode escape policies and Node versions; distinguish transport equivalence from hash-preimage equivalence.

All three should be separate exact-identity OCP prompts under the unchanged host-only/no-source-edit boundaries and carry the mandatory recursive delegation contract. Delivery requires a canonical `chatgpt-ops` receipt; prompt preparation is not itself a dispatch.

## Canonical operator dispatch receipts (2026-11-20)

`chatgpt-ops run prompts/20261120-dg05-c1-b-01.md prompts/20261120-dg05-c1-b-02.md prompts/20261120-dg05-c1-b-03.md --project dialectic-grid --priority 80`:

| Unique prompt / file | Operator task / ref | Observed outcome |
| --- | --- | --- |
| `DG05-C1-B-FU-WIRE-DECODE-20261120-A` / `prompts/20261120-dg05-c1-b-01.md` | `ce9fb` | `sent ... -> running` |
| `DG05-C1-B-FU-MULTIRECORD-20261120-B` / `prompts/20261120-dg05-c1-b-02.md` | `837d5` | `sent ... -> running` |
| `DG05-C1-B-FU-ORDER-PARITY-20261120-C` / `prompts/20261120-dg05-c1-b-03.md` | `DIALECTIC-GRID-20261120-DG05-C1-B-03-20261120-CD3605`, ref `a70fa` | **NOT SENT**; queued/ready after fail-closed RPC refusal |

Exact refusal for the third attempt:

> ABC RPC remote error: fleet chatgpt/1 requires 1 safe target removals to heal window 774438108 but only 0 non-active targets are proven recyclable; refusing destructive mutation

The three prompt files remain as explicit operator inputs. No manual browser mutation, route reset or duplicate dispatch was attempted. `chatgpt-ops ps --project dialectic-grid --json` showed the third task `queued`, not `running`. Follow-up: operator should retry the **existing** ref `a70fa` only after safe fleet capacity/reconciliation, not create a replacement identity.

Documentation QA: re-executing the command extracted from the report's bash fence produced the entire stated matrix with exit code 0; the first draft's over-escaped transport examples were corrected before final evidence.
