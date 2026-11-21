# DG07-EQUAL-TIMER-ARBITRATION-20261121-A

Project: dialectic-grid. Host-only. Baseline 25b4265de3afcd0847f22a4fe389b73e6662857a; candidate 7f07e440acdb1cd5dc9b975ec1f69b23424e27e5. Fresh isolated worktree. Original checkout read-only. No network, browser, device, source mutation, git commit/push/tag, CI, deploy, next.md.

## Objective
Independently falsify equal-deadline timer versus transport settlement ordering.

## Ownership and acceptance
Own only a read-only independent audit and new test artifact tests/web_analysis_equal_timer_arbitration.mjs plus docs/release-review/07-equal-timer-arbitration.md. Inspect candidate 7f07e44 against baseline 25b4265. Focus on 10ms AbortController timer scheduling, already-fulfilled promises versus the timer callback, and exact observable promise-settlement precedence. Do not edit production source or my microtask cleanup test.

Acceptance:
At least 6 deterministic tests; explicit timer-first and transport-first cases; no wall-clock sleeps; tests pass on candidate or report exact reproducible failure; report exact source/test line references, commands and hashes; no production edits.

## Required evidence
- Read docs/release-review/07-web-analysis.md and web/analysis.mjs; the requested parent docs/release-review/07-timeout-equal-order.md is absent at candidate and should not be fabricated.
- Verify both pinned commits and record SHA-256 for every delivered artifact.
- Use host-only deterministic Node tests and inspect actual output; a proposed test is not evidence until run.
- Leave all production files untouched. Keep each new artifact uniquely named and do not overwrite sibling work.
- Final checkpoint must use your exact OCP task ID, list test command/exit/output, paths, hashes, findings and self-contained follow-up tasks for any remaining issue.

MANDATORY RECURSIVE DELEGATION CONTRACT (propagate verbatim in every child) Read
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
