# Verify HTTP error UI disclosure and stale report retention

## Durable identity
DG07-ENV-ERROR-UI-SINK-20261120-C
Parent OCP: DIALECTIC-GRID-DG07-FU-ERROR-STATUS-DISCLOSURE-20261120-20261120-30BA50
Repo dialectic-grid, pinned baseline 25b4265, compare agent/dg-040-web-analysis 7f07e44.

## Goal
Investigate UI status textContent, an earlier successful hybrid report followed by failed provider, and both export buttons. Fake fetch only, no real endpoints. Independently check whether secrets in HTTP error body become UI text and whether stale successful report remains exportable; avoid changes to source.

## Scope and safety
HOST ONLY. Work in a new isolated managed worktree, original and implementation source read-only. Own only report `docs/release-review/07-fu-ui-sink-retention.md` and isolated test `tests/07_fu_ui_sink_retention.test.mjs`. No real endpoints, firmware/device, main/source edits, push, CI, release, deployment, destructive cleanup or next.md. Distinct from existing byte-budget, Unicode and timeout/cancel tasks. Reuse already-active matching follow-up instead of duplicating it.

## Acceptance
- Cite exact web/analysis.mjs and web/app.mjs source lines.
- At least five independent fake-fetch cases and exact observable outcomes.
- Run `node --test tests/07_fu_ui_sink_retention.test.mjs` and `node --test tests/web_core.mjs`; report exact commands/pass-fail.
- Write `docs/release-review/07-fu-ui-sink-retention.md` with minimal proposal and overlap assessment.
- Finish with task-exact `agent_checkpoint` and operator receipt. Check fleet capacity before any child dispatch and review evidence, not just worker prose.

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
