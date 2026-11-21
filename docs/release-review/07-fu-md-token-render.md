# DG07 Markdown token rendering oracle

**Task:** `DIALECTIC-GRID-DG07-MD-TOKEN-RENDER-20261121-8F8278-A`  
**Parent:** `DIALECTIC-GRID-SCALAR-FIDELITY-20261120-8F8278`  
**Scope:** Markdown grammar/rendering of the existing `semanticProvider` list-item sink only  
**Mode:** host-only; source read-only; no dependency installation

## Result

The `semanticProvider` Markdown sink does not escape Markdown syntax in returned strings or object values. It emits string items verbatim after a Markdown list marker; object items are first serialized with JavaScript `JSON.stringify` and then emitted as Markdown source. Consequently, Markdown token delimiters inside either kind of item are active Markdown syntax in the selected parser:

- An unescaped `**bold**` becomes `strong_open` / text / `strong_close` and renders as `<strong>`.
- An unescaped backtick-delimited span becomes a `code_inline` token and renders as `<code>`.
- Backslash-escaped Markdown punctuation delimiters are parsed as text rather than creating emphasis or code tokens.
- JSON punctuation (braces, commas, key/value quotes and colons) is ordinary text, not a Markdown structural token. But Markdown token markers embedded inside JSON string values are still parsed. Thus JSON punctuation does not make the whole object inert.
- A pipe inside one list item's paragraph is ordinary text under the tested CommonMark parser preset. It does not start a table or change the list/paragraph block structure.
- Quotes are not Markdown emphasis/link syntax. JSON's backslash-escaped quotes are consumed as Markdown punctuation escapes in the textual parse; braces and other JSON punctuation remain text.
- JSON's doubled backslash spelling for a path is parsed by Markdown backslash-escape rules into one visible backslash in the text token. A JSON-escaped C0 spelling such as the literal six-character sequence `\\u0001` is not a Markdown punctuation escape; it remains text. No raw C0 byte is sent to the parser.

The source-level conclusion is about the exported Markdown string and parsing it with the explicitly selected host parser. It does not assert which parser, extensions, sanitization, or DOM consumer is used by any UI.

## Source trace

The pinned source is `web/analysis.mjs`.

| Revision | Function | Semantic-provider sink | Source SHA-256 | Git blob |
|---|---:|---:|---|---|
| Baseline `25b4265de3afcd0847f22a4fe389b73e6662857a` | 648 | 715–726 | `9d6b96d5474416766125f3b5e5e25a5873a73a0c125e8086223b1c60afc5466c` | `3228405b25d9bbe0636f3b2f2f5efc4de7170527` |
| Candidate `7f07e440acdb1cd5dc9b975ec1f69b23424e27e5` | 662 | 729–740 | `3a2ac5de0c09c6eff436cbce2c9cb14a33b636e84c15d2dc3fa3517054ec57e9` | `2b30ee922a0a4b62cb875a451e81171bde2c0075` |

The relevant sink is the `if (report.semanticProvider)` block. For each nonempty array property (excluding `summary`), it emits a heading, then uses this item branch:

```js
lines.push("- " + (typeof item === "string" ? item : JSON.stringify(item)));
```

The candidate sink block starts at line 729 and closes at line 740; the corresponding baseline block starts at line 715 and closes at line 726. Its extracted 527-byte source range has the same SHA-256 in both revisions:

`33720194cb928157d390f19af1df2297e7589164414a787fbb3ae27032f419b9`

The nearby `markdownText` helper is not applied to semantic-provider content; it is used for the report title. This matters: the presence of pipe escaping in that helper is not evidence that provider items are escaped.

## Parser provenance and method

The deterministic host parser was already installed; no dependency was installed and no npm command was run.

- Package: `markdown-it-py`
- Version: `4.2.0`
- Python: `3.14.10`
- Import location: `/usr/lib/python3.14/site-packages/markdown_it/__init__.py`
- Parser: `MarkdownIt("commonmark")`
- CLI present: `/usr/bin/markdown-it`, reporting `markdown-it-py [version 4.2.0]`
- Preset uses CommonMark block/inline rules; no GFM table extension was enabled.

The evidence includes two complementary checks:

1. A parser fixture oracle builds one top-level Markdown list item for each of 16 paired string/object inputs and records block tokens, inline child tokens, and rendered HTML.
2. A Node-only source runner imports `analysisReportToMarkdown` directly from each pinned Git revision, feeds it the same semantic-provider payload, extracts the real generated report, and checks its emitted list lines. The resulting complete Markdown documents are then parsed with the same CommonMark preset for both revisions and compared with the fixture token expectations.

This is a parser-backed, deterministic CommonMark-preset oracle, not a claim that every Markdown dialect or an unidentified downstream application parser behaves identically.

## Fixtures and exact parser outcomes

All 16 cases passed. Every input produced the same outer block shape:

```text
bullet_list_open
  list_item_open
    paragraph_open
      inline
    paragraph_close
  list_item_close
bullet_list_close
```

| ID | Source kind | Input class | Inline outcome |
|---|---|---|---|
| S01 | string | safe plain text | one `text` token |
| S02 | string | active `**bold**` | `text, strong_open, text, strong_close, text` |
| S03 | string | escaped bold delimiters | text only; visible asterisks |
| S04 | string | safe command text | one `text` token |
| S05 | string | active backtick code span | one `code_inline` token |
| S06 | string | escaped backticks | text only; visible backticks |
| S07 | string | plain pipes | one `text` token; no table block |
| S08 | string | single/double quotes | text only |
| S09 | string | literal path backslashes before letters | one `text` token; backslashes before non-punctuation letters remain literal |
| J10 | object | JSON object with safe text | JSON punctuation and value are text |
| J11 | object | JSON object value contains `**bold**` | JSON prefix/suffix are text; embedded value becomes strong tokens |
| J12 | object | JSON object value contains backtick code | JSON prefix/suffix are text; embedded value becomes `code_inline` |
| J13 | object | JSON object value contains pipes | text only; no table block |
| J14 | object | JSON-escaped quotes | text only; quotes appear in token content, HTML escapes them |
| J15 | object | JSON-escaped path backslashes | text token after Markdown backslash processing |
| J16 | object | JSON-stringified U+0001 | literal backslash-u spelling remains text |

### Representative exact shapes

For string `**bold**`, the inline child token sequence is:

```text
text("")
strong_open(tag="strong", nesting=1, markup="**")
text("bold")
strong_close(tag="strong", nesting=-1, markup="**")
text("")
```

The generated HTML for this list item is:

```html
<ul>
<li><strong>bold</strong></li>
</ul>
```

For string ``const x = 1`` (backtick-delimited), the inline sequence is one token:

```text
code_inline(tag="code", nesting=0, markup="`", content="const x = 1")
```

It renders as `<li><code>const x = 1</code></li>`.

For object `{"note":"**bold**"}`, the inline children are a text token containing the JSON prefix `{"note":"`, then `strong_open`, text `bold`, `strong_close`, then a text token containing the trailing quote/brace. Its rendered list item is:

```html
<li>{&quot;note&quot;:&quot;<strong>bold</strong>&quot;}</li>
```

This demonstrates the critical separation: JSON braces and quotes are not Markdown structure, but the bold markers inside the serialized JSON string are still Markdown grammar tokens.

For a pipe-bearing list item, the parser emits a single text inline child containing `left | middle | right`. The outer block tokens remain the same seven list/paragraph tokens, and the rendered output is:

```html
<ul>
<li>left | middle | right</li>
</ul>
```

A pipe character is not sufficient to form a table in this list-item paragraph. This result is specifically for the selected CommonMark preset without a table extension; it is not a statement about actual GFM table blocks in dialects that support them.

## Baseline / candidate outcome

| Check | Baseline | Candidate | Result |
|---|---|---|---|
| Source sink | lines 715–726 | lines 729–740 | same 527-byte block |
| Sink block SHA-256 | `33720194cb928157d390f19af1df2297e7589164414a787fbb3ae27032f419b9` | same | identical |
| Generated Markdown bytes | 852 | 852 | identical |
| Generated Markdown SHA-256 | `32cb42073f2a3765c94b804792b4847ff34f5564a790e06dcf434b443895b3a2` | same | identical |
| Semantic-provider list items | 16 | 16 | identical |
| Parsed fixture token parity | pass | pass | identical |
| Actual complete-document parse | 16 items | 16 items | token parity |

The full source files differ because the candidate contains unrelated changes elsewhere in `web/analysis.mjs`; the sink's behavior and output are identical for this fixture set. This task therefore finds no candidate-vs-baseline change in Markdown token rendering at this sink.

## Deterministic assertions

The parser fixture run reports **16 cases, 82 assertions, 82 passing**. Assertions include the exact seven-token outer list/paragraph block structure, required/forbidden inline token classes, expected text presence, literal-pipe/no-table behavior, JSON punctuation remaining text, and escaped C0 spelling remaining visible text.

The source comparison separately calls the actual exported formatter in both pinned revisions and verifies:

- exact ordered list-line count and bytes for all 16 values;
- byte-identical semantic-provider sections;
- byte-identical complete Markdown output;
- actual output token parity across baseline and candidate;
- equality between parsed actual output and the fixture oracle's expected inline token classes.

## Evidence files

All supporting material is under:

`.ws-bridge/evidence/DIALECTIC-GRID-DG07-MD-TOKEN-RENDER-20261121-8F8278-A/`

- `fixtures/cases.json`: 16 deterministic inputs and token expectations.
- `oracle/markdown_oracle.py`: parser-backed fixture/token/render oracle.
- `oracle/render_sink.mjs`: imports and calls both pinned formatter implementations.
- `oracle/parse_actual_sink.py`: parses both actual generated Markdown documents and compares tokens.
- `results/parser-results.json`: per-case block/inline token objects and rendered HTML, plus the 82 assertion results.
- `results/source-comparison.json`: revision identity, rendered output hash, byte and item counts.
- `results/actual-sink-parsed.json`: actual full-document token evidence for both revisions.
- `results/sink-baseline.md`, `results/sink-candidate.md`: raw actual formatter output.
- `followups/`: three distinct, uniquely identified follow-up prompt files and dispatch status.
- `hashes/source-pins.json`: machine-readable baseline/candidate file and sink-range hashes.
- `hashes/SHA256SUMS`: SHA-256 manifest covering the report and every evidence artifact except the manifest itself.

## Scope limits

No provider sanitizer tests, scalar-normalization tests, DOM/UI consumer inspection, Unicode transport tests, browser, GPU, device, endpoint, npm, network, CI, release, deployment, source edit, or Git mutation was performed. The parser evidence proves grammar behavior for the specified parser and sink-generated Markdown; it does not identify the parser or rendering path of an external consumer.

## Follow-up dispatch status

Three independent, non-overlapping follow-up prompts were written and preserved with complete ownership, acceptance criteria, and the recursive delegation and campaign contract. They were not dispatched. The current authenticated Workspace Bridge tool surface exposes catalog read/search and task read/create/transition operations, but not a catalog-prompt publish/create action or `ocp_task_dispatch`. The canonical fleet playbook explicitly prohibits using `run_workspace_command` for dispatch/status/fleet commands. I therefore did not use a legacy queue, shell out to `chatgpt-ops`, create draft tasks without published prompt IDs, or bypass the operator. This is a tool-surface limitation; it is not evidence that fleet capacity was exhausted.

The parent was still running when inspected. The related C0 matrix sibling was terminal `blocked_retriable`; the UI sink consumer sibling remained queued after a recorded pre-delivery failure. These states were inspected before the three new prompt files were created; no duplicate task was admitted.

The exact OCP task for this worker had, however, already been auto-transitioned to terminal `blocked_retriable` at `2026-11-21T19:11:57.662Z` with reason `browser tab complete but no worker checkpoint found; verify the result before closing`. This happened before the first checkpoint written in this execution. Worker mode does not permit self-transition or self-retry, so this report does not attempt to rewrite that lifecycle history. A fresh final `agent_checkpoint` is being recorded for the exact task identity; operator reconciliation is needed to address the already-terminal status.
