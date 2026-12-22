# DG07-NATIVE-FETCH-PREHEADERS-FU-20261121-A

@projmgrauth
Set repo: dialectic-grid

## Canonical operator-control-plane follow-up
Unique OCP task identity: DG07-NATIVE-FETCH-PREHEADERS-FU-20261121-A
Suggested catalog prompt ID: dialectic-grid-dg07-native-fetch-preheaders-fu-20261121-a
Parent: DIALECTIC-GRID-NATIVE-STREAM-20261120-A58BBE
Priority: 80

## Exclusive ownership
Independently verify only the native HTTP request phase before response headers. Use baseline 25b4265 and candidate 7f07e440acdb1cd5dc9b975ec1f69b23424e27e, a fresh isolated worktree, and read-only production source. Do not overlap the existing native WHATWG body-stream cancellation task: this lane owns request/connection abort before headers, not ReadableStream reader cancellation after headers.

Create only:
- tests/07-fu-native-fetch-preheaders.mjs
- docs/release-review/07-fu-native-fetch-preheaders.md

## Investigation and acceptance
- Build a bounded localhost HTTP server that accepts a request and withholds response headers; test the provider deadline with native Node fetch.
- Record request receipt, client disconnect, response close/finish state, and monotonic timings.
- Independently compare the injected transport's pre-header pending promise when it honors versus ignores the supplied AbortSignal; do not call external endpoints.
- Distinguish connection closure before headers from body-stream cancellation after headers and from normal no-body response settlement.
- Include deterministic negative controls, exact Node version, test exit status, SHA-256 for test/report, source line references and explicit unknowns.
- node --test tests/07-fu-native-fetch-preheaders.mjs must exit 0; any failure must include a minimal reproducible counterexample.
- No production source edits, no shared-file edits, no commit/push/tag, no network beyond loopback, no browser/device/CI/deploy, no legacy next.md.

## MANDATORY RECURSIVE DELEGATION CONTRACT (propagate verbatim in every child) Read
/home/user/code/chatgpt-tooling/packages/chatgpt-operator-skill/SKILL.md and
/home/user/code/chatgpt-tooling/packages/chatgpt-fleet-skill/SKILL.md. Use canonical
chatgpt-ops / ChatGPT ABC operator dispatch yourself, not improvised browser clicks or
legacy queue files. When you identify a substantial independent operation field that
cannot be exhaustively solved within your bounded job, dispatch 2-8 narrowly scoped
child agents with explicit ownership, acceptance criteria, evidence and followup tasks.
Prefer 2 initially, respect physical fleet capacity, queue rather than blind browser
growth, avoid duplicate/ambiguous replay. Delegate when justified, not to create
recursion for its own sake; leaf-sized work can be completed directly. YOU MUST COPY
THIS ENTIRE RECURSIVE DELEGATION CONTRACT INTO EVERY CHILD PROMPT and require every
child to propagate it unchanged to its children. Retain integration responsibility:
worker receipt is not completion, inspect artifacts/tests, dispatch corrective followups
and record durable checkpoints. No child may exceed the hardware safety boundaries
above. Use operator skill yourself even if workers are not needed, for task/checkpoint
evidence.

SPECIAL CAMPAIGN RULE: Dispatch AT LEAST THREE actual distinct follow-up ChatGPT ABC
operator OCP prompts based on your own investigation, with precise narrower ownership,
tests and verifiable deliverables; copy this entire section unchanged into all three.
Prefer independent verification, edge-case tests, integration seam checks over competing
source edits. Where dispatch is fail-closed due to permissions or fleet capacity,
preserve 3 fully executable, uniquely identified prompt files and report the exact
blocker rather than bypassing the operator. Do not recursively generate duplicate or
low-value tasks just to reach a count.
