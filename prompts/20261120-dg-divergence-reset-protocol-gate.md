# Specify divergent replica reset authority gate

## Canonical follow-up identity
DG-GOVAUTH-FU-20261120-DG-DIVERGENCE-RESET-PROTOCOL-GATE
Parent: DIALECTIC-GRID-20261120-DG-GOVERNANCE-SNAPSHOT-AUTHORITY-ORACLE-20261120-C65F75
Baseline: 25b4265; project dialectic-grid; preserve all other lanes.

## Goal and ownership
Own docs/reviews/2026-11-20-divergence-reset-protocol-gate.md and optionally tests/integration_divergence_reset_gate.rs on isolated branch agent/dg-divergence-reset-gate-20261120. Falsify normal snapshot install after halted divergence, cross-realm ticket, old lineage, repeated ticket, stale governance authorization. Do not implement speculative public reset API or edit existing src. Provide explicit missing seam and detailed auditable operator-authority protocol proposal with exact negative fixture and acceptance matrix. Distinguish local process credentials, remote crypto, electorate, realm admin.

## Acceptance
- cargo test --test integration_divergence_reset_gate if created; cargo fmt --all -- --check
- Record actual pass/failure, a bounded independent review, commit SHA and milestone/final agent_checkpoint.
- Inspect canonical OCP duplicates before any child dispatch; never replace next.md.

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
worker receipt is not completion, inspect artifacts/tests, dispatch corrective
followups and record durable checkpoints. No child may exceed the hardware safety
boundaries above. Use operator skill yourself even if workers are not needed, for task/checkpoint
evidence.

SPECIAL CAMPAIGN RULE: Dispatch AT LEAST THREE actual distinct follow-up ChatGPT ABC
operator OCP prompts based on your own investigation, with precise narrower ownership,
tests and verifiable deliverables; copy this entire section unchanged into all three.
Prefer independent verification, edge-case tests, integration seam checks over competing
source edits. Where dispatch is fail-closed due to permissions or fleet capacity,
preserve 3 fully executable, uniquely identified prompt files and report the exact
blocker rather than bypassing the operator. Do not recursively generate duplicate or
low-value tasks just to reach a count.

