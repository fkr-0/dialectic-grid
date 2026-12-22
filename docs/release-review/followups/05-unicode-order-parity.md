# DG05-C1-B lexical and nested-order parity — independent C follow-up

- Canonical OCP: `DIALECTIC-GRID-20261120-DG05-C1-B-03-20261120-CD3605`
- Identity: `DG05-C1-B-FU-ORDER-PARITY-20261120-C`; parent `DIALECTIC-GRID-02-CHAIN-TAMPER-MATRIX-20261120-57B7AA`.
- HEAD confirmed: `25b4265de3afcd0847f22a4fe389b73e6662857a`.
- Scope: host-only, source read-only, no Git mutation. Runtime: Node `v26.13.1`. Other versioned Node commands `node18,node20,node22,node24,node26` were not found. No cross-runtime parity claim.

## Exact source semantics

- `web/core.mjs:7-9`: `JSON.parse(JSON.stringify(value))` clones incoming changes.
- `web/core.mjs:68-78`: hash payload fixes **six outer fields** in a constant order, but serializes `record.change` with its existing nested JS property order.
- `web/core.mjs:80-85`: SHA-256 over `TextEncoder` UTF-8 of that JSON string.
- `web/core.mjs:94-101,111-114,118-125,148-165`: exact set of record fields, clone, chained recomputation and rejection on hash mismatch. A record's outer insertion order is therefore irrelevant, unlike its `change` order.
- `web/core.mjs:195-205,313-350`: full document import also checks chain tip and replay; `AuditTrail.fromRecords` alone verifies only provenance.
- JS `Object.keys`/`JSON.stringify` enumerate canonical array-index keys first in ascending numeric order, then other string keys in insertion order. This differs from universal lexical sorting, and is relevant to nested changes.

## Reproduction

From the repository root, exit 0:

~~~bash
node --input-type=module -e 'import {AuditTrail} from "./web/core.mjs";import {createHash} from "node:crypto";const ts="2026-11-20T00:00:00.000Z";const cases=[["plain",{alpha:"A",beta:"B"}],["reverse",{beta:"B",alpha:"A"}],["integer-A",JSON.parse("{\"10\":\"ten\",\"2\":\"two\",\"a\":\"A\"}")],["integer-B",JSON.parse("{\"a\":\"A\",\"2\":\"two\",\"10\":\"ten\"}")],["slash",{value:"a/b"}],["astral",{value:"😀"}],["control",{value:"line\nnext"}],["nfc",{value:"é"}],["nfd",{value:"e\u0301"}],["lone",{value:"\uD800"}],["replacement",{value:"\uFFFD"}]];for(const [name,change] of cases){const trail=new AuditTrail();const r=await trail.append({timestamp:ts,author:"probe",description:"parity",change});const payload=JSON.stringify({sequence:r.sequence,timestamp:r.timestamp,author:r.author,description:r.description,change:r.change,previousHash:r.previousHash});const reparsed=JSON.parse(JSON.stringify(r));const result=await AuditTrail.fromRecords([reparsed]).then(()=>"ACCEPT",e=>"REJECT "+e.message);const reordered={...reparsed,change:Object.fromEntries(Object.entries(reparsed.change).reverse())};const changed=await AuditTrail.fromRecords([reordered]).then(()=>"ACCEPT",e=>"REJECT "+e.message);console.log(JSON.stringify({name,keys:Object.keys(r.change),hash:r.hash,localHash:createHash("sha256").update(payload).digest("hex"),result,reordered:changed,roundtrip:JSON.stringify(reparsed)===JSON.stringify(r)}))}'
~~~

## Golden SHA-256 observations

All eleven local `node:crypto` SHA-256 digests agreed exactly with `AuditTrail.append`; eleven `JSON.stringify` → `JSON.parse` roundtrips verified and retained identical serialization.

| `change` test | SHA-256 | `fromRecords` unchanged | Reversed `change` entries without hash update |
| --- | --- | --- | --- |
| `{alpha:"A",beta:"B"}` | `63c95b7eb461b60fbf5abc4053fce53459d1b9c3112940d0815d938d58a2408f` | ACCEPT | REJECT hash mismatch |
| reversed named keys | `581a1d0b6a1cb78ff89594d57add202dc14047299d80c4ff170229bdc53cefe7` | ACCEPT | REJECT hash mismatch |
| numeric keys `10,2,a` | `f93960e17c6f45eab6105df030f94ba6fdcf492d8639b36f0ff5a7d8d0d40dab` | ACCEPT | ACCEPT |
| numeric keys `a,2,10` | same as previous | ACCEPT | ACCEPT |
| slash `a/b` | `90cf91a0cd4e38369b34530c8665990ccdd35c7212ef824f4975825020afbc23` | ACCEPT | ACCEPT |
| astral `😀` | `b506b5afd233e26b2aaa8f260084a70e4ef9506ab6b21b17bf9838371669e0db` | ACCEPT | ACCEPT |
| LF control character | `726a785c3d773f4ac41b7f5c77294c61f71194f1aa9c32b9cc49a59f941afaa2` | ACCEPT | ACCEPT |
| NFC `é` | `6846d672ea21d98fd3ac82ae6e8530c2cf02f309f468c23151d4fc751031f933` | ACCEPT | ACCEPT |
| NFD `e + U+0301` | `baa292a9f6d424c01605975973362d5c71c63daab2c08739ae7fcf9ff7019e06` | ACCEPT | ACCEPT |
| lone `U+D800` | `4bff66610714c66929457d78d4ebf5ad3195dc0395718cd5a4ee6461458a6ea2` | ACCEPT | ACCEPT |
| replacement `U+FFFD` | `2c6158ab88eade7c4353139d058131e05799218493eb5e4459e88a2005572cc9` | ACCEPT | ACCEPT |

For the integer-key examples, observed `Object.keys` is always `["2","10","a"]` even when textual JSON places `10` or `a` first. Reversing the enumerated entries reconstructs the same effective key order after integer-key ordering, so the hash remains valid. Reversing a single `value` key is a no-op, **not** evidence that content edits are accepted.

## Acceptance interpretation / lexical equivalence

The parent matrix `05-unicode-tamper-matrix.md` directly verifies that pretty whitespace, escaped solidus, literal versus escaped astral pairs, escaped `é`, and escaped versus in-memory lone surrogate parse to the same JS values and **ACCEPT** under document import. These are lexical transport differences, not different hash preimages. A raw invalid UTF-8 byte stream is not tested. When parsed values change (NFC vs NFD, lone surrogate vs replacement), the golden hashes differ. Reordering named nested keys without rehashing rejects; top-level record key reordering is accepted (parent matrix). In the present probe, all generated records were internally consistent and thus ACCEPT; the reversal falsification isolates order dependence, not semantic replay.

## Compatibility conclusion

Preserve the legacy JS JSON serialization policy for imported v1/v2 documents; neither NFC coercion nor nested-key sorting can be retrofitted without invalidating stored audit tips. A future version should explicitly specify deterministic key ordering, Unicode scalar validity/normalization, number/string serialization, and hash-domain versioning, with a legacy verifier remaining available. SHA-256 chain hashes alone do not authenticate authorship.

## Limits / narrow follow-up fields

Only Node v26.13.1 was available under tested version-specific commands. There is no independent runtime/engine comparison, and no invalid-byte transport qualification. The generic `change` records here verify under `AuditTrail.fromRecords`, but they are not valid replayable `GridWorkspace` documents. Further isolated fields: (1) boundary array-index keys (`0`, `4294967294`, `4294967295`, `01`) and exotic keys; (2) nested key-order mutation with legitimate full-document `edit-cell` records; (3) cross-runtime and cross-language serializers using immutable golden preimages without rewriting legacy files.

## Canonical follow-up dispatch receipts

`chatgpt-ops run prompts/20261120-dg05-c1-b-03-a.md prompts/20261120-dg05-c1-b-03-b.md prompts/20261120-dg05-c1-b-03-c.md --project dialectic-grid --priority 80` exited **0**. Native operator reported:

| Distinct child identity | Prompt file | Ref | Delivery |
| --- | --- | --- | --- |
| `DG05-C1-B-C-FU-ARRAYINDEX-BOUNDARY-20261120-A` | `prompts/20261120-dg05-c1-b-03-a.md` | `39c61` | `sent -> running` |
| `DG05-C1-B-C-FU-FULLGRID-REPLAY-20261120-B` | `prompts/20261120-dg05-c1-b-03-b.md` | `70974` | `sent -> running` |
| `DG05-C1-B-C-FU-STRINGIFY-CROSSRUNTIME-20261120-C` | `prompts/20261120-dg05-c1-b-03-c.md` | `74396` | `sent -> running` |

These are **dispatch**, not completion receipts; subsequent artifact/test review remains necessary. All prompts include the original recursive delegation and special campaign sections unchanged, with explicit host-only boundaries.
