# Falsify callback and proxy error-value disclosure

## Identity
- Unique OCP follow-up: DG07-REPORT-CALLBACK-VALUES-20261120-B
- Parent: DIALECTIC-GRID-20261120-DG07-ERROR-REPORT-BOUNDARY-20261120-C7D9F2
- Repository: dialectic-grid
- Baseline: 25b4265de3afcd0847f22a4fe389b73e6662857a
- Compared implementation: 7f07e44
- Read parent report docs/release-review/07-fu-report-boundary.md.

## Goal
Use fake fetch and direct injected providers to test thrown primitive, Error with throwing message getter, custom toString, failed response.text and response.json, and callbacks returning malformed values. Distinguish failed serialization from unsafe UI interpolation; do not overlap timeout, huge-body, or Unicode-specific campaigns.

## Scope and safety
HOST ONLY. Fresh managed isolated worktree. Production sources read-only. Own only tests/07_fu_callback_values.test.mjs and docs/release-review/07-fu-callback-values.md. No real endpoints, firmware/device, source edits, push, CI, deployment, destructive cleanup, or next.md. Check existing matching OCP work before admitting; do not duplicate.

## Acceptance
- At least five independent deterministic cases with exact observed outputs.
- Cite exact source lines from web/analysis.mjs and web/app.mjs.
- Run node --test tests/07_fu_callback_values.test.mjs and node --test tests/web_core.mjs; preserve exact exit results.
- Document overlap with existing transport, error UI, Unicode and timeout tasks in docs/release-review/07-fu-callback-values.md.
- Final exact-ID agent_checkpoint and OCP receipt; inspect own artifact evidence.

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
