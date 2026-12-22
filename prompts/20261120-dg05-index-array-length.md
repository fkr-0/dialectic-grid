# Verify object-key versus array-length boundary

Unique OCP follow-up identity: `DG05-INDEX-ARRAY-LENGTH-SHAPE-20261120-C`
Parent: `DIALECTIC-GRID-20261120-DG05-C1-B-03-A-20261120-48D0D7`
Repo: dialectic-grid, pinned HEAD `25b4265de3afcd0847f22a4fe389b73e6662857a`.

## Goal
Host-only Node falsification of JS arrays vs plain objects at index 4294967294 and nonindex 4294967295: array length effects, sparse-array JSON stringify, object stringify, negative zero and 01; no massive array allocation or giant serialization. Use tiny controlled probes and avoid allocation proportional to 2^32.

## Scope / ownership
Own only `docs/release-review/followups/05-index-array-shape.md`. Read `web/core.mjs` and `docs/release-review/followups/05-order-index-boundaries.md` first. Original repo source and sibling owner reports STRICTLY READ ONLY; HOST ONLY, no network, Git mutation, CI, merge, push, deploy, devices, USB, browser UI mutation, next.md or firmware operations. Preserve untracked files.

## Acceptance evidence
- Verify exact pinned HEAD and source line references.
- Bound memory rigorously, prove array index/length behavior without serializing huge arrays, and show AuditTrail rejects array change objects.
- Record exact runnable host command, stdout, independent SHA-256 as applicable, unchanged vs reordered `AuditTrail.fromRecords` outcomes, uncertainty and compatibility impact.
- Do not duplicate previously dispatched full-grid replay or cross-runtime serializer follow-ups; keep evidence in your own deliverable.
- Final `agent_checkpoint` must use your assigned canonical OCP task ID, not this prompt's semantic identity unless identical; include exact receipt and follow-ups.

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
