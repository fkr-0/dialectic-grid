# DG07 — JSON-only transport wire-budget bypass

- OCP: `DIALECTIC-GRID-07-FU-WIRE-JSON-FALLBACK-PROMPT-20261120-0926EC`
- Parent: `DIALECTIC-GRID-07-FU-WIRE-BYTE-STREAM-20261120-A-20261120-21EC22`
- Baseline: `25b4265`; inspected pinned `agent/dg-040-web-analysis` at `7f07e440acdb1cd5dc9b975ec1f69b23424e27e5`
- Scope: host-only, no network calls or source edits; isolated detached worktree
- Repro: `node docs/release-review/07-fu-wire-json-fallback.test.mjs` (Node exit 0, all assertions passed)

## Finding — confirmed budget bypass

`web/analysis.mjs:638-642` handles a fake/injected response exposing `json()` but not `text()` with `JSON.stringify(await response.json())`, compares `raw.length` against `MAX_PROVIDER_RESPONSE_BYTES`, then `JSON.parse(raw)`. The constant is `256 * 1024` (`web/analysis.mjs:8`). JavaScript string length counts UTF-16 code units, not original HTTP octets or even serialized UTF-8 bytes. `response.json()` has already consumed and parsed the response without a caller-controlled byte cap. Re-serialization can alter whitespace, escape spelling, key behavior, values, and length; it cannot prove any wire-budget property.

Observed fake transport outcomes:

| Fixture | UTF-16 units after stringify | UTF-8 bytes after stringify | Outcome |
| --- | ---: | ---: | --- |
| Valid envelope and `content: '{}'` | 42 | 42 | accepted |
| Envelope plus 90,000 emoji in ignored `padding` | 180,055 | 360,055 | **accepted** (over 256 KiB) |
| Envelope plus 262,144 ASCII padding | 262,199 | 262,199 | rejected: too large |
| Top-level array | 44 | 44 | rejected: missing assistant content |
| Top-level null | 4 | 4 | rejected: missing assistant content |
| Top-level object without choices | 2 | 2 | rejected: missing assistant content |
| BigInt field | not serializable | — | rejected: BigInt serialization TypeError |
| Circular field | not serializable | — | rejected: circular structure TypeError |
| Undefined root | undefined | — | rejected: TypeError reading `length` |
| Oversized object with `toJSON()` returning small envelope | 42 | 42 | **accepted** |
| Nonfinite number field | 57 | 57 | accepted; Infinity converted to null |

Note that `toJSON`, BigInt, cycles, undefined and Infinity are injected-test-transport cases: they are not possible values resulting from a genuine standards-conforming JSON parse. The Unicode mismatch is possible with an ordinary JSON HTTP body. A valid UTF-8 wire body may be far larger still due to noncanonical whitespace, duplicate keys, or escape encoding discarded by parsing. The test's byte count is of the *reserialized object*, not independently observed wire bytes; hence it is a lower bound demonstration, not a precise wire measurement.

`extractAssistantContent` at lines 574–581 accepts only a string or array of text parts inside `choices[0].message.content`, and `parseJsonObject` at lines 583–588 parses the assistant content without requiring its top level to be an object. The envelope top-level array is rejected for missing `choices`. A content string containing `[]` is accepted by `parseJsonObject` itself; the subsequent semantic sanitizer may reject its shape. This is not wire-size enforcement.

## Minimal corrective seam

1. For production fetch responses require an actual byte-readable body (`response.body.getReader()`), count `Uint8Array.byteLength` incrementally, cancel reader and abort controller as soon as the cumulative count exceeds 262,144, and enforce timeout even for never-resolving reads. Decode with fatal UTF-8 validation, then JSON.parse once.
2. If the compatibility `json()`-only injection must remain, clearly classify it as **unmetered test-only transport**, or reject it for production paths. A post-parse `TextEncoder.encode(JSON.stringify(payload)).length` check is only a serialized-representation heuristic and does not establish the original wire budget. It also runs *after* potentially unbounded parsing/allocation.
3. Keep assistant-content/semantic-shape validation separate from envelope wire accounting. Add boundary tests for exact cap, one-byte over, multibyte splits, reader cancellation, abort-ignoring mocks, canonical/noncanonical JSON wire divergence, and JSON-only test adapter behavior.

## Overlap and bounded follow-up

Existing `docs/release-review/07-followup-stream-budget.md` is a task brief covering broader streaming/timeout/content-length behavior, not a completed overlapping technical report. This artifact isolates the JSON-only compatibility branch. Three independent follow-ups should cover (a) raw wire vs normalized JSON discrepancy, (b) test-adapter contract and strict shape, and (c) streaming migration seam/timeout integration. No competing source edits are authorized.

## Reproduction

```sh
node docs/release-review/07-fu-wire-json-fallback.test.mjs
```

The script imports the pinned implementation, supplies only fake fetch responses, logs UTF-16 and reconstructed UTF-8 sizes, asserts the multibyte bypass, ordinary ASCII rejection and shrinking-toJSON acceptance. No external network request is made.

## OCP follow-up dispatch attempts (2026-11-20)

Three distinct executable prompts were created in the isolated worktree and submitted together through `chatgpt-ops run ... --project dialectic-grid --priority 80`. Each exact operator attempt was refused before delivery, without a worker receipt:

| Prompt | Derived canonical task ID | Observed outcome |
| --- | --- | --- |
| `prompts/20261120-dg07-json-wire-normalization.md` | `DIALECTIC-GRID-20261120-DG07-JSON-WIRE-NORMALIZATION-20261120-009CA3` | dispatch refused |
| `prompts/20261120-dg07-json-adapter-contract.md` | `DIALECTIC-GRID-20261120-DG07-JSON-ADAPTER-CONTRACT-20261120-EE4BA4` | dispatch refused |
| `prompts/20261120-dg07-json-stream-seam.md` | `DIALECTIC-GRID-20261120-DG07-JSON-STREAM-SEAM-20261120-09ECB3` | dispatch refused |

Exact common error: `ABC RPC remote error: fleet chatgpt/1 requires 1 safe target removals to heal window 774438108 but only 0 non-active targets are proven recyclable; refusing destructive mutation`. The independent `chatgpt-ops status` observed memory 93.48% at/above the admission ceiling of 88%, with admission disallowed. No manual tab closure, retry or bypass was attempted; operator may reconcile physical capacity and retry these exact task identities after verifying their stored states and receipts.
