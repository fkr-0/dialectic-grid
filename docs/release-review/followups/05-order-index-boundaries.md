# DG05 C1-B-C: JS array-index key boundaries and audit hashes

- Canonical OCP: `DIALECTIC-GRID-20261120-DG05-C1-B-03-A-20261120-48D0D7`
- Unique identity: `DG05-C1-B-C-FU-ARRAYINDEX-BOUNDARY-20261120-A`
- Parent: `DIALECTIC-GRID-20261120-DG05-C1-B-03-20261120-CD3605`
- Pinned HEAD: `25b4265de3afcd0847f22a4fe389b73e6662857a`, verified by `git rev-parse HEAD` (exit 0, exact stdout plus newline).
- Scope: HOST ONLY, original source and sibling reports read-only; no Git, network, device, browser or CI mutation. This report is the sole analysis deliverable.

## Source evidence

- `web/core.mjs:7-9`: `clone` performs `JSON.parse(JSON.stringify(value))`.
- `web/core.mjs:68-78`: the hash preimage fixes six outer record fields but embeds `change` unchanged, so JS nested enumeration determines bytes.
- `web/core.mjs:80-85`: SHA-256 is computed over `TextEncoder` UTF-8 bytes.
- `web/core.mjs:94-113,118-125,148-165`: `fromRecords` validates exact top-level record field set, clones through JSON, checks chain/hash, and rejects inconsistent preimages.
- `web/core.mjs:197-205,313-350`: full document import additionally requires valid grid, tip and replay; arbitrary `change` fixtures below are deliberately verified **only** by `AuditTrail.fromRecords`, not asserted to be valid grid events.
- Prior reports: `05-unicode-tamper-matrix.md` established transport encoding versus parsed-value integrity; `05-unicode-order-parity.md` established basic integer-key sorting and nested order sensitivity. This test isolates the exact array-index upper bound.

## Reproduction

From repository root, Node with global Web Crypto. Both commands exited 0 with no stderr.

~~~bash
node --input-type=module -e 'import {AuditTrail} from "./web/core.mjs";import {createHash} from "node:crypto";const ks=["0","00","01","4294967294","4294967295","-0","é","e\u0301","😀","中"];const ts="2026-11-20T00:00:00.000Z";for(const mode of ["forward","reverse","mixed"]){const src=mode==="reverse"?ks.toReversed():mode==="mixed"?["中","4294967295","01","4294967294","😀","00","0","é","-0","e\u0301"]:ks;const change=Object.fromEntries(src.map(k=>[k,k]));const trail=new AuditTrail();const record=await trail.append({timestamp:ts,author:"probe",description:"array-index boundary",change});const payload=JSON.stringify({sequence:record.sequence,timestamp:record.timestamp,author:record.author,description:record.description,change:record.change,previousHash:record.previousHash});const same=await AuditTrail.fromRecords([record]).then(()=>"ACCEPT",e=>e.message);const reorder={...record,change:Object.fromEntries(Object.entries(record.change).toReversed())};const reordered=await AuditTrail.fromRecords([reorder]).then(()=>"ACCEPT",e=>e.message);console.log(JSON.stringify({mode,keys:Object.keys(change),serialized:JSON.stringify(change),hash:record.hash,local:createHash("sha256").update(payload).digest("hex"),same,reordered}));}'
~~~

### Golden SHA-256 and observed stdout fields

| Mode | `Object.keys(change)` order | `record.hash` = independent `node:crypto` | Unchanged `fromRecords` | Reversed entries, original hash |
| --- | --- | --- | --- | --- |
| forward | `0,4294967294,00,01,4294967295,-0,é,é,😀,中` | `c0edc246600a7dd9e8e6658af0e9502737e5e535d0b7a4cbb630ce5761849eaa` | ACCEPT | `audit record 1 hash mismatch` |
| reverse | `0,4294967294,中,😀,é,é,-0,4294967295,01,00` | `5741ca180f453099a4bbb63f56c3ebed284b322dfc3cace9348f30b4746358cc` | ACCEPT | `audit record 1 hash mismatch` |
| mixed | `0,4294967294,中,4294967295,01,😀,00,é,-0,é` | `d7ce2a62256fa5dbf4cc5e7411aee22bb7ca2b0e7ebdd06818433019199c4a6f` | ACCEPT | `audit record 1 hash mismatch` |

The `serialized` field was `JSON.stringify(change)`, with exactly the key order shown above; its values are the identical strings as the keys. The raw output for each case had `local === hash` and `same === "ACCEPT"`.

### Isolated unchanged-hash reorder falsification

~~~bash
node --input-type=module -e 'import {AuditTrail} from "./web/core.mjs";const ts="2026-11-20T00:00:00.000Z";for(const [name,a,b] of [["indices",["4294967294","0"],["0","4294967294"]],["leading-zero",["00","01"],["01","00"]],["max-boundary",["4294967295","4294967294"],["4294967294","4294967295"]],["negative-zero",["-0","0"],["0","-0"]],["unicode",["中","é"],["é","中"]]]){const trail=new AuditTrail();const r=await trail.append({timestamp:ts,author:"probe",description:"boundary",change:Object.fromEntries(a.map(k=>[k,k]))});const x={...r,change:Object.fromEntries(b.map(k=>[k,k]))};console.log(JSON.stringify({name,original:Object.keys(r.change),reordered:Object.keys(x.change),result:await AuditTrail.fromRecords([x]).then(()=>"ACCEPT",e=>"REJECT "+e.message)}));}'
~~~

| Case | `Object.keys` before → after | Observed `fromRecords` |
| --- | --- | --- |
| indices `4294967294,0` ↔ `0,4294967294` | `0,4294967294` → same | ACCEPT |
| leading-zero `00,01` ↔ `01,00` | `00,01` → `01,00` | REJECT `audit record 1 hash mismatch` |
| max-boundary `4294967295,4294967294` ↔ reverse | `4294967294,4294967295` → same | ACCEPT |
| negative-zero `-0,0` ↔ reverse | `0,-0` → same | ACCEPT |
| Unicode `中,é` ↔ reverse | `中,é` → `é,中` | REJECT `audit record 1 hash mismatch` |

The **max-boundary** and **negative-zero** two-key examples ACCEPT because the sole true array index remains first in both; this does **not** make `4294967295` or `-0` array indices.

## Classification and compatibility

An enumerable own string key is a JS array index only if it is the canonical unsigned 32-bit integer string other than `4294967295`; equivalently, canonical integer strings `0` through `4294967294`. Therefore `0` and `4294967294` are indices; `00`, `01`, `4294967295`, `-0`, `é`, `e + U+0301`, `😀`, and `中` are ordinary string keys. `Object.keys` / `JSON.stringify` emit index keys in ascending numeric order, then remaining keys in insertion order. This is not numeric-looking-string sorting, UTF-8 lexical sorting, or Unicode normalization. Distinct NFC/NFD Unicode spellings remain distinct keys.

**Compatibility recommendation:** Preserve current JS stringify order when verifying legacy v1/v2 provenance. Do not sort nested keys lexically, coerce numeric-looking keys, or normalize Unicode retroactively. Future versioned canonical formats may specify their own explicit cross-language key ordering and signing/anchoring; keep the historical verifier for old hashes. SHA-256 chain consistency does not establish author identity.

## Uncertainty and narrow nonduplicate follow-ups

- Tested Node host runtime only; no non-JS serializer, browser engine, Proxy objects, symbol keys, `toJSON` hooks, or raw-byte transport. The fixture uses simple own enumerable string properties; JSON clone removes non-JSON object behavior.
- No `GridWorkspace.importDocument` claim for arbitrary change keys: replay rejects unsupported change kinds. The sibling `05-unicode-order-parity.md` already delegated valid grid replay and cross-runtime parity; do **not** dispatch duplicate work under these subjects.
- Operator health observed with `chatgpt-ops status` (exit 0): `admission.allowed=false`, `reason="resource health policy blocks admission"`, `memory_pct=87.14389514948657`, `max_memory_pct=66`, `running=28`, `runnableQueued=692`. Three independently scoped prompt files are prepared at `prompts/20261120-dg05-index-property-descriptors.md`, `prompts/20261120-dg05-index-duplicate-parser.md`, and `prompts/20261120-dg05-index-array-length.md`; **none was dispatched**, to respect the operator's unhealthy-fleet admission. Preserve these identities for supported later scheduling, without opening tabs or bypassing the health gate.
- New independent fields, if operator capacity permits: (1) compare `Object.defineProperty` enumeration of enumerable/nonenumerable mixed boundary keys before and after clone, proving exactly what JSON filtering commits; (2) test `JSON.parse` duplicate property spelling / escape aliases such as `"0"` and `"\\u0030"` and the surviving serialized hash; (3) investigate `JSON.stringify` replacements at the `2^32-1` boundary in *arrays versus object properties* and distinguish array length validation from object key canonicalization. Each requires a separately owned, host-only, read-only OCP prompt and its own falsifiable evidence; no source edits.
