# Falsify retained governance audit tail consistency

## Canonical follow-up identity
DG-GOVAUTH-FU-20261120-DG-GOVERNANCE-TAIL-CONSISTENCY-ORACLE
Parent: DIALECTIC-GRID-20261120-DG-GOVERNANCE-SNAPSHOT-AUTHORITY-ORACLE-20261120-C65F75
Baseline: 25b4265; project dialectic-grid; preserve all other lanes.

## Goal and ownership
Own tests/integration_governance_tail_oracle.rs and docs/reviews/2026-11-20-governance-tail-oracle.md, isolated branch agent/dg-governance-tail-oracle-20261120. At 25b4265 inspect GovernanceState::from_federation_snapshot and DGS1. Test noncontiguous events, wrong proposal IDs/tallies, truncated tail preserving history baseline, and snapshot rejection atomicity. Existing sources and federation tests read-only. If private API prevents constructing a forged tail, give exact byte fixture and expected failure rather than source edit.

## Acceptance
- cargo test --test integration_governance_tail_oracle; cargo fmt --all -- --check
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

