# Verify unsupported AbortController and atypical timeout input

Unique child OCP identity: DG07-DEADLINE-NO-ABORT-20261120-C
Parent: DIALECTIC-GRID-07-FU-TIMEOUT-TRANSPORT-20261120-B-20261120-4462FB

## Goal
Independently assess module injected fetch when globalThis.AbortController is unavailable, abort event listener throws, abort signal ignored, and timeoutMs boundaries including 1, 20, 120000, 0, NaN, Infinity. Use guarded process-isolated fake mocks and 100ms watchdog. Own portability/deadline validation only; avoid stream budgets and body cancellation overlap.

## Scope
Repo dialectic-grid baseline 25b4265de3afcd0847f22a4fe389b73e6662857a; compare agent/dg-040-web-analysis pinned 7f07e440acdb1cd5dc9b975ec1f69b23424e27e5. HOST ONLY, isolated worktree, original repository and implementation STRICTLY READ ONLY. No source edits, devices, live providers, network endpoints, shared edits, push/tag/CI/release/deploy, cleanup, or next.md. Own only docs/release-review/07-fu-abort-unavailable.md and adjacent standalone test evidence. Check catalog for duplicates before work.

## Acceptance
- Execute deterministic local Node fake-fetch probes with timeoutMs=20, bounded watchdog and exact node commands; record actual stdout/exits, signal vs settlement, file/line citations.
- Compare both revisions, document pass/fail and minimal corrective suggestion; explicitly note overlap with DG07-WIRE-ABORT-20261120-C and related wire-byte followups.
- Deliver docs/release-review/07-fu-abort-unavailable.md on a distinct review branch and checkpoint with exact dispatched OCP task id. Further recursion only for independent substantial tasks, preserve hardware boundaries.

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
