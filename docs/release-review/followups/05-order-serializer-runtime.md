# JSON.stringify cross-runtime preimages — DG05 C1-B/C

- Canonical OCP: `DIALECTIC-GRID-20261120-DG05-C1-B-03-C-20261120-2051B5`
- Identity: `DG05-C1-B-C-FU-STRINGIFY-CROSSRUNTIME-20261120-C`
- HEAD verified: `25b4265de3afcd0847f22a4fe389b73e6662857a`
- Host only; only this new document is owned.

## Source contract

`web/core.mjs:68-76` builds ordered preimage fields `sequence,timestamp,author,description,change,previousHash`; nested `change` order is inherited from JS. `web/core.mjs:79-84` hashes UTF-8 via `TextEncoder` and WebCrypto SHA-256. `web/core.mjs:93-113,148-163` validates fields, predecessor and digest; `web/core.mjs:7-16` clone uses JSON roundtrip and does not normalize Unicode. Prior `05-unicode-tamper-matrix.md` and `05-unicode-order-parity.md` were read first.

## Installed versions / commands

- `git rev-parse HEAD` → pinned hash above.
- `node --version` → `v26.13.1`; probe `node --input-type=module -e '<script below>'`.
- `bun --version` → `1.3.5`; probe `bun -e '<script below>'`.
- `deno --version` → `deno 2.9.8`, V8 `15.0.245.2-rusty`; probe `deno eval --ext=js '<script below>'`.
- `python3 --version` → `Python 3.14.10`.
- `command -v node nodejs qjs quickjs js d8 bun deno python3` → installed `/usr/bin/node`, `/usr/bin/d8`, `/usr/bin/bun`, `/usr/bin/deno`, `/usr/bin/python3` (exit 1 due absent entries). `d8 --eval` failed because it is **Android R8/D8 compiler**, not the V8 shell: `Unsupported source file type`. QuickJS and SpiderMonkey not found; no installs.

~~~javascript
const cases={slash:"a/b",astral:"😀",control:"A\n\t\u0001",lone:"\uD800",nfc:"é",nfd:"e\u0301",numbers:[-0,1e-7,1e-6,1e21,1e20,0.00000123,9007199254740991,1.2345678901234567]};
for(const [k,v] of Object.entries(cases)){
 const p=JSON.stringify({sequence:1,timestamp:"2026-11-20T00:00:00.000Z",author:"probe",description:"case",change:{kind:"probe",value:v},previousHash:"0".repeat(64)});
 const b=new TextEncoder().encode(p);
 console.log(k+" | "+p+" | "+Array.from(b,x=>x.toString(16).padStart(2,"0")).join("")+" | "+Array.from(new Uint8Array(await crypto.subtle.digest("SHA-256",b)),x=>x.toString(16).padStart(2,"0")).join(""));
}
~~~

All three commands exited 0, producing identical four-column stdout (case | preimage | UTF-8 hex | SHA-256) for each case, transcribed below.

## Exact stdout values

### slash

- Preimage: `{"sequence":1,"timestamp":"2026-11-20T00:00:00.000Z","author":"probe","description":"case","change":{"kind":"probe","value":"a/b"},"previousHash":"0000000000000000000000000000000000000000000000000000000000000000"}`
- UTF-8 hex: `7b2273657175656e6365223a312c2274696d657374616d70223a22323032362d31312d32305430303a30303a30302e3030305a222c22617574686f72223a2270726f6265222c226465736372697074696f6e223a2263617365222c226368616e6765223a7b226b696e64223a2270726f6265222c2276616c7565223a22612f62227d2c2270726576696f757348617368223a2230303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030227d`
- SHA-256: `0fdb3d137b19b8811ec18ffbd8b7d38c9863ce022c545107011a3e0400fc1ddf`
- AuditTrail: native ACCEPT; altered value with unchanged digest REJECT (`audit record 1 hash mismatch`).

### astral

- Preimage: `{"sequence":1,"timestamp":"2026-11-20T00:00:00.000Z","author":"probe","description":"case","change":{"kind":"probe","value":"😀"},"previousHash":"0000000000000000000000000000000000000000000000000000000000000000"}`
- UTF-8 hex: `7b2273657175656e6365223a312c2274696d657374616d70223a22323032362d31312d32305430303a30303a30302e3030305a222c22617574686f72223a2270726f6265222c226465736372697074696f6e223a2263617365222c226368616e6765223a7b226b696e64223a2270726f6265222c2276616c7565223a22f09f9880227d2c2270726576696f757348617368223a2230303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030227d`
- SHA-256: `f202345266d0e4a7e224aa8f53975c670a560532e575ff32b8f72c335524afeb`
- AuditTrail: native ACCEPT; altered value with unchanged digest REJECT (`audit record 1 hash mismatch`).

### control

- Preimage: `{"sequence":1,"timestamp":"2026-11-20T00:00:00.000Z","author":"probe","description":"case","change":{"kind":"probe","value":"A\n\t\u0001"},"previousHash":"0000000000000000000000000000000000000000000000000000000000000000"}`
- UTF-8 hex: `7b2273657175656e6365223a312c2274696d657374616d70223a22323032362d31312d32305430303a30303a30302e3030305a222c22617574686f72223a2270726f6265222c226465736372697074696f6e223a2263617365222c226368616e6765223a7b226b696e64223a2270726f6265222c2276616c7565223a22415c6e5c745c7530303031227d2c2270726576696f757348617368223a2230303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030227d`
- SHA-256: `10d98b0c2e4793cb0c2ebf52af1e49b91e43a2b9c37a8941a46c6d0cb32a68b1`
- AuditTrail: native ACCEPT; altered value with unchanged digest REJECT (`audit record 1 hash mismatch`).

### lone

- Preimage: `{"sequence":1,"timestamp":"2026-11-20T00:00:00.000Z","author":"probe","description":"case","change":{"kind":"probe","value":"\ud800"},"previousHash":"0000000000000000000000000000000000000000000000000000000000000000"}`
- UTF-8 hex: `7b2273657175656e6365223a312c2274696d657374616d70223a22323032362d31312d32305430303a30303a30302e3030305a222c22617574686f72223a2270726f6265222c226465736372697074696f6e223a2263617365222c226368616e6765223a7b226b696e64223a2270726f6265222c2276616c7565223a225c7564383030227d2c2270726576696f757348617368223a2230303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030227d`
- SHA-256: `89904e967bbf4973aafb87c66d9712c9e23ece7094e6dc1590f18058a4bae834`
- AuditTrail: native ACCEPT; altered value with unchanged digest REJECT (`audit record 1 hash mismatch`).

### nfc

- Preimage: `{"sequence":1,"timestamp":"2026-11-20T00:00:00.000Z","author":"probe","description":"case","change":{"kind":"probe","value":"é"},"previousHash":"0000000000000000000000000000000000000000000000000000000000000000"}`
- UTF-8 hex: `7b2273657175656e6365223a312c2274696d657374616d70223a22323032362d31312d32305430303a30303a30302e3030305a222c22617574686f72223a2270726f6265222c226465736372697074696f6e223a2263617365222c226368616e6765223a7b226b696e64223a2270726f6265222c2276616c7565223a22c3a9227d2c2270726576696f757348617368223a2230303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030227d`
- SHA-256: `136dcf057f3105b15ebab4fa350510e189cf26ab14e90139c44cae8ce6b34cea`
- AuditTrail: native ACCEPT; altered value with unchanged digest REJECT (`audit record 1 hash mismatch`).

### nfd

- Preimage: `{"sequence":1,"timestamp":"2026-11-20T00:00:00.000Z","author":"probe","description":"case","change":{"kind":"probe","value":"é"},"previousHash":"0000000000000000000000000000000000000000000000000000000000000000"}`
- UTF-8 hex: `7b2273657175656e6365223a312c2274696d657374616d70223a22323032362d31312d32305430303a30303a30302e3030305a222c22617574686f72223a2270726f6265222c226465736372697074696f6e223a2263617365222c226368616e6765223a7b226b696e64223a2270726f6265222c2276616c7565223a2265cc81227d2c2270726576696f757348617368223a2230303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030227d`
- SHA-256: `1a2c97836a8d3bd725115ea4ced31753666f774f8685719f398d9251cc85069c`
- AuditTrail: native ACCEPT; altered value with unchanged digest REJECT (`audit record 1 hash mismatch`).

### numbers

- Preimage: `{"sequence":1,"timestamp":"2026-11-20T00:00:00.000Z","author":"probe","description":"case","change":{"kind":"probe","value":[0,1e-7,0.000001,1e+21,100000000000000000000,0.00000123,9007199254740991,1.2345678901234567]},"previousHash":"0000000000000000000000000000000000000000000000000000000000000000"}`
- UTF-8 hex: `7b2273657175656e6365223a312c2274696d657374616d70223a22323032362d31312d32305430303a30303a30302e3030305a222c22617574686f72223a2270726f6265222c226465736372697074696f6e223a2263617365222c226368616e6765223a7b226b696e64223a2270726f6265222c2276616c7565223a5b302c31652d372c302e3030303030312c31652b32312c3130303030303030303030303030303030303030302c302e30303030303132332c393030373139393235343734303939312c312e323334353637383930313233343536375d7d2c2270726576696f757348617368223a2230303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030303030227d`
- SHA-256: `77a6be52c090deb6d9269a9ab3b373456f7d7da0edfe168685bcfce552f1ff97`
- AuditTrail: native ACCEPT; altered value with unchanged digest REJECT (`audit record 1 hash mismatch`).

## AuditTrail control

Run `node --input-type=module -e '<import AuditTrail from ./web/core.mjs; import createHash from node:crypto; build each above record; hash JSON.stringify(record); AuditTrail.fromRecords([record]); change value without rehash; repeat>'`.

Exact stdout:
~~~text
slash native ACCEPT
slash tampered REJECT audit record 1 hash mismatch
astral native ACCEPT
astral tampered REJECT audit record 1 hash mismatch
control native ACCEPT
control tampered REJECT audit record 1 hash mismatch
lone native ACCEPT
lone tampered REJECT audit record 1 hash mismatch
nfc native ACCEPT
nfc tampered REJECT audit record 1 hash mismatch
nfd native ACCEPT
nfd tampered REJECT audit record 1 hash mismatch
numbers native ACCEPT
numbers tampered REJECT audit record 1 hash mismatch
~~~

This isolates byte serialization. Arbitrary `change.kind="probe"` passes `AuditTrail.fromRecords`, but need not pass document semantic replay via `GridWorkspace.importDocument`.

## Python json: explicitly NON-parity

`python3 -c 'import json; v=[-0.0,1e-7,1e-6,1e21,1e20,0.00000123,9007199254740991,1.2345678901234567];print(json.dumps(v,separators=(",",":")))' ` stdout:
~~~text
[-0.0,1e-07,1e-06,1e+21,1e+20,1.23e-06,9007199254740991,1.2345678901234567]
~~~
JS stdout array: `[0,1e-7,0.000001,1e+21,100000000000000000000,0.00000123,9007199254740991,1.2345678901234567]`. Python defaults escape astral as `"\\ud83d\\ude00"`, NFC as `"\\u00e9"`. With `ensure_ascii=False,separators=(",",":")`, Python's isolated NFC preimage happened to match the JS hex and digest `136dcf057f3105b15ebab4fa350510e189cf26ab14e90139c44cae8ce6b34cea`; this is not a general parity guarantee. Lone surrogate output and UTF-8 encoding need explicit handling.

## Conclusions / compatibility

- Literal slash (`2f`), astral UTF-8 (`f09f9880`), controls escaped (`5c6e5c745c7530303031`), lone surrogate escaped (`5c7564383030`), NFC (`c3a9`) vs NFD (`65cc81`) and number formatting are stable across the installed three JS runtimes.
- Canonical digest ABI is *ECMAScript JSON.stringify + TextEncoder UTF-8* including ordered nested keys, UTF-16 surrogate policy and binary64 formatting. Preserve original strings (no implicit NFC normalization). For non-JS producers use golden-vector conformance; ordinary Python `json.dumps` is not compatible.
- No independent non-V8 engine, older Node runtime, or future runtime is verified. This is chain consistency, not author authentication: a complete recomputed chain can verify.
- Narrow next step: check a cross-language serializer against these fixed vectors, and separately test exponent boundaries and inherited numeric-like property ordering.

## Dispatch limitation

The authenticated OCP tools present expose prompt catalog **read/search**, prompt composition of existing entries and task lifecycle, but no catalog creation or `ocp_task_dispatch` endpoint. No three actual dispatches can be verified or claimed. This lane is restricted to this documentation path; three uniquely identified executable work briefs are included in the canonical checkpoint `followUpTasks`, without adding unauthorized prompt files. Operator must admit catalog prompts and dispatch via canonical OCP; do not substitute browser clicks or legacy queues.
