# DG07 current-HEAD regression reconciliation — 2026-11-27

- Canonical OCP: `DIALECTIC-GRID-DG07-REGRESSION-INTEGRATE-20261127`
- Checkout HEAD: `e1f78fe90b3ca4ab397b7bda1879c2f1f770ac5c` (main, 6 ahead of origin/main).
- Isolated checkout: `/home/user/.ws-bridge/worktrees/dialectic-grid-eebeec22`, same HEAD; tracked tests run there. The 34 untracked `docs/release-review/*.test.mjs` probes exist only in the original checkout and were **not** copied into the isolated worktree. Their separate executions below are explicitly **not** isolated.
- Existing user untracked files preserved. No pinned 25b4265 branch rerun.

## Finite behavior matrix

| Public behavior | Executable assertions already present | Current execution | Coverage / owner decision |
|---|---|---|---|
| Network: endpoint allowlist, malformed response, privacy and local fallback | `tests/web_analysis_release.mjs` (5 tests), `tests/web_core.mjs` provider case | Isolated tracked web suite: **29/29 PASS** | API-owner: keep these in release gate; no fix indicated |
| Abort, timeout, listener lifetime and HTTP 400/503 precedence | `07-fu-cancel-errors-B-integration.test.mjs` (10), `07-fu-concurrent-abort-race-F.test.mjs` (4), `dg07-http-abort-listener-cancel-fu-b.test.mjs` (9) | Original checkout: **23/23 PASS** | DG07 network-owner: these include reference/candidate and deliberately documented pinned-production failures; do not equate all passing probes with production acceptance |
| UTF-8 raw bytes / stream-only / byte caps | `dg07-utf8-fu-integration-oracle.test.mjs` (5), other DG07 untracked native-byte probes | Original checkout historical oracle: **0/5 PASS** | DG07 test-owner: oracle asserts old deficiencies (e.g. stream-only must fail, missing byte cap, absence of local fallback). Rebase expectations against HEAD before gating; do not revert production to satisfy it |
| Export/import, immutable audit and history | `tests/web_core.mjs` round-trip, provenance, tamper, timestamps, resizing, Markdown; `07-fu-history-export-interleave-evidence.mjs` is an additional host-only script | Included in isolated **29/29**; host-only interleave not rerun | History/UI-owner: browser click interleavings, disabled-pending controls and Unicode export byte oracle remain separate unintegrated seams |
| Rendering/consent | `tests/web_core.mjs` analysis Markdown output; `tests/web_analysis_release.mjs` advisory semantics/privacy | Included in isolated **29/29** | UI-owner: rendered DOM injection/escaping, opt-in confirmation, consent and actual browser click path are not proven by these Node unit tests; see `07-followup-ui-consent.md` |

## Reproduction commands and scopes

Isolated worktree:
```sh
node --test tests/web_core.mjs tests/web_analysis_release.mjs
# tests 29, pass 29, fail 0, exit 0
```

Original checkout only (untracked probe files not copied or staged):
```sh
node --test docs/release-review/dg07-http-abort-listener-cancel-fu-b.test.mjs docs/release-review/07-fu-cancel-errors-B-integration.test.mjs docs/release-review/07-fu-concurrent-abort-race-F.test.mjs
# tests 23, pass 23, fail 0, exit 0
node --test docs/release-review/dg07-utf8-fu-integration-oracle.test.mjs
# tests 5, pass 0, fail 5, exit 1: historical negative assertions no longer match HEAD
```

## Release decision

**Targeted tracked tests green; DG07 release integration not fully qualified.** The stale oracle is a test-ownership issue (five obsolete negative expectations) rather than confirmed production regression. Browser consent/rendering, real HTTP transport parity and history export-interleave acceptance require independent current-HEAD tests before a release claim. No independently owned reproducible implementation defect requiring a safe minimal patch emerged from this targeted run. The repository's broader Cargo release matrix was not run in this slice.
