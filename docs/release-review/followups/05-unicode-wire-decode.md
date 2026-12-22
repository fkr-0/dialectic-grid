# DG05 Unicode wire-byte decode boundary — C1-B follow-up

- Canonical OCP: `DIALECTIC-GRID-20261120-DG05-C1-B-01-20261120-7F03D4`
- Unique identity: `DG05-C1-B-FU-WIRE-DECODE-20261120-A`
- Parent: `DIALECTIC-GRID-02-CHAIN-TAMPER-MATRIX-20261120-57B7AA`
- Pinned HEAD confirmed: `25b4265de3afcd0847f22a4fe389b73e6662857a`
- Host-only Node v26.13.1; original source, Git state and sibling reports untouched.

## Finding

**Confirmed byte-level ambiguity in nonfatal UTF-8 decoding.** One malformed `ff` byte or a truncated `e2 82` sequence in place of a literal U+FFFD (`ef bf bd`) is silently replaced with U+FFFD by default `TextDecoder`. The resulting JSON passes `GridWorkspace.importDocument` and its immutable hash-chain and replay checks unchanged. The same happens when malformed UTF-8 encoding `ed a0 80` of a surrogate replaces three literal U+FFFD characters: nonfatal decoding produces three replacement characters and the document imports. The chain authenticates the *decoded JS values*, not the byte-level representation or the validity of the input bytes. This is not a SHA-256 collision, chain forgery or independent proof of authorship; there are multiple byte strings mapping to the same hashed value.

`TextDecoder("utf-8",{fatal:true})` rejects every invalid-byte case before `JSON.parse` with `TypeError: The encoded data was not valid for encoding utf-8`. Valid raw U+FFFD and valid escaped lone-surrogate JSON remain separate policy choices: fatal UTF-8 decoding accepts both, and JSON.parse preserves escaped U+D800 as an unpaired JS UTF-16 unit.

## Source boundary

- `web/app.mjs:711-719`: user-imported file passes through `file.text()` then `JSON.parse`, then `GridWorkspace.importDocument`; no explicit strict byte-validation step is shown.
- `web/core.mjs:7-16`: JSON-based clone and UTF-16 string validation do not reject unpaired surrogates.
- `web/core.mjs:68-84`: hash preimage is `JSON.stringify` and digest input `TextEncoder().encode(text)`; no original file-byte binding.
- `web/core.mjs:95-113,148-163`: object-level record reserialization and hash verification.
- `web/core.mjs:197-205`: document/grid/replay checks, operating after parsing.

## Reproduction

From repository root, with Node v26.13.1 (the exact command run):

~~~bash
node --input-type=module -e 'import {GridWorkspace} from "./web/core.mjs";const ts="2026-11-20T00:00:00.000Z";for(const marker of ["\uFFFD","\uFFFD\uFFFD\uFFFD","\uD800"]){const w=await GridWorkspace.create({rows:1,columns:1,author:"probe",timestamp:ts});await w.editCell(0,{thesis:"X"+marker+"Y",antithesis:"",synthesis:""},{author:"probe",timestamp:ts});const raw=Buffer.from(await w.exportJson(),"utf8");let needle=Buffer.from(marker,"utf8");if(marker==="\uD800")needle=Buffer.from("\\ud800");const idx=raw.indexOf(needle);console.log("MARKER",JSON.stringify(marker),"index",idx,"needle",needle.toString("hex"));for(const [name,repl] of [["unchanged",needle],["ff",Buffer.from([255])],["surrogate-utf8",Buffer.from([237,160,128])],["truncated-utf8",Buffer.from([226,130])]]){if(idx<0)continue;const bytes=Buffer.concat([raw.subarray(0,idx),repl,raw.subarray(idx+needle.length)]);for(const fatal of [false,true]){try{const decoded=new TextDecoder("utf-8",{fatal}).decode(bytes);const parsed=JSON.parse(decoded);await GridWorkspace.importDocument(parsed);console.log(name,"fatal="+fatal,"ACCEPT",JSON.stringify(parsed.grid.cells[0].thesis))}catch(e){console.log(name,"fatal="+fatal,"REJECT",e.name+": "+e.message)}}}}'
~~~

Observed output (`index=220` in each compact fixture):

~~~text
MARKER "�" index 220 needle efbfbd
unchanged fatal=false ACCEPT "X�Y"
unchanged fatal=true ACCEPT "X�Y"
ff fatal=false ACCEPT "X�Y"
ff fatal=true REJECT TypeError: The encoded data was not valid for encoding utf-8
surrogate-utf8 fatal=false REJECT Error: document state does not match immutable provenance replay
surrogate-utf8 fatal=true REJECT TypeError: The encoded data was not valid for encoding utf-8
truncated-utf8 fatal=false ACCEPT "X�Y"
truncated-utf8 fatal=true REJECT TypeError: The encoded data was not valid for encoding utf-8
MARKER "���" index 220 needle efbfbdefbfbdefbfbd
unchanged fatal=false ACCEPT "X���Y"
unchanged fatal=true ACCEPT "X���Y"
ff fatal=false REJECT Error: document state does not match immutable provenance replay
ff fatal=true REJECT TypeError: The encoded data was not valid for encoding utf-8
surrogate-utf8 fatal=false ACCEPT "X���Y"
surrogate-utf8 fatal=true REJECT TypeError: The encoded data was not valid for encoding utf-8
truncated-utf8 fatal=false REJECT Error: document state does not match immutable provenance replay
truncated-utf8 fatal=true REJECT TypeError: The encoded data was not valid for encoding utf-8
MARKER "\ud800" index 220 needle 5c7564383030
unchanged fatal=false ACCEPT "X\ud800Y"
unchanged fatal=true ACCEPT "X\ud800Y"
ff fatal=false REJECT Error: document state does not match immutable provenance replay
ff fatal=true REJECT TypeError: The encoded data was not valid for encoding utf-8
surrogate-utf8 fatal=false REJECT Error: document state does not match immutable provenance replay
surrogate-utf8 fatal=true REJECT TypeError: The encoded data was not valid for encoding utf-8
truncated-utf8 fatal=false REJECT Error: document state does not match immutable provenance replay
truncated-utf8 fatal=true REJECT TypeError: The encoded data was not valid for encoding utf-8
~~~

In these trials, the replacement was applied to the **first** matching serialized grid field, not to the provenance record. This deliberately tests whether repaired bytes can masquerade as the already-committed value. When the repaired value differs, the replay check rejects. The `\ud800` fixture tests the valid JSON escape; embedding an unpaired surrogate as raw UTF-8 would instead trigger the invalid-byte cases.

## Compatibility recommendation

1. At the **untrusted file-byte ingress**, use `const bytes = new Uint8Array(await file.arrayBuffer()); const text = new TextDecoder("utf-8", {fatal:true, ignoreBOM:false}).decode(bytes); const document = JSON.parse(text);` before existing import verification. Preserve historical decoded-string hashing and existing schema v1/v2; do not normalize or rehash old documents.
2. Specify an explicit policy for UTF-8 BOM and lone-surrogate JSON escapes. Fatal byte decoding rejects malformed bytes but does **not** reject legal JSON `"\\ud800"` escapes; if scalar-only strings are required, add schema-versioned validation rather than silently altering historic hashes.
3. Treat hashes as integrity checks for decoded data, not signatures or cryptographic attestations of raw file bytes. If raw byte provenance is required, separately authenticate bytes or signed manifests.

## Uncertainty and follow-up

- This is Node `TextDecoder` evidence, not a measured browser `Blob.text()` implementation or a cross-runtime matrix. `file.text()` normally uses replacement decoding, but browser behavior should be independently confirmed.
- No production source edited; no browser UI, network, devices, CI or Git mutations. The malformed strings are test fixtures built in process only.
- Narrow follow-up: test BOM and invalid UTF-8 *in provenance fields* versus in grid-only fields, including both strict decoding and replay result, to distinguish a hash failure from a byte-decoder rejection.
- Additional independent seams: browser `Blob.text()` parity and JSON escaped unpaired-surrogate policy; each should produce independent evidence without competing source writes.
