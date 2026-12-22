# DG07: HTTP-error response body budget and stalled stream

- OCP: `DIALECTIC-GRID-07-FU-WIRE-HTTP-ERROR-PROMPT-20261120-CFFADA`
- Parent: `DIALECTIC-GRID-07-FU-WIRE-BYTE-STREAM-20261120-A-20261120-21EC22`
- Isolated worktree: `/home/user/.ws-bridge/worktrees/dialectic-grid-4439d1ce`
- Pinned web-analysis HEAD: `7f07e440acdb1cd5dc9b975ec1f69b23424e27e5`; original baseline: `25b4265`
- Scope: read-only source; only report/proof and follow-up prompt artifacts written.
- Related: `docs/release-review/07-followup-stream-budget.md` is a prior *task prompt*, not a result report; this report isolates the HTTP error branch.

## Command

```sh
node docs/release-review/07-fu-wire-http-error-proof.mjs
```

Node v26.13.1, exit 0. The proof imports the pinned `web/analysis.mjs`, injects a fake fetch returning real Node `Response` objects with `ReadableStream` bodies, and uses a loopback URL solely for endpoint validation; **no socket or external network call occurs**.

## Observations

| Case | Stream construction | Counts | Outcome |
| --- | --- | --- | --- |
| ASCII 503 | 3 × 102,400-byte chunks | 3 reads; 307,200 bytes; canceled=false | HTTP 503 error returns only a 240-unit excerpt, *after buffering all 307,200 bytes*. |
| Astral 503 | 80,000 rocket codepoints = 320,000 UTF-8 bytes, split at offsets 102,401 and 205,003 (mid-sequence) | 3 reads; 320,000 bytes; canceled=false | All bytes decoded; excerpt slices UTF-16 code units and ends with an unpaired high surrogate (JSON shows `\\ud83d`). |
| Stalled 502 | First chunk `HTTP ERROR 🚀`; subsequent pull returns never-settling promise | pulls=1; aborts=1; cancels=0 | `timeoutMs=30` triggers signal abort; race at 100 ms reports `still-pending-after-100ms`. |

Full output is deterministic in counts and result classification; duration measurements are machine-dependent. The ASCII result error string contains 274 UTF-16 code units including the HTTP prefix, while only 240 units belong to the excerpt. The endpoint uses a fake fetch and thus ignores actual network transport.

## Root cause

`web/analysis.mjs:629-636` does `excerpt(await response.text(), 240)` on `!response.ok`. It neither enforces the `MAX_PROVIDER_RESPONSE_BYTES = 256 * 1024` constant nor streams incrementally. `response.text()` buffers the entire response before truncation. The timeout aborts the fetch signal, but there is no explicit timeout race or reader cancellation around an abort-ignoring response body. `excerpt` uses `String.slice` on UTF-16 code units, potentially splitting a surrogate pair. The successful-response path similarly buffers `response.text()` before checking its string length; this report specifically falsifies the non-2xx path.

## Smallest corrective recommendation (not implemented)

Use one shared bounded response reader on success and HTTP errors, consuming `response.body.getReader()` incrementally with a **byte** budget (256 KiB at most, preferably lower for error details), and cancelling the reader when the cap is crossed or the timeout wins. Race each `read()` against the existing deadline/abort, so an abort-ignoring transport cannot hold the invocation indefinitely; avoid unhandled rejected reads after a race. Decode via streaming `TextDecoder`, preserving chunk-split UTF-8 sequences, and truncate the presentation excerpt by complete codepoints or graphemes, not UTF-16 code units. For transports exposing only `text()`/`json()`, document that byte boundedness cannot be guaranteed without a stream; either reject that fallback for untrusted responses or cap it only as a best-effort compatibility path.

## Acceptance tests for a later source patch

1. 503 with >256 KiB: reader stops/cancels at budget; no complete-body allocation and bounded response excerpt.
2. 503 with astral UTF-8 split inside a codepoint: no replacement symbols or unpaired surrogate.
3. Never-ending reader and abort-ignoring mock: analysis rejects after configured deadline; observe cancellation attempt and no orphan timer.
4. 2xx success and text-only mock compatibility: preserve existing contract; distinguish byte size from JS string length.

## Mandatory OCP follow-up dispatch attempt

Three distinct fully executable prompt files were written and submitted in one canonical `chatgpt-ops run ... --project dialectic-grid` call (exit 1):

- `07-fu-wire-http-error-prompt-byte-budget.md` → `DIALECTIC-GRID-07-FU-WIRE-HTTP-ERROR-PROMPT-BYTE-BUDGET-20261120-6229DC`
- `07-fu-wire-http-error-prompt-timeout-cancel.md` → `DIALECTIC-GRID-07-FU-WIRE-HTTP-ERROR-PROMPT-TIMEOUT-CANCEL-20261120-8C80EE`
- `07-fu-wire-http-error-prompt-unicode-parity.md` → `DIALECTIC-GRID-07-FU-WIRE-HTTP-ERROR-PROMPT-UNICODE-PARITY-20261120-80E66C`

Each returned the identical fail-closed ABC RPC message:

```text
fleet chatgpt/1 requires 1 safe target removals to heal window 774438108 but only 0 non-active targets are proven recyclable; refusing destructive mutation
```

**Dispatch not confirmed** for any child. No manual browser mutation, bypass or duplicate replay was attempted. Follow-up: operator should first reconcile verified fleet capacity and then inspect exact task IDs/receipts before any retry. All three prompt artifacts remain in this isolated worktree.

No source edit, provider call, Git push/tag, CI, or deploy performed.
