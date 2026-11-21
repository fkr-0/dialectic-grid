# Reader cancellation after abort

## Identity
- OCP child identity: DG07-WIRE-ABORT-CANCEL-20261120-C1
- Parent: DIALECTIC-GRID-07-FU-WIRE-ABORT-PROMPT-20261120-3AA073
- Repository: dialectic-grid; pinned baseline 25b4265, inspect agent/dg-040-web-analysis pinned 7f07e44.
- Evidence starting point: docs/release-review/07-fu-wire-abort.md and docs/release-review/07-fu-wire-abort.test.mjs in isolated worktree dialectic-grid-dg07-wire-abort.

## Goal
Independently verify body reader cancellation and producer shutdown for delayed chunks, including reader.cancel rejection, abort-before-first-byte and abort-midstream. Distinguish browser-compliant streams from injected fetch mocks.

## Boundaries
HOST ONLY. Original repo and source strictly READ ONLY. Isolated worktree, report/evidence only. No network, hardware, live API, Git mutation in original, push/tag/CI/deploy. Do not edit implementation or any sibling reports. Own only docs/release-review/07-fu-wire-abort-cancel.md and isolated test evidence.

## Acceptance
- Run deterministic Node 22+ `node --test` reproductions with exact commands and pass/fail counts.
- Report exact UTF-8 byte counts, chunk schedule, signal state, reader cancellation and resulting error or completion.
- Provide the narrowest source fix proposal without editing source; checkpoint exact OCP ID and bound further work.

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
