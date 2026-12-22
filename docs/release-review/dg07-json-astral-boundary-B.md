# DG07 JSON astral / byte-boundary falsification (B)

- OCP: `DIALECTIC-GRID-DG07-JSON-ASTRAL-BOUNDARY-20261120-B-PROMPT-20261120-600BEC`
- Parent: `DIALECTIC-GRID-20261120-DG07-JSON-WIRE-NORMALIZATION-20261120-009CA3`
- Pinned HEAD: `7f07e440acdb1cd5dc9b975ec1f69b23424e27e5` (isolated detached worktree)
- Scope: this report and `dg07-json-astral-boundary-B.test.mjs`; fake transports only, no provider/network.
- Parent document `docs/release-review/07-fu-json-wire-normalization.md` was absent at pinned HEAD and absent on the original checkout when checked; its conclusions could not be cross-checked.

## Reproduction

`node docs/release-review/dg07-json-astral-boundary-B.test.mjs` exited 0 (Node v26.13.1). The fixture computes `string.length`, `Buffer.byteLength(raw, "utf8")`, and bytes of `JSON.stringify(JSON.parse(raw))`; it asserts exact 262144/262145 metric targets and equivalence of fake text/json-only outcomes. Both transports expose a JSON envelope with assistant content containing a nested JSON object.

| Character / metric used to fit | Target | UTF-16 units | Raw UTF-8 bytes | Reconstructed bytes | text / json-only |
|---|---:|---:|---:|---:|---|
| 😀 / units | 262144 | 262144 | 524230 | 524230 | accept / accept |
| 😀 / units | 262145 | 262145 | 524231 | 524231 | reject / reject |
| 😀 / bytes | 262144 | 131102 | 262144 | 262144 | accept / accept |
| 😀 / bytes | 262145 | 131103 | 262145 | 262145 | **accept / accept** |
| e + combining acute / units | 262144 | 262144 | 393187 | 393187 | accept / accept |
| e + combining acute / units | 262145 | 262145 | 393188 | 393188 | reject / reject |
| e + combining acute / bytes | 262144 | 174782 | 262144 | 262144 | accept / accept |
| e + combining acute / bytes | 262145 | 174783 | 262145 | 262145 | **accept / accept** |
| lone high surrogate / units or bytes | 262144 | 262144 | 262144 | 262144 | accept / accept |
| lone high surrogate / units or bytes | 262145 | 262145 | 262145 | 262145 | reject / reject |

All fixture cases have identical raw and reconstructed bytes, so this corpus isolates byte-versus-code-unit enforcement, **not** lexical JSON normalization. The lone surrogate is JSON-escaped (ASCII `\\ud800`); its encoded envelope therefore does not exceed the byte limit at the unit limit. Escaped surrogate handling is not evidence of a Unicode scalar validation policy.

## Source evidence

- `web/analysis.mjs:8`: `MAX_PROVIDER_RESPONSE_BYTES = 256 * 1024`.
- `web/analysis.mjs:583–588`: `parseJsonObject` trims, enforces `trimmed.length`, then calls `JSON.parse`.
- `web/analysis.mjs:638–642`: successful response chooses `response.text()` or serializes `response.json()`, enforces `raw.length`, parses, extracts assistant content and invokes `parseJsonObject`.
- `web/analysis.mjs:612–628`: provider request, entirely intercepted by injected `fetchImpl`; no real I/O occurred.
- `web/analysis.mjs:574–580`: assistant content extraction; fixture uses string content only.

## Minimal byte-safe contract

1. A **raw-wire byte budget** means count actual received UTF-8 octets *before decoding*, with a bounded stream reader. A JavaScript string after `response.text()` cannot prove original octet length (invalid UTF-8 replacement and re-encoding can change it).
2. For injected `text()`-only transports, explicitly define a **re-encoded UTF-8 surrogate budget** via `TextEncoder.encode(raw).byteLength` (or equivalent) and label it as reconstructed, not observed wire bytes.
3. For `json()`-only injection, validate the same canonical serialization budget over `JSON.stringify(await response.json())` and make it explicit that this does **not** enforce raw-wire limits or preserve whitespace, duplicate keys, lexical escapes, or original raw bytes.
4. Apply separately documented limits to the envelope and extracted assistant-content JSON, with exact `<= 262144` accepted and `262145` rejected for the relevant byte representation. Do not rely on `.length` of JavaScript strings.
5. Enforce a bounded read **before** constructing an arbitrarily large response string; tests of fake transports alone do not prove this memory bound.

## Bounded follow-ups

- Independent streaming-byte collector check with chunk-split multibyte UTF-8 around 262144/262145, fake streams only. Do not edit this report or fixture.
- Independent malformed UTF-8 replacement comparison (wire bytes vs decoded/re-encoded bytes), fake byte streams only. Do not edit this report or fixture.
- Independent normalized JSON-only transport budget and duplicate/escaped-key semantics, fake transports only. Do not edit this report or fixture; coordinate with the existing raw-escape/dupkey lane.

No source edit, CI, network, push, tag, hardware, or provider use was performed.
