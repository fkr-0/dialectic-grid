# Falsify JSON-only body fallback listener cleanup

Unique OCP follow-up: `DG07-CANCEL-B-INTEGRATION-FU-FALLBACK-LISTENER-20261121-DDC9D6`. Parent: `DIALECTIC-GRID-07-FU-CANCEL-ERRORS-B-INTEGRATION-20261121-DDC9D6`.

## Goal
Probe abort before consumption, after successful JSON-only fake completion, and while never-resolving json/text ignores abort. Count addEventListener/removeEventListener, ensure a bounded caller outcome and no later unhandled rejection. Use isolated child process for rejection warning oracle.

## Context
- Repo dialectic-grid pinned baseline `25b4265de3afcd0847f22a4fe389b73e6662857a`.
- Read `web/analysis.mjs`, `docs/release-review/07-fu-cancel-errors-B-integration.test.mjs` and corresponding .md before testing.
- Proposed bounded response reader is a model, not a production source fix.

## Scope
- Own only `docs/release-review/07-fu-cancel-B-fallback-listener-DDC9D6.test.mjs` and `docs/release-review/07-fu-cancel-B-fallback-listener-DDC9D6.md`. No shared source edits, no live provider, no destructive operations.

## Acceptance
- Run `node --test docs/release-review/07-fu-cancel-B-fallback-listener-DDC9D6.test.mjs`; record exact transcript and SHA256 of both owned files.
- Document at least one independently established counterexample or explain precisely why all explored cases held.
- Supply bounded patch design and explicit remaining uncertainty in the report.
- Checkpoint with exact assigned OCP identity and evidence; do not claim delivery equals completion.

## Mandatory delegation and campaign contract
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

