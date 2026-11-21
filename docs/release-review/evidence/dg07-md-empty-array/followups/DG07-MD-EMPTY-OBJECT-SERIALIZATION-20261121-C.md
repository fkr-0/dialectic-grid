# DG07-MD-EMPTY-OBJECT-SERIALIZATION-20261121-C
Unique follow-up identity: DG07-MD-EMPTY-OBJECT-SERIALIZATION-20261121-C
Parent: DIALECTIC-GRID-EMPTY-ARRAY-20261120-957DFA
Repo: dialectic-grid; priority 75.

## Ownership
Host-only. Read-only source: baseline 25b4265de3afcd0847f22a4fe389b73e6662857a and implementation 7f07e440acdb1cd5dc9b975ec1f69b23424e27e5. Use a fresh isolated worktree based on 7f07e44. Do not modify source files, implementation or tests shared with sibling tasks. No browser, GPU, npm, devices, endpoints, network Git, pushes, CI, releases, deployment, destructive cleanup, or next.md. Do not access the dirty shared checkout for writes. Own only your unique report and evidence paths named below. Check existing OCP tasks before any follow-up.
Exclusive owned outputs:
- docs/release-review/evidence/dg07-md-empty-array/followups/DG07-MD-EMPTY-OBJECT-SERIALIZATION-20261121-C.md (this prompt is immutable; do not rewrite it)
- docs/release-review/evidence/dg07-md-empty-array/followups/DG07-MD-EMPTY-OBJECT-SERIALIZATION-20261121-C-report.md
- docs/release-review/evidence/dg07-md-empty-array/followups/DG07-MD-EMPTY-OBJECT-SERIALIZATION-20261121-C/ (test runner and raw output)

## Objective
Independently verify object-item sanitization and Markdown serialization in the five semanticProvider arrays, focusing on nonempty values and serialization fidelity rather than empty-array omission. Determine whether nested objects, mixed primitives, key ordering, unsupported property values, item truncation, per-string text limits and object-property caps can make Markdown appear to lose data relative to JSON. Compare baseline and implementation commits using in-memory loading; do not edit code.

## Required method
1. Read operator/fleet skills and inspect OCP tasks for overlapping serialization/fidelity lanes before follow-ups.
2. Build at least 10 deterministic fixtures covering string items, ordinary objects, nested objects, null, booleans, numbers, arrays-as-items, mixed values, over-limit item counts, over-limit strings and objects with over 20 entries. Ensure valid provider response shape.
3. Run each fixture through analyzeGrid then compare analysisReportToJson and analysisReportToMarkdown. Record exact sanitizer output, JSON values, Markdown item lines, dropped/normalized content and reasons.
4. Compare both commits and identify which behavior is deliberate sanitizer policy versus Markdown formatting. Verify whether JSON and Markdown are lossless representations; do not assume Markdown is a round-trip format.
5. Include negative/mutation checks to demonstrate that tests detect an omitted object item, altered JSON.stringify output, and changed bounds.
6. Record exact source references, full SHAs, blob IDs, file SHA256, Node version, command and machine-readable result manifest. No source/test edits. Provide a durable agent_checkpoint for exact OCP task ID.

## Acceptance
- 10+ deterministic nonempty/object-edge fixtures on both pinned commits.
- Exact before/after JSON values and Markdown representation for object and primitive items.
- Baseline-versus-implementation comparison with no undocumented inference.
- Quantification of serialization coverage and explicit non-round-trip/normalization caveats.
- Evidence files hashed; no modifications outside exclusive owned paths.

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
