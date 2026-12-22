# Verify RAF, abort and double-dispose race contract
Unique identity: DG-SV-ARCADE-RAF-FENCE-20261120-A.
Parent: DIALECTIC-GRID-DG-SCENE-ADAPTER-ARCADE-RESOURCE-LIFECYCLE-20261-20261120-97F3C8.
HOST ONLY. Original sources strictly read-only. No browser/GPU/npm/network Git/deploy, devices or production source edits. Read docs/reviews/scene-view-arcade-resource-lifecycle.md, docs/reviews/scene-view-adapter-seam-followup.md and exact /home/user/code/arcade-runtime/src/{sprites,ui,index}.d.ts plus relevant index.js. Work only on your unique owned report path. Cite exact file:line, distinguish proposed test plans from executed host-only checks, preserve Git state. Final OCP agent_checkpoint with verified SHA/diff and follow-ups.
Owned output: docs/reviews/scene-view-arcade-raf-fence.md.
Independently inspect whether sprite drawing, subscriptions, cancellation and deferred image completions are truly library-owned. Design a fully deterministic fake scheduler with fireEvenIfCanceled, deferred resolve/reject, generation and exact-once release counters. Define executable HOST-only static assertions/negative controls (without invoking Node/browser), and precise expected event log for unmount, resize and double-dispose. No claims of runtime test execution.
Acceptance: source line citations; separate declarative support from proposed adapter invariants; verify own report SHA and Git diff; checkpoint references.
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
