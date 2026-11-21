# DG07 equal-timestamp timeout arbitration

Identity: `DIALECTIC-GRID-07-TIMEOUT-EQUAL-ORDER-20261120-C0B555`  
Parent: `DIALECTIC-GRID-07-ABORT-FU-TIMEOUT-PRECEDENCE-20261120-BF7440`  
Baseline `25b4265`; candidate `7f07e44` (`7f07e440acdb1cd5dc9b975ec1f69b23424e27e5`).

## Evidence

`node --test docs/release-review/07-timeout-equal-order.test.mjs` exits 0: 4/4 assertions.

| Stage | Equal 10ms order | Observed | Timer state |
| --- | --- | --- | --- |
| `fetch` | timer callback before transport resolution | `AI endpoint timed out` | aborted |
| `fetch` | transport resolution and microtasks before timer | success | cleared, not aborted |
| `response.text` | timer callback before body resolution | `AI endpoint timed out` | aborted |
| `response.text` | body resolution and microtasks before timer | success | cleared, not aborted |

The test replaces only the host clock scheduler for its duration and explicitly delivers callbacks at a shared virtual 10ms instant. The transport observes `AbortSignal`, rejects with `AbortError`, and the provider maps that to the timeout message. Transport-first processing awaits the provider's microtask completion, verifies `clearTimeout`, and never invokes a cancelled timer. This models the event-loop ordering rather than relying on flaky real clock races.

## Bounds and caveats

- The requested `07-abort-fu-timeout-precedence.test.mjs` and `.md` were **not present** at candidate checkout or the observed original `docs/release-review` listing. Thus this is independent coverage of the candidate implementation, not a review of the missing follow-up artifact.
- The provider currently identifies timeout **by error name**, not by a monotonic deadline or explicit timer-fired flag. A transport-origin `AbortError` could therefore be classified as timeout even without deadline expiry. This is a separate classification seam.
- `response.text()` implementations that disregard `AbortSignal` may remain pending after abort; the timer callback alone does not guarantee prompt settlement. A pending-body adversarial test is warranted.
- The mocked scheduler validates deterministic ordering only. It does not prove wall-clock deadline precedence or native fetch behavior. No production source was changed.

## Follow-ups

1. Native fetch/body stream cancellation parity: real local HTTP fixture, bounded watchdog, compare timer-first and transport-first behavior.
2. AbortError provenance: inject transport-generated AbortError before deadline; determine whether the timeout label is misleading and specify a regression contract.
3. Already-settled and same-turn microtask stress: test nested thenables, `queueMicrotask`, and unhandled rejection/listener cleanup under equal timestamp scheduling.

## OCP checkpoint

Worktree: `/home/user/.ws-bridge/worktrees/dialectic-grid-1317d928` (isolated, detached candidate). No changes to the original checkout; no commit, push, tag, CI, browser, device or deployment.
