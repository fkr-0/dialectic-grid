# DG07 — Unicode re-encoding and malformed UTF-8 parity

Canonical task: `DIALECTIC-GRID-DG07-UNICODE-REENCODE-FU-20261121-20261121-225A0F`  
Parent: `DIALECTIC-GRID-07-RESOURCE-BYTE-HEADER-FU-20261121-C-20261121-7CB2C4`  
Pinned baseline: `25b4265de3afcd0847f22a4fe389b73e6662857a`

## Reproduce

```sh
node tests/07-resource-byte-header-fu.mjs
node tests/07-unicode-reencode-fu.mjs
```

Observed Node v26.13.1: new oracle exits **0**, 14 cases. No production edits, external requests, or hardware operations.

## Measured counters and outcomes

Stream length is the actual `Uint8Array` byte length before decoding. `decodedUtf16Units` is JS string `.length` after nonfatal `TextDecoder`; `reencodedBytes` is `TextEncoder.encode(decoded)`. These are **different metrics**. A replacement U+FFFD occupies one UTF-16 code unit but three UTF-8 bytes. Re-encoding is not a faithful restoration of raw input.

| Input bytes embedded in JSON padding | Raw length | Decoded UTF-16 units | U+FFFD | Re-encoded bytes | Raw-limit oracle | Native Response.json | Provider |
|---|---:|---:|---:|---:|---|---|---|
| FF | 262143 / 262144 / 262145 | same | 1 | 262145 / 262146 / 262147 | pass / pass / reject | pass ×3 | pass ×3 |
| E2 truncated before quote | 262143 / 262144 / 262145 | same | 1 | 262145 / 262146 / 262147 | pass / pass / reject | pass ×3 | pass ×3 |
| C0 AF overlong | 262143 / 262144 / 262145 | raw length | 2 | 262147 / 262148 / 262149 | pass / pass / reject | pass ×3 | pass ×3 |
| ED A0 80 surrogate encoding | 262143 / 262144 / 262145 | raw length | 3 | 262149 / 262150 / 262151 | pass / pass / reject | pass ×3 | pass ×3 |
| ASCII backslash-u D800 inside JSON string | 262144 | 262144 (prior to JSON parse) | 0 | 262144 | pass | pass | pass |
| FF in bare JSON position | 262145 | 262145 | 1 | 262147 | reject | SyntaxError | SyntaxError |

The strict oracle counts chunks, rejects as soon as the cumulative raw byte count **exceeds** 262144, and accepts equality **only on EOF**. Provider acceptance above 262144 demonstrates no equivalent byte gate along its native-JSON path; it does not prove absence of unrelated resource bounds.

### Representative SHA-256 evidence

| Fixture | Raw SHA-256 | Re-encoded SHA-256 |
|---|---|---|
| FF / 262143 | `e174cdf02bcc0778a4f71a59c0173ede4a06403f922886476744a11446cc91ea` | `1496ccaa15f0b249f28bf0b9197ff4176c5e20657fb4095979f06bccf0ac3850` |
| FF / 262144 | `22489b8705bdc5af3de7219e60be90b9139dcccfe4d4bec92f4e27b895d4133b` | `eacc91f8943d4b10920cb77469f49779a894b4c5200781a0291ddca9339566ae` |
| FF / 262145 | `ab85b2e3d6e7e25de04d289772c5d99070b3557bed7590cb310246ce5c8fda4a` | `01dc2c03e0918b599846925c9d2f45e82ce0733834dcea01068743842d730750` |
| ED A0 80 / 262144 | `5627ebd6f4306b3a15538a84bb2950e75382bbaa326ca788858046f1292d4e64` | `80f48767c240806fb66dc675796e0530f8af777a442228bd712f24ae9a1cdbea` |
| Escaped D800 / 262144 | `cfc691bb19a57a2f69595ddbe80567823b1ce9d108447b77846e94362ddb9841` | identical |
| Bare FF / 262145 | `d1f4c198fb3aacbdd5f4795b20309363b0275996c0f12dae5930bd3dcba6951b` | `883fa7356b8e04a6d2f12eec70159297f7a67c76d7a2f192ce3283b51ccfee2e` |

All 14 fixtures print both hashes, counters, and explicit parser/provider outcomes in stdout.

## Important distinctions and caveats

- The escaped sequence `\\uD800` is ASCII source bytes representing JSON escape syntax, **not malformed UTF-8**. `JSON.parse` can preserve an unpaired surrogate as a JS value; the raw JSON text has no replacement until an application serializes or encodes that value.
- A malformed byte in a JSON string becomes replacement text under Node's nonfatal UTF-8 decoder and can yield **accepted JSON**. A malformed byte at a JSON token position yields a `SyntaxError`; byte recovery does not repair arbitrary JSON grammar.
- Invalid-byte byte patterns and U+FFFD counts are runtime observations, not a guarantee across all parser implementations. `TextDecoder({fatal:true})` would instead reject malformed input.
- The strict meter is a small local reference, not production code. Its in-memory stream source preallocates input and enqueues chunks; this cannot prove peak retained memory, network compression framing, actual socket cancellation, or native `Response.json()` memory use.
- `Response.json()` and provider fetch are supplied local bytes. These cases do not exercise HTTP headers, transport streaming interleavings, browser behavior, or cancellation races. A separate streaming-native and escaped-surrogate-value probe is warranted.
- **Budget policy:** decide whether to reject malformed UTF-8 independently, meter original stream bytes before any text conversion, and never substitute UTF-16 length or re-encoded bytes for the original byte count.
