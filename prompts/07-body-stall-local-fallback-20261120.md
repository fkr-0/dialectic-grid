# Local report integration seam

Unique OCP identity: DG07-BODY-STALL-LOCAL-FALLBACK-20261120-C
Parent: DIALECTIC-GRID-07-TIMER-BODY-STALL-20261120-684F56
Repo: dialectic-grid; baseline 25b4265; candidate 7f07e44. Read docs/release-review/07-timer-fu-body-stall.md and tests/07-timer-fu-body-stall.mjs first. If unavailable, use web/analysis.mjs and explicitly record missing evidence.

## Scope
Independently test analyzeGrid() fallback and privacy-safe providerError after body read AbortError versus HTTP error versus late success. Use a minimum valid GridWorkspace; assert engine.mode, local semanticProvider, no raw diagnostics, and failure recovery in subsequent analysis. Focus integration seam, not low-level timeout behavior.

## Boundaries
HOST ONLY, detached isolated worktree, original repository and source strictly read-only. Offline Node harness, no network/browser/device/CI/deploy/push/tag/next.md. Do not edit sibling reports. Check OCP catalog for exact duplicate identity before action.

## Acceptance
- Deliver docs/release-review/07-body-stall-local-fallback.md and executable tests/07-body-stall-local-fallback.mjs with scenario table, Node version, exact stdout and exit code.
- Run node --test tests/07-body-stall-local-fallback.mjs and git diff --check.
- Checkpoint exact OCP identity with artifacts and clearly identified uncertainty. Follow-ups only if justified.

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
