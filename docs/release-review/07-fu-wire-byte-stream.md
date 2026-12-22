# DG07: Real streaming wire-byte ceiling falsification

- OCP task: `DIALECTIC-GRID-07-FU-WIRE-BYTE-STREAM-20261120-A-20261120-21EC22`
- Parent: `DIALECTIC-GRID-07-FOLLOWUP-STREAM-BUDGET-20261120-45981D`
- Baseline: `25b4265`; inspected worktree HEAD: `7f07e440acdb1cd5dc9b975ec1f69b23424e27e5` (`agent/dg-040-web-analysis`).
- Isolation: managed worktree `/home/user/.ws-bridge/worktrees/dialectic-grid-aec1caae`; implementation untouched; no live network fetch.
- Related existing follow-up: `docs/release-review/07-followup-stream-budget.md:8` already mentions streaming, Content-Length, timeout, and Unicode. This report adds exact wire-byte proof and three noncompeting narrower independent seam assignments.

## Verdict

**FALSIFIED**: the 256 KiB ceiling is a *post-read UTF-16 string-unit* check, not a streaming UTF-8 byte ceiling. At least 262145 actual response bytes can be accepted when astral Unicode reduces the decoded JavaScript length. Even an ASCII overrun is rejected only after the entire stream has been consumed.

Source anchors: `web/analysis.mjs:8` defines 256*1024; `:629-636` reads unbounded HTTP error responses before excerpting; `:638-642` calls `response.text()` (or `response.json()` fallback), tests `raw.length` and parses JSON; `:583-586` checks assistant JSON by decoded string units again. No Content-Length use, no `body.getReader()`, no per-chunk byte accumulator/cancellation.

## Reproduction

```sh
git rev-parse HEAD
node docs/release-review/07-fu-wire-byte-stream.test.mjs
node --test tests/web_analysis_release.mjs
```

The fixture uses `node:assert/strict`, `ReadableStream`, `Response`, `TextEncoder` and a fake `fetchImpl`. All tests use the reserved `https://example.invalid/v1` string only for endpoint parsing; the mock intercepts every request (one fake-fetch invocation per case, zero actual network calls). It instruments full `response.text()` invocation and actual bytes enqueued.

| Case | Wire UTF-8 bytes | JS units | Chunks | Content-Length | Actual behavior | Byte-ceiling expectation |
|---|---:|---:|---:|---|---|---|
| ASCII exact | 262144 | 262144 | 2 | absent | accepted | accepted |
| ASCII over by one | 262145 | 262145 | 2 | absent | rejected **after 262145 read** | reject by byte 262145, cancel |
| Astral over by one | 262145 | 131145 | 256 | absent | **accepted** | reject |
| Declared long / actual short | 60 | 60 | 8 | 262244 | accepted | short actual bytes permissible if headers only advisory; never allocate claimed size |
| Declared short / actual long | 262145 | 262145 | 192 | 5 | rejected **after 262145 read** | enforce actual bytes independent of header |

Five fixture cases pass their observation assertions; each observed `fetchCalls=1`, `textCalls=1`, and `readBytes=wireBytes`. No network instrumentation outside the fake fetch is needed: injected `fetchImpl` fully replaces the global fetch dependency.

## Smallest proposed correction (not implemented)

1. For every successful `Response.body`, acquire a reader; accumulate `Uint8Array.byteLength` before decoding and fail/cancel as soon as cumulative bytes exceed 262144. Read only up to the ceiling plus one, never concatenate an oversized body; decode with `TextDecoder` after enforcement. Preserve exact-size success.
2. Apply the same bounded path to HTTP error excerpts (even a 240-character excerpt must never require unlimited body buffering). Avoid trusting `Content-Length` as an acceptance criterion; optionally reject clearly oversized declared lengths early, but actual chunk counts govern.
3. Make `json()`-only injected transport an explicitly documented compatibility mode with a separately bounded serialization byte check, or require a byte-readable transport for hard wire-byte guarantees. Maintain timeout/AbortSignal cleanup and `reader.cancel()` for over-limit paths.
4. Add regression tests for adversarial astral UTF-8, split multibyte boundaries, lied Content-Length in both directions and stalled readers. No live provider.

## Operator follow-ups dispatched

Command (isolated worktree):

    chatgpt-ops run docs/release-review/07-fu-wire-http-error.prompt.md docs/release-review/07-fu-wire-json-fallback.prompt.md docs/release-review/07-fu-wire-abort.prompt.md --project dialectic-grid

Exit 0; receipts: `sent 7e7e4 @projmgrauth -> running`, `sent c163f @projmgrauth -> running`, `sent bc0e1 @projmgrauth -> running`. Follow-ups own respectively HTTP error response buffering, json-only fallback and stream abort/chunk boundaries. Files contain the complete recursive delegation contract and the campaign rule. Existing general follow-up scope was inspected before dispatch; no source ownership was assigned.

## Baseline regression

`node --test tests/web_analysis_release.mjs`: 5 passed, 0 failed (exit 0). The independent five-case fixture exited 0. `git status --short` shows only this report, fixture and three prompt files; implementation remains unchanged.

The fixture does **not** prove behavior of an actual network stack under malformed Content-Length; synthetic `Response` does not enforce wire framing. It proves the application checks neither supplied headers nor actual streamed byte counts. Timeout/abort edge cases remain independently delegated.
