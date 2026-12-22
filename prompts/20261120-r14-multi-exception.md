# Verify independent cleanup exceptions, deterministic aggregation and remount identities

Unique task identity: `DG-SV-R14-FU-MULTIEXCEPTION-20261120-C`
Parent OCP: `DIALECTIC-GRID-DG-SV-GENERATION-R14-20261120-20261120-405FD5`
Repo: dialectic-grid. Candidate read-only branch: `agent/dg-scene-view-oracle-20261120` (c91888f2bbf5e7d4014dd8a95c8484d4a5031c7f).

## Goal
Independently specify a falsifiable deterministic fake-scheduler verification of independent cleanup exceptions, deterministic aggregation and remount identities, without claiming executable product tests when scene-view lifecycle implementation is absent.

## Inputs and scope
Read `docs/reviews/scene-view-generation-r14-reentrancy.md`, `docs/reviews/scene-view-teardown-generation-check.md`, `docs/reviews/scene-view-teardown-races-followup.md`, and `docs/reviews/scene-view-lifecycle-ticks.md`. Cite exact line-numbered `git show agent/dg-scene-view-oracle-20261120:<path> | nl -ba` evidence.
Specifically cover R14.4/R14.6/R14.8; enumerate distinct exception orderings, nested teardown during iteration and old g1 callback after g2 remount; test bounded drain and stable aggregate.
Own ONLY `docs/reviews/scene-view-generation-r14-multiexception.md`; no competing edits. HOST ONLY. No browser, GPU, npm, network Git, deploy, repository Git mutation, source edits, or hardware operations.

## Acceptance and deliverable
1. Include a deterministic ordered event queue (logical step + serial), exact resource identities, explicit sync callback injection, and force-delivery of canceled queued events; provide all specific input permutations and expected journal suffixes.
2. Include per-handle exactly-once *attempt* assertions, no post-invalidation callback effects, throwing authority spy and explicit physical-free caveat.
3. Distinguish specified-but-not-run cases from genuinely executed checks; show minimal counterexample/negative control and unsupported assumptions.
4. Verify owned report with read-only commands and sha256; final `agent_checkpoint` with this dispatched OCP task ID, evidence and any narrow follow-ups; never create next.md.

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
