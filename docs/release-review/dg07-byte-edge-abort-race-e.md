# DG07 byte-edge abort/race E — host-only verification

- OCP task: `DIALECTIC-GRID-DG07-BYTE-EDGE-ABORT-RACE-20261121-410BA8`
- Unique follow-up: `DG07-BYTE-EDGE-ABORT-RACE-20261121-E`
- Parent: `DIALECTIC-GRID-20261121-DG07-HTTP-ABORT-BYTE-EDGE-FU-C-20261121-364C32`
- Pinned production HEAD: `25b4265de3afcd0847f22a4fe389b73e6662857a` (verified)
- Scope: only this report and `dg07-byte-edge-abort-race-e.test.mjs`; no source edits, live fetch, provider, merge, push or deploy.

## Evidence

```sh
node --test docs/release-review/dg07-byte-edge-abort-race-e.test.mjs
# 11 tests, 11 pass, 0 fail
node --test docs/release-review/dg07-http-abort-byte-edge-fu-c.test.mjs
# 13 tests, 13 pass, 0 fail
```

The new suite constructs a deterministic mocked `getReader/read/cancel/releaseLock` lifecycle and a **test-only proposed** byte-budget implementation. Its behavior is *not* claimed for production. It also observes production `createOpenAICompatibleProvider` with an injected host-only `fetchImpl`.

## Observed / proposed matrix

| Boundary | Production HEAD observed | Proposed oracle verified | Risk/interpretation |
|---|---|---|---|
| Abort before first read | No streaming reader used; production text path only | Detects pre-aborted signal; 0 reads, 0 cancel, 0 release | No reader acquired on pre-abort |
| Abort during first hung `read()` | No direct reader path to exercise | Settles; 1 read, 1 cancel, 1 release | Cancellation is requested after abort race |
| Abort during second hung `read()` | No direct reader path | Retains 7 bytes; 2 reads, 1 cancel, 1 release | Prior bytes preserved |
| Cancel rejects | Not applicable to production text path | Rejection tracked asynchronously; 1 cancel, 1 release | Must attach rejection handler |
| Cancel never settles | Not applicable | Diagnostic settles before cancel; 1 cancel, 1 release | Tradeoff: asynchronous cancel means completion not guaranteed |
| Exactly 4096 bytes | Production truncation occurs after entire `text()` | 4096 observed/retained; 1 read, 1 cancel, 1 release | Inclusive cap terminates early |
| 4095 bytes + EOF | Production reads full text | 2 reads, 0 cancel, 1 release | Below cap drains to EOF |
| `releaseLock()` throws | No production reader | Secondary exception suppressed; cancel not repeated | Avoid overriding HTTP status |
| Late read rejects after abort | No production reader | 0 unhandledRejection events; 1 cancel | Promise.race attaches rejection observer |
| HTTP 503 `text()` hung past abort timer | **Observed** signal aborted once, text called once, analysis still pending; resolves only when text resolves | Proposed streaming race should settle independently | **Confirmed deadline gap in current production** |
| HTTP 503 `text()` rejects AbortError after deadline | **Observed** final error is HTTP 503 (not timeout) | Preserve HTTP status precedence | Intentional status-priority behavior; distinguish genuine timeout policy |

The proposed oracle does not guarantee actual transport stop, because `reader.cancel()` can hang, reject, or have no effect on underlying I/O. Early `releaseLock()` while `read()` is pending is host mock behavior only; native WHATWG ReadableStream `releaseLock` has different semantics and needs a separate real-native test.

## Source references

- `web/analysis.mjs:596-598`: timer and AbortController.
- `web/analysis.mjs:601-611`: `fetchImpl` with AbortSignal.
- `web/analysis.mjs:618-625`: HTTP error diagnostic uses `await response.text()` followed by `excerpt(..., 240)`.
- `web/analysis.mjs:631-637`: AbortError conversion and timer cleanup.
- `docs/release-review/dg07-http-abort-byte-edge-fu-c.test.mjs`: independent 4095/4096/4097 byte tests, UTF-8 and cancel-reject oracle, existing source observation.
- `docs/release-review/dg07-byte-edge-abort-race-e.test.mjs`: current deterministic lifecycle/production probes.

## Narrow follow-up prompts (three distinct proposed ownership areas)

All are follow-ups, not permission to edit source under this worker's ownership.

1. **DG07-BYTE-EDGE-REAL-NATIVE-RELEASE-F** — Own only `docs/release-review/dg07-byte-edge-native-release-f.{test.mjs,md}`. Falsify early `releaseLock` with native `ReadableStream` pending `read`, cancel rejection/hang, stream state and late rejection, at least 8 host-only deterministic Node tests. Compare proposed fake-reader assumptions with native behavior; no source/network. Verify tests, SHA256, checkpoint.
2. **DG07-BYTE-EDGE-ABORT-BODY-TIMER-G** — Own only `docs/release-review/dg07-byte-edge-abort-body-timer-g.{test.mjs,md}`. Test native Response body first-read vs second-read timeout and `AbortSignal` delivery after response headers; distinguish provider timer cancellation from body consumption; at least 8 deterministic host-only tests with hard deadlines and explicit cleanup. No production/network; SHA256 and checkpoint.
3. **DG07-BYTE-EDGE-CANCEL-SETTLEMENT-H** — Own only `docs/release-review/dg07-byte-edge-cancel-settlement-h.{test.mjs,md}`. Independent adversarial cancel thenables, synchronous throw, rejecting Promise, never-settling cancel, microtask ordering, unhandledRejection tracking; at least 8 deterministic host-only tests, no production/network. Report exact guarantee boundaries, SHA256 and checkpoint.

No follow-up dispatch receipt is claimed by this report. The worker's strict two-file ownership forbids creating three new repository prompt files here; operator scheduling must preserve that separation.
