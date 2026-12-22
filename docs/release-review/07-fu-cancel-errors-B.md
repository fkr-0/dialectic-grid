# DG07 cancellation failure and unhandled-rejection oracle (B)

- OCP: DIALECTIC-GRID-DG07-CANCEL-LIFECYCLE-FU-B-CANCEL-ERRORS-20261121-A99F95
- Follow-up identity: DG07-CANCEL-LIFECYCLE-FU-CANCEL-ERRORS-20261121-B
- Parent: DIALECTIC-GRID-11-20261121-325465
- Pinned HEAD: 25b4265de3afcd0847f22a4fe389b73e6662857a
- Scope: only this document/test and three separately named operator prompt files; no shared source changes.

## Verified distinction

`web/analysis.mjs` has no reader.cancel seam: on non-OK HTTP it awaits `response.text()`, and its timeout aborts only the fetch signal. If the body ignores abort, the returned promise remains pending. This is a production-source regression oracle, **not** a claim that the current provider invokes `reader.cancel()`.

The isolated candidate model races a pending read against abort; best-effort cancel executes once, catches synchronous throw and asynchronously rejected cancellation, and never awaits a pending cancellation. The child process observes `unhandledRejection` directly with an independent 1.2-second watchdog. It verifies signal listener add/remove balance and captures a structured result per case. A pending `cancel()` could retain transport resources despite prompt application settlement; that property is **not** proven.

## Transcript

Command: `node --test docs/release-review/07-fu-cancel-errors-B.test.mjs`

Result: **6 tests / 6 pass / 0 fail**, 619 ms total. Candidate per-case settled time was 2, 2, 2, 2 and 0 ms, respectively, for synchronous throw, asynchronous rejection, forever-pending cancel, multiple aborts and pre-abort. The four live-abort cases each recorded cancelCalls=1, readCalls=1, adds=1, removes=1 and unhandled=[]. Pre-abort: 0 calls and 0 listeners. Production fake HTTP 503 with never-settling text remained pending after 40 ms despite a 5 ms timeout; AbortSignal was aborted.

All fixtures are fake and offline. `node --unhandled-rejections=warn` in children ensures event detection and stderr detection; no external network requests are performed.

## Candidate vs repair requirements

1. The candidate validates cancellation error containment but is **not installed**. Implement a production abort race around fetch and every pending body read; a timer alone does not settle abort-insensitive promises.
2. Keep cancellation idempotent and non-blocking, attach a rejection handler synchronously, and swallow secondary cancellation errors without replacing the original timeout/abort diagnostic.
3. Register abort handlers without a gap, immediately recheck aborted state, and remove the exact handler in `finally`; bound cleanup without promising physical stream teardown.
4. Preserve HTTP status and bounded error-body diagnostics; test native streams, JSON-only fake responses and malformed transport chunks separately.
5. Do not use this candidate to infer bytes read, network cleanup or reader lock release; these need additional independent oracles.

## Delegated verification targets

- Microtask interleavings / read getter and rejection.
- Fetch-hang and late rejection path.
- HTTP success/error integration compatibility.

The three canonical prompt files are under `docs/release-review/prompts/07-fu-cancel-errors-B-*.md`. Dispatch status is tracked separately from test success.

## Operator dispatch receipt (2026-11-21)

The canonical `chatgpt-ops run ... --project dialectic-grid` command exited 0 after reporting all three as sent and running:

| Prompt | OCP short reference | Operator result |
|---|---|---|
| `07-fu-cancel-errors-B-microtask.md` | `06c05` | `sent ... -> running` |
| `07-fu-cancel-errors-B-fetch.md` | `56bea` | `sent ... -> running` |
| `07-fu-cancel-errors-B-integration.md` | `af590` | `sent ... -> running` |

These are delivery/running receipts only, not evidence that the child tests or reviews have completed. Review their returned artifacts and independently verify before integration.
