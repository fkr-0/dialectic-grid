# Fake stream byte-reader split boundary

## Canonical operator-control-plane execution
- OCP task: DG07-ASTRAL-BYTE-STREAM-SPLITS-20261120-B1
- Parent: DIALECTIC-GRID-DG07-JSON-ASTRAL-BOUNDARY-20261120-B-PROMPT-20261120-600BEC
- Priority: 80

Own docs/release-review/dg07-byte-stream-splits-B1.md and matching .test.mjs only. Independently check UTF-8 multi-byte codepoint split across fake ReadableStream Uint8Array chunks at raw byte counts 262144 and 262145, BOM and zero-length chunks. Compare raw octet budget with decoded text budget; collect assertion counts and exact source lines. No source edits.

Pinned HEAD 7f07e440acdb1cd5dc9b975ec1f69b23424e27e5; isolated worktree; original and siblings read-only. Host-only, fake transports; no network, CI, deploy, push/tag, hardware or real provider. Read docs/release-review/dg07-json-astral-boundary-B.md and the fixture, verify Node tests and exact source lines, checkpoint exact OCP ID, provide bounded followups. No next.md.

Acceptance: deterministic node fixture exit 0; exact UTF-16/raw/reconstructed byte counts, 262144/262145 assertions; source line citations; report with falsification or explicitly non-falsifying result; verified paths in final checkpoint.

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
