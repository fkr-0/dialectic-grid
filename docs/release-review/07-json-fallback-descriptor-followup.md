# DG07 JSON fallback descriptor follow-up

## Scope and provenance

This is a host-only, deterministic Node test of response `json` property lookup and invocation after the candidate takes its JSON fallback. Fetch-stage behavior, body transport, and the `analyzeGrid` classifier are not exercised. The four cases are compared with the equivalent baseline `response.json()` lookup; the baseline does not inspect `response.text` at all.

Both source modules were loaded directly from Git objects by `tests/07-json-fallback-descriptor-followup.mjs`, without checking out or modifying the candidate:

| Pinned revision | Source object | SHA-256 |
|---|---|---|
| Baseline `25b4265de3afcd0847f22a4fe389b73e6662857a` | `web/analysis.mjs` | `9d6b96d5474416766125f3b5e5e25a5873a73a0c125e8086223b1c60afc5466c` |
| Candidate `7f07e440acdb1cd5dc9b975ec1f69b23424e27e5` | `web/analysis.mjs` | `3a2ac5de0c09c6eff436cbce2c9cb14a33b636e84c15d2dc3fa3517054ec57e9` |

Relevant source lines:

- Baseline performs unconditional `await response.json()` at `web/analysis.mjs:627`; its `AbortError` mapping is at line 630.
- Candidate first selects the fallback using `typeof response.text === "function" ? ... : ...` and calls `response.json()` at `web/analysis.mjs:639`; the matching `AbortError` mapping is at line 644.
- Candidate's serialization round-trip (`JSON.stringify` around the returned value) is part of the candidate line-639 fallback expression; baseline consumes the parsed value directly.

## Results

Each case ran against both modules. `text` calls were zero in all cases: the candidate only reads the deliberately non-callable `text` accessor, while baseline never reads it. `signal.aborted` remained `false` in every case.

| Case | Module | text gets / calls | json gets / calls | Getter `this` / function `this` | Result / error |
|---|---|---:|---:|---|---|
| Inherited callable data method | Candidate | 1 / 0 | 1 / 1 | N/A / response | Success; `{ result: "ok" }` |
| Inherited callable data method | Baseline | 0 / 0 | 1 / 1 | N/A / response | Success; `{ result: "ok" }` |
| Own accessor returns callable | Candidate | 1 / 0 | 1 / 1 | response / response | Success; `{ result: "ok" }` |
| Own accessor returns callable | Baseline | 0 / 0 | 1 / 1 | response / response | Success; `{ result: "ok" }` |
| Own accessor returns non-callable `41` | Candidate | 1 / 0 | 1 / 0 | response / not invoked | `TypeError: response.json is not a function` |
| Own accessor returns non-callable `41` | Baseline | 0 / 0 | 1 / 0 | response / not invoked | `TypeError: response.json is not a function` |
| Own accessor throws pre-deadline `AbortError` | Candidate | 1 / 0 | 1 / 0 | response / not invoked | Original `AbortError: descriptor abort before deadline`; final `Error: AI endpoint timed out` |
| Own accessor throws pre-deadline `AbortError` | Baseline | 0 / 0 | 1 / 0 | response / not invoked | Original `AbortError: descriptor abort before deadline`; final `Error: AI endpoint timed out` |

The event trace confirms ordering. Candidate success paths are `fetch resolved → get text → get json → call json`; the candidate error paths stop after the `json` getter. Baseline paths begin at `fetch resolved → get json`, because it has no text-property branch.

For the pre-deadline abort case, `json` getter count is one and invocation count is zero. The getter throws before the deadline, and `signal.aborted === false` both immediately after the throw and when the provider rejects. The provider nevertheless maps solely on `error.name === "AbortError"` to the timed-out message. This classification is identical in the baseline and candidate; it is not a new candidate-only behavior and no classifier change was made in this descriptor-only task.

## Interpretation

1. Inherited callable properties work. An inherited data-property method is looked up once and called once.
2. Each own accessor is evaluated exactly once with the response object as the getter's `this`. If it returns a function, the call expression also preserves the response object as the function's `this`.
3. If the accessor returns a non-function, the getter runs once and invocation fails with a native `TypeError`; neither implementation silently treats it as an absent method.
4. A getter-thrown `AbortError` is treated as a timeout regardless of the abort signal state. Baseline and candidate map it identically.

No production code, shared test, or sibling report was changed. These tests deliberately exclude the parent task's ordinary absent/non-function `text` fallback-success cases and callable-text control.

## Verification

```text
Node: v26.13.1
Command: node --test tests/07-json-fallback-descriptor-followup.mjs
Exit: 0
Tests: 4 passed, 0 failed, 0 skipped
```
