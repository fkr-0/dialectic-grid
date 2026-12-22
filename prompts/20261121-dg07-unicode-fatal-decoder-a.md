# Test fatal UTF-8 decoding and split-chunk substitution

## Identity
Unique follow-up: `DG07-UNICODE-FATAL-DECODER-A-20261121`.
Parent OCP: `DIALECTIC-GRID-DG07-UNICODE-REENCODE-FU-20261121-20261121-225A0F`.
Repository: dialectic-grid. Baseline pinned HEAD `25b4265de3afcd0847f22a4fe389b73e6662857a`.

## Context and scope
Read `docs/release-review/07-unicode-reencode-fu.md` and `tests/07-unicode-reencode-fu.mjs` first.
Check the OCP catalog for duplicate ownership before any subsequent dispatch.
Own only `tests/07-unicode-fatal-decoder-a.mjs` and `docs/release-review/07-unicode-fatal-decoder-a.md`. No production edits, commits, pushes, live provider calls, hardware access, or legacy next.md.
For FF, E2, C0 AF and ED A0 80, split each sequence at every possible chunk boundary and compare fatal TextDecoder streaming errors with nonfatal replacement counts. Cover 262143/262144/262145 raw bytes. Assert SHA-256, EOF and exact threshold independent of decoded text; distinguish decoder flush and JSON syntax failures. >=12 deterministic assertions.

## Acceptance and deliverable
- Execute `node tests/07-unicode-fatal-decoder-a.mjs` with exit 0, report Node version and counts.
- Capture expected/observed native JSON and provider behavior, SHA-256 and UNKNOWN caveats in `docs/release-review/07-unicode-fatal-decoder-a.md`.
- Use authenticated projmgrauth workspace tools and `agent_checkpoint` with the exact dispatched OCP task identity; a receipt alone does not certify completion.
- Respect existing concurrent file owners. Review test source and outputs before closing.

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
