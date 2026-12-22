# DG05 C1-A — cross-runtime JSON/hash parity (2026-11-20)

OCP: `DIALECTIC-GRID-01-CROSS-RUNTIME-PARITY-20261120-FFA368`
Child identity: `DG05-UNICODE-C1-A-CROSS-RUNTIME-20261120`.
Parent: `DIALECTIC-GRID-DG05-FU-UNICODE-CANON-20261120-C1-20261120-161905`.
Pinned HEAD verified: `25b4265de3afcd0847f22a4fe389b73e6662857a`.
HOST ONLY, read-only production and sibling work. No network, browser UI, Git mutations or deployment.

## Source contract and provenance

- `web/core.mjs:68-84`: SHA-256 preimage is `JSON.stringify` of exactly six fields in explicit top-level order, UTF-8 encoded by `TextEncoder`; nested `change` retains JS enumeration order.
- `web/core.mjs:11-20,87-157`: limits count UTF-16 code units, JSON clone and verification preserve JSON-serializable inputs without normalization.
- `web/core.mjs:174-183,216-247`: import replay checks JSON equality, not semantic Unicode equivalence.
- Parent `docs/release-review/followups/05-unicode-canonical.md` establishes eight successful Node golden tests plus three key-order fixtures; the current experiment is independent Python parity, not a repeat claim of browser coverage.

## Reproduction: fixed audit payload

Run from repository root; commands write no files. Runtime output: Node `v26.13.1`, Python `3.14.10`.

```bash
node --input-type=module -e 'import {AuditTrail} from "./web/core.mjs";const t="2026-11-20T00:00:00.000Z";for(const [name,value] of [["NFC","é"],["NFD","e\u0301"],["astral","😀"],["high","\uD800"],["low","\uDC00"],["escape","quote\" slash\\ newline\n tab\t"]]){const a=new AuditTrail();const r=await a.append({timestamp:t,author:"probe",description:"keys",change:{kind:"probe",value}});console.log(name,JSON.stringify(r.change),r.hash)}'
python3 -c 'import json,hashlib;z="0"*64;t="2026-11-20T00:00:00.000Z";vals=[("NFC","é"),("NFD","e\u0301"),("astral","😀"),("high","\ud800"),("low","\udc00"),("escape","quote\" slash\\ newline\n tab\t")];[(lambda p:print(n,hashlib.sha256(json.dumps(p,ensure_ascii=True,separators=(",",":")).encode()).hexdigest()))({"sequence":1,"timestamp":t,"author":"probe","description":"keys","change":{"kind":"probe","value":v},"previousHash":z}) for n,v in vals]'
python3 -c 'import json,hashlib;z="0"*64;t="2026-11-20T00:00:00.000Z";vals=[("NFC","é"),("NFD","e\u0301"),("astral","😀"),("escape","quote\" slash\\ newline\n tab\t")];[(lambda p:print(n,hashlib.sha256(json.dumps(p,ensure_ascii=False,separators=(",",":")).encode("utf-8")).hexdigest()))({"sequence":1,"timestamp":t,"author":"probe","description":"keys","change":{"kind":"probe","value":v},"previousHash":z}) for n,v in vals]'
```

| Input | Node core.mjs | Python ensure_ascii=True | Python ensure_ascii=False |
| --- | --- | --- | --- |
| NFC | `76f008f211e8e86f480dad03b3d5e0268677e89d0852ce4906b428ba77d28814` | `bca50e8bfbd001c4f323c5c7d33d8ab9be803a81fb0b2a4d556ff72d92b8bf5f` | same as Node |
| NFD | `4ec72f3f6777ece67baba26e19249b39393433d7ee4a3dd2fc3583c3cbd4697e` | `54d32f4641709e063baf9dd2b969b97c15e83a6178908baff0f07173bffc8d2d` | same as Node |
| astral | `debf0c1dc53b571642124c3400ed8e1b93b1678afda2513d64b01fb3aae50af2` | `d0fca1add17fbc319f9c8ad792976d484402cfafefe727d001e9e33aec62116f` | same as Node |
| lone high | `6fef4d87647e264d4f54aeba1d94bfa19132623d2aee415eca38f084a7a4129c` | same as Node | not UTF-8 encodable without surrogate policy |
| lone low | `c6cde4ed7846abe8be733f8fb17f64fb11599be21e962d30d0ecf9da916fed90` | same as Node | not UTF-8 encodable without surrogate policy |
| escapes | `d01d31a67c2af1c02a25636012829576c22e60a9eddcecc162f3736fe6d4f555` | same as Node | same as Node |

Classification: **serializer difference, not cryptographic difference**. Python's default escapes printable non-ASCII (`\u00e9`, `\ud83d\ude00`) whereas JS emits literal UTF-8 characters in the JSON text. Both retain ASCII escape syntax for lone surrogates. Python `ensure_ascii=False` matches four valid-string payload hashes, but is insufficient for lone-surrogate preimages under strict UTF-8.

## Nested key-order probe

```bash
node --input-type=module -e 'import {AuditTrail} from "./web/core.mjs";const t="2026-11-20T00:00:00.000Z";for(const [n,c] of [["ab",{kind:"probe",a:1,b:2}],["ba",{b:2,a:1,kind:"probe"}],["numeric",{kind:"probe",2:"two",10:"ten",a:1}],["nested",{kind:"probe",outer:{z:1,a:2}}]]){let a=new AuditTrail();let r=await a.append({timestamp:t,author:"probe",description:"keys",change:c});console.log(n,JSON.stringify(r.change),r.hash)}'
```

Observed: `ab` = `92df77746acca7034cd6e865fbb76e3200884c0c691fd61edf479ef69b26cac2`; `ba` = `ce3e8fbdfe4fc396fb799a75759abda7a1d2015972ad04e98e86b5c6867dc11d`; `numeric` = `0f7f0d90cb026cfdc88a99cfef64f69d1a144f60a430bb7189f0a5a576ec2f2f`; `nested` = `3d0836913976cbbf0cf8159e373814012f9fa593b27562da53c9278b10fe83ef`. JS serializes numeric index-like keys `2`, `10` ahead of ordinary keys, ascending numerically, including inside nested objects. Python preserves insertion order and **does not automatically apply this sorting**; cross-language parity requires a JS-compatible enumeration algorithm, not just `sort_keys=True` (which differs).

## Recommendations and limits

1. For web-v1/v2 verification, preserve historical raw JSON preimages and the JavaScript serialization contract; never normalize NFC/NFD or sort keys during import.
2. For Python consumers, implement/test JS-style own-key enumeration recursively and JS-compatible string escaping, especially unpaired surrogates, before claiming parity.
3. For a future v3 format, independently specify canonical byte grammar, Unicode/surrogate policy, normalization policy, numeric semantics and versioned golden vectors.
4. **Confidence:** high for observed Node/Python vectors and mismatch mechanism; limited for interoperability. No browser engine was exercised; no second JS engine, numeric edge-case suite or all-input equivalence proof. Browser parity remains an explicit follow-up.

No source or production files were modified.
