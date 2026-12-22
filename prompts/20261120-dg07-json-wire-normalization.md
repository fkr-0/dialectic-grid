# Independently quantify JSON wire-vs-reserialized divergence

## Identity
- Canonical OCP task identity: `DIALECTIC-GRID-07-JSON-WIRE-NORMALIZATION-20261120-A`
- Parent: `DIALECTIC-GRID-07-FU-WIRE-JSON-FALLBACK-PROMPT-20261120-0926EC`
- Project: dialectic-grid, baseline 25b4265, inspect branch agent/dg-040-web-analysis pinned 7f07e44.

## Scope and acceptance
Own only docs/release-review/07-fu-json-wire-normalization.md and a uniquely named fixture. At pinned 7f07e44, compare raw UTF-8 byte sequences with response.json-only reconstructed JSON: escaped Unicode, whitespace, duplicate keys, multibyte astral characters and boundary 262144/262145. Fake transports only. Supply reproducible Node assertions and tabulate accepted/rejected, precise source lines, minimal mitigation; no source mutation.
- Host-only. Isolated worktree. Original repository, sibling files and implementation source strictly READ ONLY; no network, CI, deploy, push/tag, hardware, live provider or shared edits.
- Check overlap with docs/release-review/07-fu-wire-json-fallback.md and 07-followup-stream-budget.md; avoid duplicating their work.
- Checkpoint exact OCP ID with test outcomes and verifiable paths, bounded follow-up and receipt. Do not create next.md.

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
