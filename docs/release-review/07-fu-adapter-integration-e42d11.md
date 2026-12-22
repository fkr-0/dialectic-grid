# DG07 FU-C — Stream-only versus JSON-only adapter integration

- OCP: `DIALECTIC-GRID-DG07-STREAM-ADAPTER-INTEGRATION-ORACLE-E42D11-20261121-455BFE`
- Unique follow-up: `DIALECTIC-GRID-DG07-ADAPTER-INTEGRATION-FU-E42D11-C`
- Baseline: `7f07e440acdb1cd5dc9b975ec1f69b23424e27e5`, detached isolated worktree.
- Prior seam: `git show 01eca80:web/analysis.mjs` retains the same response selection at line 639.
- Parent HTTP parity report `docs/release-review/07-fu-stream-http-parity.md`: **absent** from the parent checkout at inspection. Its unverified assertions are not treated as evidence.
- Scope: offline fake `fetchImpl` invoking actual exported `createOpenAICompatibleProvider` via actual `analyzeGrid`. No live wire or browser coverage; no shared source edits.

## Results

`node --test docs/release-review/07-fu-adapter-integration-e42d11.test.mjs`: 11 tests passed; 0 failed.

| Scenario | Observed actual boundary |
| --- | --- |
| 200 valid stream-only | local fallback; 0 `getReader` calls, 0 cancel calls |
| 200 malformed stream-only | local fallback; 0 reader calls |
| 200 invalid UTF-8 stream-only | local fallback; byte decoder and reader never invoked |
| 200 `json()`-only envelope | hybrid success; exactly one JSON call |
| 200 malformed `json()`-only | sanitized local fallback |
| 200 `text()` valid envelope | hybrid success; no stream reader |
| 200 hostile `Content-Length` getter | not consulted; hybrid success |
| 200 oversized text with `Content-Length: 1` | local fallback via JS string limit, not byte-meter or header |
| 503 stream-only error | local fallback; reader untouched; status/detail hidden in report |
| 400 text error with private detail | local fallback; status/detail hidden in report |
| no provider | local baseline, no providerError |

## Source evidence and classification

- `web/analysis.mjs:482–536`: validates snapshot and computes local report first; provider exceptions set `semanticProvider: null`, `engine.mode: local`, and fixed public `providerError`.
- `web/analysis.mjs:594–610`: provider factory validates config, creates AbortController and timeout.
- `web/analysis.mjs:629–640`: non-OK responses attempt `response.text()` for diagnostics; successful response selects `text()` when callable, otherwise `json()`; no `body.getReader()`.
- `web/analysis.mjs:640–642`: `raw.length` limits UTF-16 code units, not transport bytes; `JSON.parse` and assistant-content extraction follow.
- `web/analysis.mjs:451–479`: provider shape sanitization and limited output fields.
- Source at `01eca80` line 639 has the same selection; this is a verified adapter seam, not proof of full historical parity.

**Narrow implementation seam:** within `createOpenAICompatibleProvider.analyze()` after response status validation, introduce one bounded raw-byte reader for genuine Response bodies, with UTF-8 fatal decoding, bounded cancellation and abort accounting, and explicit separate support for injected `json()`-only fixtures. Preserve current `analyzeGrid` fallback and sanitization. Define policy for Content-Length mismatch and non-OK diagnostics before implementation. No implementation changes made here.

**Important distinction:** A real Fetch `Response` normally supplies `text()` along with `body`; synthetic stream-only objects test adapter capability, not a promise that real browser Response lacks `text()`. Existing text path may read the entire response before checking `raw.length`, so this oracle does **not** establish resource bounds. Invalid UTF-8 is not decoded in stream-only fixtures; behavior for malformed UTF-8 inside actual `text()` remains unproven. The test verifies public report sanitization, not whether internal thrown errors contain provider details.

## Residual unknowns and bounded follow-ups

1. Real Fetch-compatible `Response` byte-stream parity: compare `text()` and `body` on offline constructed Response objects, astral Unicode and invalid sequences, and verify byte limits independent of UTF-16 length.
2. Concurrent cancellation and diagnostics: establish reader/cancel counts and abort settlement under delayed reads and non-OK bodies, without live providers.
3. Fixture compatibility and Content-Length policy: detect conflicting `text()`/`json()` accessors, status metadata getters, header mismatch behavior and downstream UI report redaction.

## Safety

Host-only. No external fetch, no CI, no deployment, no push/tag, no hardware, no merges, no original checkout edits. New report and test remain uncommitted in the isolated worktree.
