# Verify returned report alias lifetime and exporter consistency

## Identity
Unique follow-up: DG07-HISTORY-ADVISORY-LATE-EXPORT-20261121-C
Parent: DIALECTIC-GRID-07-HISTORY-MUTATION-NESTED-ADVISORY-ALIAS-20261121-412468
Project: dialectic-grid

## Goal and ownership
Own independent host-only test of retained provider localReport mutation after analyzeGrid resolves, including nested arrays/objects and grid metadata and export JSON/Markdown before vs after; test mutation between exporter calls and mutation in conversion getter. Compare 25b4265 and 7f07e44, distinguish mutable report from web/app UI sink without editing it. Six deterministic cases, SHA256, docs/release-review/07-advisory-late-export.md. No implementation edits.

## Evidence context
The parent isolated baseline test docs/release-review/07-history-advisory-alias.test.mjs established mutation of the provider's localReport and post-return retained reference, and accessor throws. Parent report docs/release-review/07-history-advisory-alias.md; baseline 25b4265de3afcd0847f22a4fe389b73e6662857a, candidate 7f07e44. Check preexisting OCP children for overlap before new followups.

## Acceptance
- Fresh isolated worktree, original/candidate sources strictly read-only; no npm, browser, GPU, devices, network/endpoints, CI, Git network/push/release/deployment, destructive cleanup, next.md or duplicate dispatch.
- Produce reproducer fixture, 6 deterministic cases, SHA256 for both test fixture and output, and exact baseline/candidate interpretation; explicitly distinguish thrown promise from completed report.
- Own only named report and isolated evidence. Verify with Node, document command, exit code, expected and actual outcomes; checkpoint exact OCP task identity.
- Independently investigate integration seam and record actionable followups, avoid competing UI sink edits.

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
