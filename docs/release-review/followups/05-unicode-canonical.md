# DG05 Unicode and canonical hash falsification — C1

OCP: `DIALECTIC-GRID-DG05-FU-UNICODE-CANON-20261120-C1-20261120-161905`  
Parent: `DG05-FU-EXPORT-BUDGET-20261120-C`  
Pinned HEAD: `25b4265de3afcd0847f22a4fe389b73e6662857a`. Host-only Node checks; no production, network, Git, CI, or deployment mutation.

## Source-backed contract

- `web/core.mjs:4,11-20,27-35`: limit is JavaScript `String.length` (UTF-16 code units), not Unicode code points, graphemes or UTF-8 bytes. NUL prohibited, but lone surrogates permitted.
- `web/core.mjs:68-84`: six fixed top-level fields are stringified in explicit order, but nested `change` retains JavaScript own-key ordering. `TextEncoder` converts JSON text to UTF-8, then Web Crypto SHA-256 yields lowercase hexadecimal.
- `web/core.mjs:87-157`: `JSON.parse(JSON.stringify(...))` cloning and hash verification preserve JSON-representable strings and object insertion order; no NFC, NFD or grapheme normalization.
- `web/core.mjs:174-183,216-247`: import checks replay against state via serialized JSON equality. Importing an externally transformed/normalized record invalidates its committed hash. This is **not** a language-neutral canonical JSON specification.

## Reproducible commands

From repository root, run the following Node v26.13.1 probes. Fixed date, dimensions, author; no filesystem writes.

### Boundary, Unicode, JSON and hashing

```bash
node --input-type=module -e 'import {GridWorkspace} from "./web/core.mjs"; import {createHash} from "node:crypto"; const ts="2026-11-20T00:00:00.000Z"; const cases=[["NFC","é"],["NFD","e\u0301"],["astral","😀"],["lone-high","\uD800"],["lone-low","\uDC00"],["escaped","quote\" slash\\ newline\n tab\t"],["boundary-ascii","x".repeat(4000)],["boundary-astral","😀".repeat(2000)],["overflow-ascii","x".repeat(4001)],["overflow-astral","😀".repeat(2001)]];for(const [name,value] of cases){try{const w=await GridWorkspace.create({rows:1,columns:1,author:"probe",timestamp:ts});await w.editCell(0,{thesis:value,antithesis:"",synthesis:""},{author:"probe",timestamp:ts});const rec=w.provenance()[1];const payload=JSON.stringify({sequence:rec.sequence,timestamp:rec.timestamp,author:rec.author,description:rec.description,change:rec.change,previousHash:rec.previousHash});const bytes=new TextEncoder().encode(payload);const hash=createHash("sha256").update(bytes).digest("hex");const imported=await GridWorkspace.importDocument(JSON.parse(await w.exportJson()));console.log(JSON.stringify({name,units:value.length,points:[...value].length,valueUtf8:new TextEncoder().encode(value).length,payloadBytes:bytes.length,hash:rec.hash,nodeHash:hash,reimport:imported.chainTip===w.chainTip}));}catch(e){console.log(JSON.stringify({name,units:value.length,error:e.message}));}}'
```

| Case | Units | UTF-8 value bytes | SHA-256 edit-record hash / observation |
| --- | ---: | ---: | --- |
| NFC é | 1 | 2 | `8c142afd6b3e111a66f5ec7aa24b5352197723d6aeaa99161c167fa036eed17e` |
| NFD e + combining acute | 2 | 3 | `9f536524f2c9b7c39af56a70dcd7741a1b0ca6f0360bc7a926d624ad99fec712` |
| 😀 | 2 | 4 | `439603596e19d6816177b15c5a1c6dc3288babedd1354707d251a5a49fd53a78` |
| lone high surrogate | 1 | 3 | `da0d3a0f04258cdb4542398b4ac5ec32db31f085963cd09320c288014ba76688` |
| lone low surrogate | 1 | 3 | `1e9e0f76abc7bc1f921ad313ab7413960a6d727910168e0fdeecfa8d357a6189` |
| escaped string | 27 | 27 | `c74561dbaa7c70f2d3967ba7c2089957a42fbbcc5ce5d5fc78b8a1463b7b7aec` |
| 4000 ASCII | 4000 | 4000 | `d8480dc83ce4e13e028120efeeb876161c8eeff6b599c35230082f9ec255f889` |
| 2000 × 😀 | 4000 | 8000 | `edf55ce296ebcd5c94914d79eb6597fddb6608874a914f8fd0e4aea6a5e3e1f2` |
| 4001 ASCII | 4001 | — | rejected: `cell thesis exceeds 4000 characters` |
| 2001 × 😀 | 4002 | — | same rejection |

All eight accepted cases: Node SHA-256 equals Web Crypto SHA-256, export JSON → parse → `GridWorkspace.importDocument` succeeds and preserves chain tip. The *payload* containing the lone surrogate uses JSON ASCII escape `"\\ud800"` (not replacement glyph), even though directly encoding the unpaired surrogate with TextEncoder produces UTF-8 `ef bf bd`. Astral glyph appears unescaped in standard JSON.

### Object-key order

```bash
node --input-type=module -e 'import {AuditTrail} from "./web/core.mjs";const t="2026-11-20T00:00:00.000Z";for(const [name,change] of [["first",{kind:"probe",a:1,b:2}],["reorder",{b:2,a:1,kind:"probe"}],["numeric",{kind:"probe",2:"two",10:"ten",a:1}]]){const trail=new AuditTrail();const r=await trail.append({timestamp:t,author:"probe",description:"keys",change});console.log(name,r.hash,JSON.stringify(r.change),await trail.verify());}'
```

| Input | SHA-256 | Serialized change |
| --- | --- | --- |
| first | `92df77746acca7034cd6e865fbb76e3200884c0c691fd61edf479ef69b26cac2` | `{"kind":"probe","a":1,"b":2}` |
| reorder | `ce3e8fbdfe4fc396fb799a75759abda7a1d2015972ad04e98e86b5c6867dc11d` | `{"b":2,"a":1,"kind":"probe"}` |
| numeric | `0f7f0d90cb026cfdc88a99cfef64f69d1a144f60a430bb7189f0a5a576ec2f2f` | `{"2":"two","10":"ten","kind":"probe","a":1}` |

Even when objects contain the same named values, distinct insertion order changes the digest. Integer-index-like keys precede regular string keys under ECMAScript property enumeration.

## Compatibility recommendations

1. Freeze historical `web-v1`/`web-v2` hash preimages: **no NFC normalization, key sorting, automatic replacement of surrogates, escaping changes, or revised Unicode length interpretation during import**.
2. Clarify UI language as `4000 UTF-16 code units`; show both code-unit consumption and optional grapheme count, without changing enforcement for v2. 2000 astral glyphs consume the whole budget.
3. For new protocols only, specify a canonicalization version, explicit Unicode policy (prefer rejecting unpaired surrogates at new write boundaries), exact property-order semantics or RFC 8785-style canonical JSON *after assessing its Unicode constraints*, and cross-runtime golden fixtures. Record and check the hash-algorithm version alongside the source schema.
4. Test cross-engine/other-language JSON implementations using the literal golden hashes above; `TextEncoder` must hash UTF-8 bytes of **the serialized JSON**, not raw user string. Different JSON escape policies can change hashes while representing the same logical text.
5. Keep timestamp strictness and long-history/memory concerns owned by DG05-C2 and DG05-C3 respectively; avoid overlapping implementation.

## Uncertainty and bounded follow-ups

Verified on Node v26.13.1 only. No Chromium, Firefox, alternative JS engines or non-JS runtime comparison, no browser UI tests and no formal JSON interoperability proof. This review is falsification evidence, **not** a production patch or release approval.

- **C1-A cross-runtime parity:** re-run golden hashes under Chromium and Firefox and at least one non-JS JSON implementation; classify serializer escape/ordering differences, no code changes.
- **C1-B mutation & normalization:** exact immutable-chain tampering matrices (NFC/NFD, escaped/unescaped, lone-surrogate replacement) and verify rejection/roundtrip; no code changes.
- **C1-C schema seam:** propose a versioned canonical-v3 policy with concrete migration acceptance/negative tests; design-only, no production edits.

All follow-up dispatches must be operator-owned OCP prompts with exact identities and explicit receipt verification.
