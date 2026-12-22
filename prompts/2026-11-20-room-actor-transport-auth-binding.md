# Follow-up A: Bind room actor identity to authenticated transport membership

Canonical follow-up ID: DIALECTIC-GRID-ROOM-AUTH-BINDING-FOLLOWUP-20261120-A
Repository: dialectic-grid, baseline 25b4265de3afcd0847f22a4fe389b73e6662857a.

## Ownership
Read-only investigation and isolated tests only. Do not edit web/core.mjs, web/multiplayer.mjs, web/app.mjs, existing tests, release workflows, or shared main. Coordinate findings with lanes 05/06/04. No external signaling, live room join, browser mutation, tag, push, or deploy.

## Objective
Independently verify the counterexample that any sender able to submit a syntactically valid operation under an admitted actorId can impersonate that actor. Determine whether PeerJS metadata, WebSocket relay frame actorId, join-request participant, and state targetActorId are authenticated or merely asserted by the client.

## Acceptance
- Trace every ingress path and identify where transport connection identity is or is not bound to actorId, sessionId, role, and membership.
- Add a new isolated Node-only test file (do not modify existing tests) demonstrating any accepted impersonation path and any rejection guarantees.
- Recommend the smallest future authorization seam: authenticated relay-issued membership/session capability or signed operation envelope, with replay protection and explicit trust assumptions.
- Record exact commands/exit codes, branch commit, source line evidence, and agent_checkpoint. Do not claim authentication where no cryptographic or trusted-server proof exists.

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