# DG07-PREHEADER-ORDERING-FU-20261121-A

Project: dialectic-grid. Parent: DIALECTIC-GRID-DG07-NATIVE-FETCH-PREHEADER-ABORT-F-20261121-20261121-10ECAE. Baseline: 25b4265de3afcd0847f22a4fe389b73e6662857a.

Independently falsify HTTP request-close vs socket-close ordering with delayed streamed request bodies and server half-close. Own only docs/release-review/07-fu-preheader-ordering-A.test.mjs and .md. Use real native fetch on 127.0.0.1, mandatory tracked socket cleanup, no production edits. Compare server request end/aborted/close, response close and socket close with precise event timestamps. Acceptance: node --test passes, bounded time and count assertions, exact event-order evidence, SHA256 hashes, OCP checkpoint. Distinguish request completion from peer disconnect.

Read web/analysis.mjs, docs/release-review/07-fu-native-fetch-preheaders-F.test.mjs and .md. Preserve all other parallel work. Check workspace presence and claims before edits. Record verifiable follow-ups, never assume worker receipt is completion.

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
