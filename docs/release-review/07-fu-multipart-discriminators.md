# DG07 multipart assistant-content discriminators

- OCP: `DIALECTIC-GRID-DG07-FU-MULTIPART-DISCRIMINATORS-20261120-20261120-396034`
- Parent: `DIALECTIC-GRID-07-FU-ENVELOPE-SHAPE-20261120-C-20261120-624BD7`
- HOST-only; baseline `25b4265`; implementation `7f07e44`; detached isolation `/tmp/dg07-multipart-396034`.
- No source changes, real endpoint calls, device actions, push, CI or deploy.

## Exact commands

```sh
git status --short
git rev-parse HEAD
git worktree add --detach /tmp/dg07-multipart-396034 7f07e44
git show 7f07e44:web/analysis.mjs | nl -ba | sed -n '550,635p'
node --test docs/release-review/07-fu-multipart-discriminators.test.mjs
chatgpt-ops status
chatgpt-ops ps --project dialectic-grid --json
```

The attempt `node --test web/*.test.mjs` exited 1 because zsh had no matching files. The dedicated test run exited 0: **11 tests passed, 0 failed**.

## Discriminator matrix

| Fake transport content | Observed | Safety consequence |
|---|---|---|
| Plain JSON string | accepted | control |
| Two adjacent text parts splitting a valid JSON object | accepted | intended but grammar undocumented |
| Tool-call part + valid text | accepted, tool ignored | non-text content unobserved |
| Image part + valid text | accepted, image ignored | non-text content unobserved |
| Refusal part + valid text | accepted, refusal ignored | refusal bypassed by co-present JSON |
| `{type:"text",text:{value:...}}` | local fallback | nested value unsupported |
| Empty array | local fallback | correctly fails closed |
| Missing `message.content` | local fallback | correctly fails closed |
| `choices[0].delta.content` without message | local fallback | correctly fails closed |
| Two complete JSON documents in text parts | local fallback | concatenated invalid JSON |
| Unexpected extra message key + valid string | accepted | unknown envelope metadata ignored |

The ambiguity is broader than the last test: concatenation of text fragments can form **a syntactically valid JSON value different from any individual part**, with no provenance or delimiter validation. The present test specifically proves invalid double-document concatenation falls back; it does not prove this stronger exploit.

## Source evidence

- `web/analysis.mjs:574-580`: selects `choices[0].message.content`; string accepted; array maps direct `item.text` strings and joins with `""`; no part discriminator or refusal check.
- `web/analysis.mjs:583-588`: parses joined string as JSON, with no content-part grammar.
- `web/analysis.mjs:466-479`: sanitizes fields of accepted analysis objects.
- `web/analysis.mjs:482-536`: local analysis generated before remote call and retained on exceptions.
- `web/analysis.mjs:639-642`: transport response parsed and delegated to content extractor.
- `web/analysis.mjs:618-625`: requests `response_format: json_object` through chat-completions-style messages.

## Smallest corrective proposal

Define an explicit Chat Completions response envelope: `choices` nonempty array, first choice object with `message.role === "assistant"`, `message.content` either (a) nonempty string, or (b) a nonempty array exclusively of `{type:"text",text:string}` objects. Permit multipart only when every part is a strictly supported text part; preserve original order. Reject refusal/tool/image/unknown part types, empty text aggregation, nested `text.value`, and unexpected structural alternatives. Choose and document whether unknown `message` keys are acceptable metadata; do not implicitly accept keys that signal refusal/tool calls. If multipart remains supported, explicitly document concatenate-without-separator semantics and test split-token JSON plus malformed boundaries. Any rejection must preserve local report and generic providerError without leaking raw provider payload.

## Follow-up overlap

Existing queued/running DG07 JSON normalization, JSON adapter contract, streaming/fallback and envelope-shape work may overlap the parser grammar. Separate follow-ups below are independently scoped to refusal/tool parts, multipart concatenation, and choice/message shape; coordinate before any implementation patch. Byte budget, Unicode and timeout work is explicitly excluded.

## Evidence

`docs/release-review/07-fu-multipart-discriminators.test.mjs`, SHA-256 `c6873363407a1466f5110912955f5d4238ee6b2e8b01888dde5e6305eda0f4ab`. All 11 cases assert semantic acceptance/fallback, preserved local cell content, engine mode and providerError.
