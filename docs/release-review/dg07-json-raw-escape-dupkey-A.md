# DG07 raw escape and duplicate-key fixture — lane A

- Identity: `DIALECTIC-GRID-DG07-JSON-RAW-ESCAPE-DUPKEY-20261120-A-PROMPT-20261120-06B8EF`
- Parent: `DIALECTIC-GRID-20261120-DG07-JSON-WIRE-NORMALIZATION-20261120-009CA3`
- Pinned commit: `7f07e440acdb1cd5dc9b975ec1f69b23424e27e5`, detached isolated worktree.
- Scope: documentation and `dg07-json-raw-escape-dupkey-A.test.mjs` only; no source edits, providers, network, CI or stream-budget claims.
- Reference gap: requested `docs/release-review/07-fu-json-wire-normalization.md` was absent from the pinned worktree and the original checkout at inspection time; this lane therefore relies on actual pinned source and executable fixture rather than attributing claims to that missing document.

## Source contract, verified lines

`web/analysis.mjs:574-581` extracts `choices[0].message.content` as a string (or joins text parts). `583-588` trims assistant content, checks **UTF-16 code-unit length**, then calls `JSON.parse`. `638-642` prefers transport `text()` over json-only fallback, checks **raw envelope UTF-16 code-unit length**, then calls `JSON.parse(raw)` and parses extracted assistant JSON. The fake transport exercises this same exported `createOpenAICompatibleProvider` interface (lines 590-651). `616-628` constructs the outbound request; no network is used by this fixture.

## Reproducible results

Run `node docs/release-review/dg07-json-raw-escape-dupkey-A.test.mjs`. Node fixture succeeded **4/4**, recording counts independently with `Buffer.byteLength(str, "utf8")` and `TextEncoder`, and confirming that `response.text()` was selected:

| Case | Envelope UTF-8 bytes | Envelope UTF-16 units | Nested content UTF-8 bytes | Observed |
|---|---:|---:|---:|---|
| duplicate `choices` / escaped `\\u0063hoices` | 129 | 129 | 18 | latter choices wins |
| nested `summary` / `\\u0073ummary` | 90 | 90 | 41 | latter summary wins |
| reversed nested lexical spellings | 90 | 90 | 41 | ordinary last spelling wins |
| nested escaped `é` and surrogate-pair emoji | 91 | 91 | 40 | decoded `é` and `😀` |

These counts describe the **specific ASCII wire fixtures**, not an implementation of a UTF-8 budget. Their escaped spelling is intentionally ASCII, which makes UTF-8 bytes equal UTF-16 code units; JSON string decoding yields non-ASCII values without changing the already measured wire. For example, `"\\u00e9"` occupies eight ASCII bytes including quotes, while `"é"` occupies four UTF-8 bytes including quotes, but they parse to the same JavaScript string.

## Lexer policy / threat classification

1. `JSON.parse` is **last-wins** for duplicate object properties, including Unicode-escaped key aliases that decode to the same name. The fixture verifies this both at envelope discriminator `choices` and nested assistant `summary`, with order reversed.
2. Post-parse `JSON.stringify` cannot reconstruct the preceding key spelling, duplicate history or original bytes. A canonicalized-object count is **not** a raw-wire count.
3. A purported duplicate-key rejection policy requires a lexical JSON scanner **before** `JSON.parse`, preserving raw string tokens and decoding escapes for equivalence; simply searching textual `"summary"` is insufficient. Such a scanner must implement JSON string grammar, UTF-16 surrogate validation policy, object scope and duplicate detection rather than regular expressions.
4. The pinned code does **not** claim duplicate-key rejection or raw UTF-8 byte-budget enforcement. The observed length checks operate on JavaScript string units. Preserve this distinction in release gates. No evidence here establishes whether rejecting duplicates is a product requirement; a permissive last-wins contract is deterministic, but must be explicit.
5. This lane does not touch streaming or budget implementation. Further independent probes should compare raw unescaped non-ASCII wire, lexical edge cases and consumer-level semantic acceptance.

## Bounded follow-ups

- **DG07-JSON-RAW-LEXER-ALIAS-B:** independent lexical duplicate-key policy fixture covering escaped slashes, BMP/non-BMP property names, malformed surrogates, and nested object scope; documentation and separate fixture only.
- **DG07-JSON-RAW-UTF8-DIFF-C:** independent raw UTF-8 versus code-unit / parsed-and-reserialized measurement on accented, emoji and combining-sequence envelopes; no stream-budget implementation.
- **DG07-JSON-RAW-CONSUMER-SEAM-D:** independent analysis consumer semantic acceptance probe for duplicate keys and array content, explicitly separating parser success from downstream sanitization; no production source edits.
