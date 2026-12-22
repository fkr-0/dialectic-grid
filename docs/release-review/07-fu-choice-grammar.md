# DG07-MULTIPART-FU-CHOICE-GRAMMAR-20261120-C

OCP: `DIALECTIC-GRID-07-FU-CHOICE-GRAMMAR-20261120-C5497A`
Parent: `DIALECTIC-GRID-DG07-FU-MULTIPART-DISCRIMINATORS-20261120-20261120-396034`.
Read-only comparison: `25b4265de3afcd0847f22a4fe389b73e6662857a` versus `7f07e44`.
Scope: envelope grammar only; no real endpoint and no source changes.

## Verdict

**High confidence: envelope discriminator gap.** `extractAssistantContent` indexes
`payload?.choices?.[0]?.message?.content` and checks only string versus array
(implementation `web/analysis.mjs:574-580`). It never verifies an actual
choice array, assistant role, successful finish reason, refusal, or tool-call
absence. A response with valid-looking advisory JSON in a non-assistant,
refused, tool-call, or truncated message is accepted.

The request is non-streaming Chat Completions with `response_format:
{type:"json_object"}` (`web/analysis.mjs:616-625`); streaming `delta`
is therefore unsupported. `choices[0]` means the code does not search
for a later valid choice.

## Fake-fetch matrix

The isolated `07-fu-choice-grammar.test.mjs` executes 20 fixtures with a
fake `fetchImpl` (no network). All 20 tests pass on both revisions; the
assertions explicitly encode the *observed*, not the desired, acceptance.

| Envelope condition | Observed in both revisions | Proposed |
| --- | --- | --- |
| Assistant role + stop + JSON text | accept | accept |
| Role absent | accept | reject by default; opt-in legacy |
| Role `user` or `tool` | accept | reject |
| `finish_reason: "length"` | accept | reject incomplete content |
| `finish_reason: "tool_calls"` | accept | reject |
| Nonempty `tool_calls` alongside content | accept | reject |
| Non-null `refusal` alongside content | accept | reject |
| Extra metadata/keys | ignore | allow safe extras |
| Missing, null or empty `choices` | reject | reject |
| Null first choice/message/content | reject | reject |
| `delta` instead of `message` | reject | reject in non-stream |
| Empty string content | reject | reject |
| Invalid first choice, valid second | reject | reject or explicitly select by index |
| Object `choices: {"0": choice}` | accept | reject (require array) |

The fixture also checks every accepted/rejected implementation response:
`result.cells` and `result.totals` remain deeply equal to a local-only
`analyzeGrid` invocation. The original baseline throws for invalid
envelopes (`web/analysis.mjs:520-524`), whereas the implementation catches
provider errors, clears advisory data, records a generic error and resets
mode to local (`web/analysis.mjs:525-535`). Valid-looking but semantically
disqualified envelopes bypass this fallback.

## Suggested tight supported grammar

1. Top-level JSON object with an actual `choices` array and at least one item.
2. Deterministically inspect only first choice (no silent skip); it must
   be a non-null object with a non-null object `message`.
3. `message.role === "assistant"`; require `message.content` to be
   a string containing one complete JSON object, or a deliberately supported
   bounded content-parts array with verified text part discriminators.
4. `finish_reason === "stop"`; reject `length`, `content_filter`,
   `tool_calls` and unknown non-success reasons. Treat absent/null finish
   reason as a **documented optional compatibility mode** only.
5. Reject non-null `message.refusal`, nonempty `message.tool_calls` and
   `function_call` where present; don't let ordinary content override
   an explicit refusal/tool intent.
6. Allow unknown harmless metadata keys for vendor compatibility, but do
   not allow them to substitute for required discriminators. Keep existing
   size, parsed-object shape and sanitized local fallback bounds.

**Compatibility caveats:** The project's existing `tests/web_core.mjs`
fake provider omits both role and finish reason (`tests/web_core.mjs:308-322`);
strict parsing would require adjusting that fixture. Some OpenAI-compatible
servers omit finish reason, omit role, or use content-part arrays, so an
explicit compatibility switch and coverage corpus may be preferable to
silently broad acceptance. Extra keys should not cause gratuitous breakage.
No claim is made about real vendor behavior without endpoint tests.

## Exact verification

```sh
node --test docs/release-review/07-fu-choice-grammar.test.mjs
# baseline: 20 pass, 0 fail
DG_ANALYSIS_MODULE=/home/user/code/dialectic-grid-choice-grammar-impl-20261120/web/analysis.mjs node --test docs/release-review/07-fu-choice-grammar.test.mjs
# implementation: 20 pass, 0 fail
node --test tests/web_core.mjs
# baseline existing suite: 24 pass, 0 fail
DG_ANALYSIS_MODULE=/home/user/code/dialectic-grid-choice-grammar-impl-20261120/web/analysis.mjs node --test /home/user/code/dialectic-grid-choice-grammar-impl-20261120/tests/web_analysis_release.mjs
# implementation release suite: 5 pass, 0 fail
```

## Overlap and follow-ups

No source edits. The matrix touches same parsing boundary as multipart
discriminators, refusal-parts, transport envelope and status review lanes,
but owns only choice-level structural discriminators. Three narrower
independently executable operator prompts are preserved under
`docs/release-review/evidence/*.prompt.md`: role/choice-array, finish/refusal,
and delta/compatibility. Dispatch contingent on operator health/admission.
