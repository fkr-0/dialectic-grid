# DG07 — Fake-transport shape contract (2026-11-20)

- OCP: `DIALECTIC-GRID-DG07-FU-TRANSPORT-SHAPE-CONTRACT-20261120-20261120-E2B2BB`
- Parent: `DIALECTIC-GRID-07-FU-ENVELOPE-SHAPE-20261120-C-20261120-624BD7`
- Boundary: HOST ONLY; isolated managed worktree `/home/user/.ws-bridge/worktrees/dialectic-grid-5440a0dc`; pinned baseline `25b4265de3afcd0847f22a4fe389b73e6662857a`, compared with `7f07e44`. No source changes, real endpoints or hardware operations.
- Evidence: `docs/release-review/07-fu-transport-shape-cases.mjs` (13 Node subtests, compares baseline and candidate by importing `git show` source in memory).

## Finding and decision

**The candidate is safe to fall back locally but does not define a transport-capability precedence contract.** Its successful HTTP path prefers `text()` whenever it exists, even when `json()` is also available and valid. A fake `text()` returning a nonstring object or throwing thus defeats the usable `json()` capability. Conversely, a `text()`-only fake transport succeeds in candidate whereas the baseline requires `json()`.

The stable strict envelope for the current Chat Completions adapter is an outer JSON object with `choices` as a nonempty array, `choices[0].message` an object, and `content` either a JSON-object string or an explicitly accepted array of textual content parts. Valid provider advisory JSON has exactly `summary` as a string and the five expected array fields, with no extra keys. Empty/missing/malformed shapes fail locally; never synthesize provider facts. For an injected fake transport, document a single body-decoding priority (prefer `text()` for an actual Fetch `Response`, or use `json()` only when `text()` is absent) and validate the return type before parsing. In particular, **do not call both methods as if they were independent network bodies**, since native Response bodies are one-shot. This is a narrow contract clarification, not an endorsement of retrying after consumed-body errors.

## Capability decision matrix

| Fake response | Baseline `25b4265` | Candidate `7f07e44` | Contract decision |
|---|---|---|---|
| both text/json valid | hybrid | hybrid | Accept one selected representation |
| only json | hybrid | hybrid | Explicit injected-transport compatibility |
| only text | throws | hybrid | Accept valid string transport |
| neither | throws | local fallback | Reject; preserve local |
| text returns object, json valid | hybrid via json | local fallback | Reject invalid selected `text()`; specify priority |
| json throws, no text | throws | local fallback | Reject; preserve local |
| null response | throws | local fallback | Reject; preserve local |
| empty choices array | throws | local fallback | Reject |
| choices object, not array | throws | local fallback | Reject |
| missing message | throws | local fallback | Reject |
| mixed text + image part with valid JSON text | hybrid | hybrid | Accept text only; explicitly constrain part shapes |
| content parts all nontext | throws | local fallback | Reject empty reconstructed content |
| text throws, json valid | hybrid via json | local fallback | Reject after chosen body read fails (no double consumption) |

"Throws" means `analyzeGrid` propagates the provider rejection on baseline; "local fallback" means candidate returns `engine.mode=local`, `semanticProvider=null`, intact local cells and a fixed sanitized `providerError`. All 13 tests assert these outcomes. The baseline's provider adapter reads `json()` at `web/analysis.mjs:627-628`, without a safe error fallback in `analyzeGrid` at `web/analysis.mjs:520-523`. The candidate catches provider failure at `web/analysis.mjs:525-535` (revision 7f07e44), selects text vs json at `web/analysis.mjs:638-642`, and extracts content at `web/analysis.mjs:574-580`. The baseline extractor and parser are `web/analysis.mjs:559-578`.

### Minimal corrective proposal — no implementation changes here

1. Define and test the one-shot response-body accessor rule: for native Fetch Response consume `text()` once, require `typeof raw === "string"`; for injected `json()`-only transports accept a parsed payload. Fail closed for an invalid/throwing chosen accessor. Do not silently attempt `json()` after a failed `text()` read.
2. Validate `Array.isArray(payload.choices)`, `choices.length > 0`, and plain object-like `message` and content part discriminators before extraction. A strict content-part grammar should not concatenate arbitrary `.text` properties from unrelated part types; coordinate with already queued multipart-discriminator review to avoid overlapping source fixes.
3. Keep all parse/validation failure diagnostics fixed and sanitized in `analyzeGrid`; ensure `report.cells` remains identical to local-only analysis.

Existing overlap explicitly excluded: `DG07-FU-MULTIPART-DISCRIMINATORS`, `DG07-FU-ERROR-STATUS-DISCLOSURE`, envelope-shape parent, byte-budget, streaming, Unicode and timeout children already queued. This report does not claim those investigations.

## Commands and verification

Run from isolated worktree:

```sh
git status --short
git show --stat --oneline 7f07e44
nl -ba web/analysis.mjs | sed -n '475,590p'
git show 7f07e44:web/analysis.mjs | nl -ba | sed -n '510,650p'
node --test tests/web_core.mjs
node --test tests/web_core.mjs tests/web_analysis_release.mjs
node --test docs/release-review/07-fu-transport-shape-cases.mjs
chatgpt-ops status
chatgpt-ops ps --project dialectic-grid --json
```

- Baseline core: **24/24 pass**. The `tests/web_analysis_release.mjs` file exists only in candidate 7f07e44, so the combined baseline command runs the existing core suite only: **24/24 pass**.
- Isolated 13-case fake transport suite: initial run **12/13** due to erroneous expected baseline result for "text nonstring"; expectation fixed after source confirmation and rerun **13/13 pass**. No production source altered.
- The candidate test file from 7f07e44 contains five additional tests; not separately executed here because its source was not copied into the isolated worktree.
- Fleet capacity inspection initially returned `ABC RPC remote error: no free live slot in fleet chatgpt`; capacity and dispatch are not to be inferred from tab totals or candidate readiness. Three complete follow-up OCP prompt files are preserved adjacent to this report. Treat any pending `chatgpt-ops run` as unconfirmed until a concrete dispatch receipt and OCP row are observed.

## Narrow follow-up briefs

1. `DG07-ENV-DUAL-ACCESSOR-PRECEDENCE-20261120-D`: contradictory dual capabilities and one-shot invocation counters — `07-fu-transport-dual-capability-prompt.md`.
2. `DG07-ENV-ACCESSOR-FAILURE-FALLBACK-20261120-E`: accessor failures and sanitized fallback — `07-fu-transport-accessor-failure-prompt.md`.
3. `DG07-ENV-ENVELOPE-PROPERTY-20261120-F`: fake-object accessor and envelope-property traps, distinct from JSON multipart testing — `07-fu-transport-envelope-property-prompt.md`.
