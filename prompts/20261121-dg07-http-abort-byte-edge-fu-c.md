# Verify HTTP diagnostic UTF-8 byte threshold and allocation edges

Unique follow-up: DG07-HTTP-ABORT-BYTE-EDGE-20261121-C. Parent: DIALECTIC-GRID-DG07-UTF8-INTEGRATION-FU-B-3-20261121-20261121-A09C05. Pinned HEAD 25b4265de3afcd0847f22a4fe389b73e6662857a.

Own an independent test-only bounded diagnostic reader oracle; test inclusive 4095/4096/4097 raw bytes, 4-byte astral splits, malformed UTF-8 at boundary, zero-byte chunks, huge first chunk, misleading Content-Length, chunk mutation after enqueue, and errors from body getter/reader.cancel. Quantify retained bytes and cancellation counts; contrast with actual unbounded response.text() on HEAD. Unique docs/release-review/dg07-http-abort-byte-edge-fu-c.test.mjs and .md, >=8 deterministic Node tests, node --test, SHA256, observed/proposed matrix. No source edits, live provider, merges, pushes, deployment. Avoid overlap with existing Content-Length policy oracle by focusing memory retained in the test-only adapter.

### Recursive delegation contract (must be copied verbatim in each dispatched child)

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
