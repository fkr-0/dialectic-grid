# DG07 dual-accessor precedence — host-only verification

- Durable OCP: `DIALECTIC-GRID-07-FU-TRANSPORT-DUAL-CAPABILITY-PROMPT-20261120-0694C5`
- Child identity: `DG07-ENV-DUAL-ACCESSOR-PRECEDENCE-20261120-D`
- Pinned baseline: `25b4265`; implementation: `7f07e44`
- Isolated worktree: `/home/user/.ws-bridge/worktrees/dg07-dual-accessor-0694c5`
- No endpoints, devices, implementation changes or production actions.

## Source-line contrast

| Path / revision | Lines | Behavior |
| --- | --- | --- |
| `25b4265:web/analysis.mjs` | 618–628 | Non-OK calls `text()`, catches its failure, embeds a 240-character excerpt in thrown internal error; successful response calls `json()` unconditionally. |
| `7f07e44:web/analysis.mjs` | 629–642 | Non-OK calls `text()` once; success prefers `text()` if callable, otherwise `json()` once, stringifies result and parses resulting text; no fallback following text parse/transport error. |
| `7f07e44:web/analysis.mjs` | 643–649 | Catches AbortError, timer cleanup. |

## Reproduction

```sh
git worktree add --detach /home/user/.ws-bridge/worktrees/dg07-dual-accessor-0694c5 7f07e44
node --test docs/release-review/evidence/dual-accessor.test.mjs
```

First invocation failed with `ERR_MODULE_NOT_FOUND` from an incorrect relative import; fixed `../../web` to `../../../web` and reran. Final: **10 tests, 10 pass, 0 fail** (Node v26.13.1). Counter assertions run inside every case. Test uses a synthetic `fetchImpl` only.

| Fake response | Status | text() | json() | Result | Accessor counts |
| --- | ---: | --- | --- | --- | --- |
| Both valid conflicting | 200 | advisory “text wins” | “json loses” | hybrid, text wins | 1 / 0 |
| Valid text, invalid JSON accessor | 200 | valid advisory | invalid object | hybrid, text wins | 1 / 0 |
| Invalid text, valid JSON accessor | 200 | broken syntax | valid advisory | local fallback | 1 / 0 |
| Empty text, valid JSON accessor | 200 | empty | valid advisory | local fallback | 1 / 0 |
| Wrong text shape, valid JSON accessor | 200 | empty choices | valid advisory | local fallback | 1 / 0 |
| Text throws, valid JSON accessor | 200 | throws | valid advisory | local fallback | 1 / 0 |
| Valid text, JSON throws | 200 | valid advisory | throws | hybrid, text wins | 1 / 0 |
| Error with conflicting bodies | 503 | secret text | secret JSON advisory | local, redacted | 1 / 0 |
| Error text throws | 503 | secret exception | secret JSON | local, redacted | 1 / 0 |
| Error JSON-looking text | 429 | secret advisory envelope | conflicting secret JSON | local, redacted | 1 / 0 |

The error-redaction assertion checks that secret fixture strings do not appear anywhere in the serialized report. Tests deliberately do not cover timeout, byte budget, Unicode, multipart, or error-status normalization (separately assigned).

## Conclusion / strict contract proposal

**Observed:** With both accessors callable, implementation always selects `text()` exactly once and does not invoke `json()`, even when `text()` returns invalid data or throws. Successful but conflicting bodies select the text advisory, while failed text parsing preserves local analysis. No second body-consumption attempt occurs. This is a deterministic precedence, but its dual-capability contract is only implicit.

**Proposed:** Select one accessor *before* consuming the body, with order: callable `text` > callable `json` > explicit missing-body error. Call the selected accessor **at most once**. Never call the alternate accessor after fulfillment, rejection, malformed content, failed schema validation, or HTTP error. Non-OK status must not consult `json` and surfaced reports must redact internal body text and accessor errors. Add dual-accessor regression cases to the canonical test suite and document that test doubles with divergent accessors are not treated as independent fallback channels.

**Residual uncertainty:** This fixture establishes provider/report behavior for plain-object fake responses. It does not prove behavior for getter side effects, bound methods/proxies, or actual Fetch Body streams; these are independent follow-up seams.
