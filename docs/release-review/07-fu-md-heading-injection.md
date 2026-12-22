# DG07 — Markdown advisory heading/list/fence injection falsification

- OCP: `DIALECTIC-GRID-HEADING-INJECTION-20261120-F244CC`
- Child identity: `DG07-REPORT-MD-HEADING-INJECTION-20261120-A`
- Parent: `DIALECTIC-GRID-DG07-REPORT-SINK-FU-JSON-MARKDOWN-PARITY-2026112-20261120-AE2EE8`
- Scope: HOST ONLY; original checkout/source read-only; no network, browser, GPU, npm, devices or deployment.
- Compared: pinned baseline `25b4265` and candidate `7f07e44` loaded by exact Git object. Isolated detached worktree at `.ws-bridge/worktrees/dg07-md-heading-20261120`.
- Fixture runner: `.ws-bridge/worktrees/dg07-md-heading-20261120/heading-fixtures.mjs`.
- Machine-readable evidence: `.ws-bridge/worktrees/dg07-md-heading-20261120/heading-results.json` (SHA-256 `e047801361700f9b45c2b1d0f553fd446b7df42b2e412f6b25fdaea222f362d6`).

## Verdict

**FALSIFIED: one concrete heading-spoofing path remains in both revisions.** A valid structured semantic-provider `summary` beginning with `### Forged title` becomes a literal Markdown level-three heading, not an advisory paragraph. Both versions emit identical Markdown and JSON hashes for every test. This is semantic presentation ambiguity / apparent heading injection, not evidence of JSON object mutation.

## Reproduction

`node .ws-bridge/worktrees/dg07-md-heading-20261120/heading-fixtures.mjs`

The runner builds one fixed, valid 1×1 snapshot, uses an injected in-process provider returning a structured advisory object, fixes `generatedAt`, serializes the result to Markdown and JSON, asserts JSON parse/stringify identity, and records per-case SHA-256, line count, heading line references, standalone injected list/fence counters.

| Fixture | Unexpected headings baseline/candidate | Forged standalone lists | Forged fences | MD/JSON SHA parity |
|---|---:|---:|---:|---|
| summary_h2 | 0/0 | 0 | 0 | yes/yes |
| summary_h1 | 0/0 | 0 | 0 | yes/yes |
| summary_list | 0/0 | 0 | 0 | yes/yes |
| summary_fence | 0/0 | 0 | 0 | yes/yes |
| summary_crlf | 0/0 | 0 | 0 | yes/yes |
| array_h2 | 0/0 | 0 | 0 | yes/yes |
| array_list | 0/0 | 0 | 0 | yes/yes |
| array_fence | 0/0 | 0 | 0 | yes/yes |
| structured_object | 0/0 | 0 | 0 | yes/yes |
| mixed_all | 0/0 | 0 | 0 | yes/yes |
| unicode_separator | 0/0 | 0 | 0 | yes/yes |
| heading_inline | **1/1** | 0 | 0 | yes/yes |

Total: **12 fixtures × 2 revisions = 24 deterministic report generations**, **2 unexpected headings** overall; **0** standalone injected list lines, **0** standalone fence lines; **12/12** Markdown hash pairs equal and **12/12** JSON hash pairs equal. JSON exactness was asserted for every generated report independently.

## Exact source locations

- `web/analysis.mjs:465-475`: `sanitizeProviderResult` accepts a string `summary`, passing it through `excerpt` and `normalizeSpace`.
- `web/analysis.mjs:648-650`: Markdown serializer assembles line-oriented output.
- `web/analysis.mjs:715-717`: optional-provider section writes the sanitized summary **as a standalone unescaped line**, preserving leading `### `.
- `web/analysis.mjs:718-724`: advisory arrays gain a `- ` prefix, so leading Markdown headings in array strings are not standalone headings. Structured object properties are JSON-stringified on one list item.
- `web/analysis.mjs:644-645`: JSON serialization remains the report object's exact pretty-printed representation with terminating LF.

The prefix `### Forged title` passes provider structural validation, then appears as an additional Markdown heading underneath `## Optional semantic provider`; it can masquerade as author-owned report hierarchy. Embedded LF/CRLF/U+2028 are collapsed by whitespace normalization, so attempts to inject a second *line* into summary or list items did not succeed in these cases.

## Limitations and disposition

No CommonMark parser was executed: heading classification uses the explicit beginning-of-line ATX-heading regex and exact generated lines. This is strong evidence for the identified ATX case and negative evidence only for the tested payloads; Setext headings, HTML blocks, links, emphasis, and downstream renderer behavior are separate review boundaries. No implementation changes, commits, pushes or cleanup were performed.

Suggested defense is context-specific Markdown escaping or treating external advisory as quoted/opaque text, with snapshot tests against rendered structure and JSON parity; this is **a recommendation, not an implemented fix**.
