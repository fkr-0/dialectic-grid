# DG07 dual-capability Fetch Body one-shot consumption

- OCP identity: `DIALECTIC-GRID-DG07-DUAL-FU-BODY-ONE-SHOT-20261120-B-20261120-FDF1CB`
- Baseline `25b4265de3afcd0847f22a4fe389b73e6662857a`; candidate `7f07e44`, clean isolated managed worktree switched from baseline to candidate.
- Node `v26.13.1`; no network calls or production implementation edits.
- Fixture: `docs/release-review/07-fu-dual-body-consumption.test.mjs`.
- Command: `node --test docs/release-review/07-fu-dual-body-consumption.test.mjs` — **11 passed, 0 failed**.
- Note: initial test harness failures were from incorrect relative import and incomplete `localReport`; the test harness was corrected. A second failure batch was caused by Proxy receiver incompatibility with native Response accessors; fixed by wrapping native methods directly.

## Code-line evidence

- `web/analysis.mjs:629-637`: non-OK response attempts `response.text()` once; its read error is suppressed, and an HTTP status exception is thrown. The resulting body diagnostic is normalized/excerpted to 240 characters.
- `web/analysis.mjs:638-642`: successful response chooses `text()` when callable, otherwise `json()` exactly once, then validates/parses. No retry or fallback after a thrown `text()`.
- `web/analysis.mjs:643-648`: `AbortError` becomes timeout; finally clears the timer.
- `web/analysis.mjs:550-570`: local baseline fields required by provider prompt.

## Observed cases

| # | Injected transport | Accessor calls | Result |
|---|---|---|---|
| 1 | native Response with json masked | text ×1 | success |
| 2 | native Response with text/json | text ×1 | success |
| 3 | native Response consumed before fetch | text ×1 | Body is unusable error |
| 4 | native Response locked via getReader | text ×1 | Body is unusable error |
| 5 | fake json-only | json ×1 | success |
| 6 | fake both, json throws | text ×1 | success |
| 7 | fake text throws, json available | text ×1 | original text error, no fallback |
| 8 | fake text throws on second call | text ×1 | success |
| 9 | fake missing both | attempted json ×1 | TypeError |
| 10 | HTTP 503 with body | text ×1 | HTTP status exception includes synthetic body |
| 11 | HTTP 504 text throws | text ×1 | HTTP status only; transport read error suppressed |

**Observed:** one accessor attempt per case, without fallback. **Inferred, not yet proven:** a downstream UI may display provider error diagnostics; this test measures provider exception only. An HTTP error body is incorporated into error text, potentially disclosing sensitive diagnostic content to callers.

## Operator/follow-up evidence

Command `chatgpt-ops ps --project dialectic-grid --json`: existing parent `DIALECTIC-GRID-07-FU-TRANSPORT-DUAL-CAPABILITY-PROMPT-20261120-0694C5` is running, along with independently owned sibling transport tasks. No duplicate dispatched.

Command `chatgpt-ops status`: `operator.health.state=unhealthy`, `memory_pct=86.14764601376723`, `max_memory_pct=66`, `admission.allowed=false`, `worker_round_cap=0` and `concurrent_window_cap=0`. Five windows contained 79/80 occupied tabs. Consequently all three new prompts remain **prepared but not dispatched**; do not override the resource health gate.

Three independent executable prompt files:
1. `docs/release-review/evidence/dg07-dual-body-fu-a-clone-lock-20261120.md`
2. `docs/release-review/evidence/dg07-dual-body-fu-b-async-reject-20261120.md`
3. `docs/release-review/evidence/dg07-dual-body-fu-c-error-diagnostic-20261120.md`

When fleet policy permits, use canonical `chatgpt-ops run FILE --project dialectic-grid --priority 80` for each prompt, inspect receipts and artifacts, avoid duplicate submissions. No legacy next.md.
