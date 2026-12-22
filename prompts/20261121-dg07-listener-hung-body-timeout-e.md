# Falsify deadline when response.json/text never settles after fetch fulfillment

## Identity
Unique follow-up: DG07-LISTENER-BALANCE-HUNG-BODY-E-20261121; parent OCP DIALECTIC-GRID-DG07-CANCEL-LIFECYCLE-FU-C-LISTENER-BALANCE-20261121-DB6132. Project dialectic-grid pinned HEAD 25b4265de3afcd0847f22a4fe389b73e6662857a. Read web/analysis.mjs, docs/release-review/07-fu-listener-balance-C.test.mjs and matching .md.

## Goal
Falsify deadline when response.json/text never settles after fetch fulfillment. Independent falsification, evidence-only; do not modify product source or sibling artifacts.

## Scope
Own docs/release-review/07-fu-hung-body-timeout-E.test.mjs and matching .md only. Inject fetch success and HTTP error responses whose json()/text() remain pending across timeout. Use bounded observer watchdog to avoid hanging Node process; prove whether provider analyze promise settles without changing web/analysis.mjs. Include abort-signal state, timer cleanup implications, and exact implementation acceptance criteria.

## Acceptance
- Run `node --test docs/release-review/07-fu-hung-body-timeout-E.test.mjs` and report full pass/fail counts plus reproducible command.
- Hash owned test and note with sha256sum; document application versus transport listener attribution and limitations.
- Record evidence in exact OCP agent_checkpoint. Leave work uncommitted for integration review; include independent follow-up if substantial gap remains.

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
