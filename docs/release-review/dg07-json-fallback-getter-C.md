# DG07 JSON fallback getter — independent C verification

- OCP: `DIALECTIC-GRID-DG07-JSON-FALLBACK-MISSING-TEXT-20261120-C-PROMP-20261120-8ADE4D`
- Pinned source: `7f07e440acdb1cd5dc9b975ec1f69b23424e27e5`, isolated worktree `dg07-getter-C-8ade4d`.
- Scope: documentation and Node fixture only; no production edits, network, provider, CI, or deployment.
- Parent reference `docs/release-review/07-fu-json-wire-normalization.md`: **not present at pinned commit** (nor tracked in source checkout when checked). Conclusions below derive directly from pinned implementation and fixture; reconcile parent reference when available.

## Source-grounded contract

| Source | Observable behavior |
| --- | --- |
| `web/analysis.mjs:629-637` | Non-2xx response attempts `response.text()` for a diagnostic; errors reading it are swallowed and failure remains generic in report. |
| `web/analysis.mjs:638-642` | For 2xx, callable `text` takes precedence; otherwise `JSON.stringify(await response.json())`. No fallback after text getter access throws or a callable text rejects/throws. |
| `web/analysis.mjs:574-588` | Requires `choices[0].message.content` as string or array of text parts, then parses string into JSON. Arbitrary nested object content rejected. |
| `web/analysis.mjs:466-479` | Sanitizer requires object with exact six allowed keys, string summary and five arrays; nested invalid items are normalized in the arrays. |
| `web/analysis.mjs:525-535` | Any provider exception preserves local cells/summary/totals and downgrades engine mode to `local`. |
| `web/analysis.mjs:657-659` | JSON report serializes preserved baseline and advisory metadata. |

## Reproduction

`node --test docs/release-review/dg07-json-fallback-getter-C.test.mjs` → **8 tests, 8 pass, 0 fail** (Node host-only fake fetch, no external calls).

The fixture covers: absent text/json, null/undefined text with json(), valid json-only envelope, throwing/rejected callable text without retrying json(), throwing property accessor, malformed JSON and missing/invalid fields, nested content rejection, accepted array-of-text-parts, and text priority when both methods exist. Every accepted and rejected result asserts local cells, totals, summary and revision remain identical to the local-only baseline. Rejected cases require null semanticProvider, generic providerError and local mode.

## Interpretation and risk

1. **JSON-only test compatibility: verified.** A fake transport implementing `json()` but not `text()` can produce accepted advisory output, provided the envelope and content satisfy the same shape constraints.
2. **HTTP wire identity: unproven.** `JSON.stringify(await response.json())` reconstructs bytes from parsed data. It can erase duplicate keys and original escape/number representations. A passing json-only fixture cannot validate production raw-byte response limit or exact raw JSON handling.
3. **Fail-closed, no retry on text failure: verified.** A throwing/rejecting text method or getter downgrades to local analysis rather than attempting `json()`; this matters for injected adapter parity.
4. **Overlap boundary:** active JSON adapter contract task owns adapter/prod-vs-fake semantics. This C lane supplies a narrow independently executable getter matrix and does **not** propose a source edit or claim equivalence of wire bytes.

## Bounded follow-up candidates

- Independent getter access/Proxy trap permutations and timing/abort behavior, preserving baseline.
- Raw-wire-versus-reserialized duplicate key, overlong escape, and Unicode payload contrasts; no production source edits.
- JSON envelope validation including nested array text-part concatenation and invalid item handling; no duplicate adapter-contract ownership.

No claim of production provider test, end-to-end HTTP result, or byte identity is made.
