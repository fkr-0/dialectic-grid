# Verify cancellation after speculative queued producer work

Unique follow-up: DG07-PREFETCH-QUEUE-CANCEL-20261121-D. Parent: DIALECTIC-GRID-DG07-BYTE-PREFETCH-FU-20261121-20261121-8B5747. Baseline 25b4265de3afcd0847f22a4fe389b73e6662857a.

Falsify claim that strict 262145-byte rejection implies no prefetched upstream pulls. Controlled HWM1 paused consumer with gated sync/promise pull source, record pull/enqueue/read/cancel causal events; distinguish already-queued side effects from post-cancel suppression. Avoid generic cancel-error/hung-body task scopes.

Exclusive deliverables tests/07-prefetch-queue-cancel-fu.mjs and docs/release-review/07-prefetch-queue-cancel-fu.md, no production/network. Read tests/07-byte-prefetch-fu.mjs. Acceptance: node tests/07-prefetch-queue-cancel-fu.mjs exits 0 with assertions/events at byte threshold, hashes, stdout/exit and caveats. Catalog overlap check, checkpoint exact injected OCP identity, receipt.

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
