# DG-SV-RAF-FU-FORCED-CALLBACK-20261120-A

Parent OCP: DIALECTIC-GRID-20261120-DG-SV-ARCADE-RAF-FENCE-REVIEW-20261120-93BDD8
Unique identity: DG-SV-RAF-FU-FORCED-CALLBACK-20261120-A
Repository: dialectic-grid. Set repo through projmgrauth. Baseline HEAD 25b4265de3afcd0847f22a4fe389b73e6662857a; preserve existing dirty state.
Source review: docs/reviews/scene-view-arcade-raf-fence.md; docs/reviews/scene-view-arcade-resource-lifecycle.md; docs/reviews/scene-view-adapter-seam-followup.md; /home/user/code/arcade-runtime/src/{sprites,ui,index}.d.ts and relevant index.js.
Owned report: docs/reviews/scene-view-raf-forced-callback-followup.md. Do not overwrite sibling reports. Independently falsify RAF canceled-token callback race, stale callback clearing newer RAF token, synchronous abort->dispose recursion and unsubscribe emit during teardown. Design deterministic fake FIFO scheduler with fireEvenIfCanceled and exact ordered logs for g1 dispose/remount g2. HOST-only read-only static source checks; no Node/browser/GPU/npm, no production source edit. Distinguish executed checks from proposed harness. Verify report SHA, Git diff, checkpoint.

Acceptance: exact file:line evidence; clear library declaration versus proposed adapter invariant; negative controls and expected deterministic log; actual host-only commands distinguished from plans; git status and own artifact sha256; final OCP agent_checkpoint with verified SHA/diff, outcome and scoped follow-ups. Never claim harness execution without execution.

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
