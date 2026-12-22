# Follow-up C: Multiplayer topology mutation and provenance encapsulation

Canonical follow-up ID: DIALECTIC-GRID-ROOM-TOPOLOGY-SEAM-FOLLOWUP-20261120-C
Repository: dialectic-grid, baseline 25b4265de3afcd0847f22a4fe389b73e6662857a.

## Ownership
Own a new isolated test file and integration note only. Do not edit web/core.mjs, web/multiplayer.mjs, web/app.mjs, existing tests, release workflows, or shared main. Coordinate with lanes 05/06. No external signaling, browser mutation, tag, push, or deploy.

## Objective
Determine whether exposing CollaborativeGrid.workspace permits mutations (especially resize/topology changes) outside the multiplayer operation log, creating state that exportState/fromState cannot reproduce. Inspect all callers for compatibility implications.

## Acceptance
- Reproduce any out-of-band workspace mutation and compare live workspace snapshot, exported multiplayer state, reconstructed workspace, and SHA-256 provenance.
- Cover resize expansion/shrink, direct edit, and import/base-document boundaries; distinguish intentionally unsupported behavior from accidental API exposure.
- Recommend a minimal 0.4.0-safe integration seam (read-only snapshot facade or room-owned mutation methods) without competing source edits.
- Record commands/exit codes, branch commit, evidence, and agent_checkpoint.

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