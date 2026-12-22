# Verify pending analysis export revision identity

Unique OCP follow-up: DG07-C3-PENDING-EXPORT-REVISION-C1AAD9-FU3
Parent: DIALECTIC-GRID-DG07-EXPORT-STATE-C3-PROVIDER-REJECT-20261121-C1AAD9.
Project: dialectic-grid. Priority 80.

## Goal
Test exportAnalysisJson and exportAnalysisMarkdown while a newer provider request is pending, before and after changed save. Check that exported report revision matches source snapshot or explicitly document absent guard. Four deterministic Node host-only cases, compare pinned revisions; do not change source.

## Context
Pinned baseline: 25b4265de3afcd0847f22a4fe389b73e6662857a. Candidate: 7f07e440acdb1cd5dc9b975ec1f69b23424e27e5. Parent report: docs/release-review/07-fu-export-c3-provider-reject.md. Inspect existing child tasks before further delegation.

## Scope
HOST ONLY. Fresh isolated worktree, source/main read-only. No browser, GPU, npm, device, network, push, CI, deployment, cleanup or next.md. Do not edit web source. Do not replicate C3 parent ownership. Own only docs/release-review/07-fu-export-c3-pending-export-revision.md and tests/07-export-c3-pending-export-revision.mjs. Use projmgrauth Workspace Bridge and canonical OCP checkpoint with exact assigned task ID.

## Acceptance
- Execute `node tests/07-export-c3-pending-export-revision.mjs` and show per-case outcomes for both pinned revisions.
- Report exact source lines and SHA-256 hashes of artifacts.
- Analyze an independently falsifiable status/export identity property; state observation versus intended semantics.
- Confirm report and tests exist in isolated worktree, and checkpoint the durable task identity.

## Deliver
Leave review artifacts in the isolated worktree without pushing or deploying; report worktree path and test evidence.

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
