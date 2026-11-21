# DG07-MD-EMPTY-PROVIDER-SHAPE-EDGE-20261121-A
Unique follow-up identity: DG07-MD-EMPTY-PROVIDER-SHAPE-EDGE-20261121-A
Parent: DIALECTIC-GRID-EMPTY-ARRAY-20261120-957DFA
Repo: dialectic-grid; priority 75.

## Ownership
Host-only. Read-only source: baseline 25b4265de3afcd0847f22a4fe389b73e6662857a and implementation 7f07e440acdb1cd5dc9b975ec1f69b23424e27e5. Use a fresh isolated worktree based on 7f07e44. Do not modify source files, implementation or tests shared with sibling tasks. No browser, GPU, npm, devices, endpoints, network Git, pushes, CI, releases, deployment, destructive cleanup, or next.md. Do not access the dirty shared checkout for writes. Own only your unique report and evidence paths named below. Check existing OCP tasks before any follow-up.
Exclusive owned outputs:
- docs/release-review/evidence/dg07-md-empty-array/followups/DG07-MD-EMPTY-PROVIDER-SHAPE-EDGE-20261121-A.md (this prompt is immutable; do not rewrite it)
- docs/release-review/evidence/dg07-md-empty-array/followups/DG07-MD-EMPTY-PROVIDER-SHAPE-EDGE-20261121-A-report.md
- docs/release-review/evidence/dg07-md-empty-array/followups/DG07-MD-EMPTY-PROVIDER-SHAPE-EDGE-20261121-A/ (test runner and raw results)

## Objective
Independently test the five required semanticProvider array fields against missing, undefined, null, scalar, object, and valid [] inputs, one field at a time and in selected multi-field combinations. Distinguish valid empty-list semantics from malformed response rejection and from provider fallback. Compare exact behavior of baseline and implementation using source loaded in memory from both immutable commits. This task owns provider shape validation only; do not re-test Markdown heading rendering or DOM presentation.

## Required method
1. Read both operator/fleet skills named below and inspect canonical OCP tasks before follow-ups.
2. Use deterministic host Node fixtures with a mocked provider; load each commit via git show into memory, never checking out or overwriting tracked source.
3. Include at least 12 fixtures: each of the five fields individually omitted, each individually null, each individually scalar/non-array, all-five [] baseline, and one valid mixed shape. Add carefully selected combinations where useful.
4. Record whether analyzeGrid preserves hybrid mode or falls back to local, whether semanticProvider is retained/null, providerError state, and JSON presence/value for every field.
5. Use exact source line refs, full commit hashes, blob IDs and SHA256 values. State test environment/version and exact run command. Keep a distinction between fail-closed rejection of an invalid shape and accidental rejection of valid [].
6. Add mutation-negative controls (e.g. replace one empty array with null or delete one required property) to prove fixture assertions detect invalid cases.
7. Report any difference between commits with evidence, not inference. No source edits. Provide a durable agent_checkpoint for your actual canonical OCP task ID.

## Acceptance
- At least 12 deterministic fixtures run against both pinned commits.
- Individually omit/null/non-array every one of the five required arrays.
- Demonstrate that valid [] is accepted and distinct from omitted/null/non-array.
- Exact machine-readable results and SHA256 manifest included.
- Clear scope boundary: no Markdown or DOM-rendering claims beyond necessary report context.
- Identify justified remaining follow-ups, or explicitly state none.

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
