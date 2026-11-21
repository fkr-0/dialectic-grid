# DG07 — JSON wire versus reserialized fallback

- OCP: DIALECTIC-GRID-20261120-DG07-JSON-WIRE-NORMALIZATION-20261120-009CA3
- Parent: DIALECTIC-GRID-07-FU-WIRE-JSON-FALLBACK-PROMPT-20261120-0926EC
- Source: pinned `7f07e440acdb1cd5dc9b975ec1f69b23424e27e5`, isolated clean worktree at start.
- Scope: fake transports, no source changes, network, or provider calls.
- Reproduce: `node docs/release-review/07-fu-json-wire-normalization.fixture.mjs` (assertions exit 0).

## Directly observed implementation

- `web/analysis.mjs:8`: MAX_PROVIDER_RESPONSE_BYTES = 256 * 1024.
- `web/analysis.mjs:583-588`: inner assistant JSON is trimmed and length-checked in JavaScript UTF-16 code units.
- `web/analysis.mjs:638-642`: real text() body preferred; json()-only fake transport is reserialized with JSON.stringify, then its JavaScript string length is capped at 262144, parsed and passed into assistant-content validation.
- `web/analysis.mjs:550-571`: prompt composition expects `localReport.cells`; fixture supplies it.
- `docs/release-review/07-followup-stream-budget.md`: describes streaming/size/timeout ownership, so this review isolates serialization fidelity. The requested `07-fu-wire-json-fallback.md` does **not** exist at pinned HEAD; overlap against its contents cannot be established.

## Measured assertions

`wireBytes` and `reconstructedBytes` use `Buffer.byteLength(..., 'utf8')`; both transports return the same semantic assistant content for the small valid JSON cases.

| Case | Wire UTF-8 bytes | Reconstructed bytes | Same wire bytes? | text() | json()-only |
| --- | ---: | ---: | :---: | --- | --- |
| Escaped Unicode object key | 189 | 184 | No | Accept | Accept |
| Trailing JSON whitespace | 187 | 184 | No | Accept | Accept |
| Duplicate keys | 212 | 198 | No | Accept | Accept |
| Astral 😀 in nested assistant content | 186 | 186 | Yes | Accept | Accept |
| ASCII whitespace envelope exactly 262144 | 262144 | 184 | No | Accept | Accept |
| ASCII whitespace envelope 262145 | 262145 | 184 | No | **Reject** | **Accept** |
| 70000 astral code points in summary | 280182 | 280182 | Yes | **Accept** | **Accept** |

Astral row: both paths accept 280182 UTF-8 bytes because `raw.length === 140182` UTF-16 units. Thus the nominal 256-KiB response limit is **not** a UTF-8 byte limit. The 262145-row acceptance difference is caused by json()-only reconstruction discarding trailing whitespace; it proves that code cannot enforce original wire-byte budget after json() has consumed the body. JSON.parse accepts duplicate keys (last value wins), which makes reconstructing original duplicate occurrences impossible. Unicode escapes are likewise normalized; astral characters alone do not necessarily change byte sequence.

## Minimal mitigation proposal (not implemented)

1. Define `MAX_PROVIDER_RESPONSE_BYTES` explicitly as raw **UTF-8 bytes** and enforce incrementally on response.body stream before any text decoding or parsing, counting all whitespace and raw escape bytes. For environments lacking a stream reader, obtain bounded bytes via an alternative that actually preserves bytes or fail closed; do not claim raw-wire accounting for json()-only responses.
2. Keep JSON-only injected transport behavior explicitly test-only or mark its budget as `post-parse normalized` with a separate policy. Never treat `JSON.stringify(await response.json())` as wire evidence.
3. Preserve a second, separate code-point/semantic-content budget for inner assistant content; record exact boundary cases at 262144/262145 and surrogate-pair behavior.
4. Decide whether duplicate-key rejection is required. If required, reject at a raw tokenizer before JSON.parse; post-parse traversal cannot detect duplicates.

## Bounded follow-up ownership

1. `DG07-JSON-WIRE-BYTE-GUARD-20261120-A`: independent verification of byte-accurate streamed budget using fake Response/ReadableStream; own a new fixture and report only, pinned code read-only; verify 262144/262145, chunk boundaries, malformed UTF-8, Content-Length mismatch. Compare to existing stream-budget task and avoid overlapping edits.
2. `DG07-JSON-DUPKEY-LEXER-20261120-B`: independent parser semantics review; own a unique fixture/report only. Cover duplicate keys at top and nested envelope/content, escaped duplicate spellings and JSON.parse behavior, spec/compatibility recommendation.
3. `DG07-JSON-TRANSPORT-PARITY-20261120-C`: integration seam regression review; own unique fake transport fixture/report only. Compare text(), json(), throwing text(), missing stream, and equivalent semantic bodies; verify local report preserved and error sanitization via analyzeGrid; no source changes.

Each follow-up inherits the host-only, isolated worktree, pinned source, no-network/no-provider/no-CI/no-push/no-tag/no-deploy/no-hardware restrictions, and must read both operator and fleet skills and propagate the mandatory recursive delegation contract and special campaign rule verbatim when creating any child prompt. No replacement next.md.
## Operator delivery receipts (2026-11-20)

`chatgpt-ops run ... --project dialectic-grid --priority 80` completed with exit 0. Three distinct sends returned `running`:

| Prompt | Operator short ref | Observed state |
| --- | --- | --- |
| DG07-JSON-RAW-ESCAPE-DUPKEY-20261120-A | 2450a | sent → running |
| DG07-JSON-ASTRAL-BOUNDARY-20261120-B | 54b54 | sent → running |
| DG07-JSON-FALLBACK-MISSING-TEXT-20261120-C | 0a41b | sent → running |

Prompt artifacts are separate, uniquely named `*.prompt.md` files in this directory. These are dispatch receipts only, **not** verification of child results. No source files were touched.

