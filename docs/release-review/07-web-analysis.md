# Lane 07 — Argument analysis release review

- OCP: DIALECTIC-GRID-07-WEB-ANALYSIS-20261120-93D39A
- Baseline: 25b4265de3afcd0847f22a4fe389b73e6662857a, clean isolated worktree on agent/dg-040-web-analysis. Original main was ahead of origin/main by four commits and had unrelated untracked agent-prompts/, prompts/, docs/reviews/, bridge.yml; untouched.
- Scope: web/analysis.mjs, tests/web_analysis_release.mjs, this review.
- Decision: local lexical analysis is advisory; the presence of a URL, DOI, citation marker, or numeric value is a *cue*, not verification. Provider output is an optional supplement, never authoritative grid/provenance state.

## Changes and falsification

- A remote provider rejection, timeout, malformed JSON, forged surplus key, non-array section, missing section, or oversized response now produces a bounded generic providerError while preserving the full deterministic local report. No HTTP response body or credential gets surfaced in the error. Local cells and revision remain unchanged.
- Strict JSON parsing rejects prose-wrapped objects. Six required sections plus summary are validated and unexpected top-level keys rejected. Arrays are capped at 80 entries; text excerpts at 4000 chars; response at 256 KiB. Some nested object fields are still permissive; follow-up should harden their semantic schema.
- Endpoint must use HTTPS, except explicitly selected loopback HTTP. URLs containing userinfo, query or fragment are rejected. API key stays in fetch Authorization header, never in report; calling code remains responsible for explicit consent.
- Corpus of 5 lexical examples: 2 intentional false positives (a real binary switch alternative; universal safety rule), 1 expected ad hominem and 2 negatives. This is *not* a representative false-positive rate: 2/5 of a deliberately adversarial sample; no ground-truth classification or cross-language guarantee.
- Unicode content is accepted as untrusted advisory text, without granting authority. Semantic suggestions are possible counterquestions, not determinations.

## Privacy and integration seams

web/app.mjs:328-337 selects provider only when the user selects api; web/index.html has endpoint/key fields. Lane 08 should display explicit before-send language: the complete grid snapshot and derived local analysis are transmitted to the user-chosen endpoint; a browser-held key is sent to that endpoint. No remote request occurs with local mode. Do not claim on-device AI or provider verification. Provide a positive confirmation when switching to remote, clear key on switching back, and avoid persistence/telemetry of key, endpoint, payload and failure body. This lane did not edit app/index owned by others.

Remote content is displayed as untrusted suggestions, not provenance. Provider responses must never mutate GridWorkspace and should be rendered with textContent only. Verify this consumer seam independently.

## Gates

- node --test tests/web_*.mjs: 29/29 passed, exit 0.
- cargo fmt --all -- --check: exit 0.
- cargo check --all-targets: exit 0.
- cargo clippy --all-targets --all-features -- -D warnings: exit 0.
- cargo test --all-targets -- --test-threads=1: exit 0 (complete Rust suite).
- Earlier regression after first edit: node --test tests/web_core.mjs exit 1 because injected test double exposed json() only and expected hybrid-api. Compatibility restored; subsequent full web suite passed.

## Residual risks / merge

- Provider response body is read as text before size check (no streaming enforcement): memory use can exceed cap transiently. Streaming reader and byte budget are a follow-up.
- Caller opt-in messaging/confirmation and HTML sanitization are outside ownership.
- Errors are intentionally generic; distinguish timeout category in a later improvement without exposing raw exception text.
- Merge after lane 08 UI consent work is reviewed or land this independently then reconcile messaging; avoid shared-file cherry-picks from other lanes. No push/tag/deploy.
- Follow-up prompt artifacts: 07-followup-ui-consent.md, 07-followup-stream-budget.md, 07-followup-semantic-corpus.md. Their dispatch receipts are tracked separately; prompt artifact existence is not delivery evidence.
