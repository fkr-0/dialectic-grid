# Verify real streaming byte ceilings

OCP follow-up identity: DG07-FU-STREAM-WIRE-20261120-A
Parent: DIALECTIC-GRID-07-FOLLOWUP-STREAM-BUDGET-20261120-45981D

## Goal
Independently falsify the 256KiB wire-byte limit using fake fetch streaming responses, UTF-8 astral sequences, Content-Length mismatches and chunk boundaries. Read source at branch agent/dg-040-web-analysis, no source edits.

## Scope
- Repo dialectic-grid at baseline 25b4265; compare agent/dg-040-web-analysis at 7f07e44.
- HOST ONLY, isolated worktree, original repo and implementation strictly READ ONLY.
- No live provider, device, shared main edits, git push/tag, CI, release, deploy, destructive cleanup or legacy next.md.
- Keep ownership limited to docs/release-review/07-fu-wire-byte-stream.md and independent test evidence.

## Acceptance
- Node fake-fetch cases: 262144/262145 bytes, multi-chunk stream, declared long/actual short, declared short/actual long; confirm no network calls.
- Record exact commands, pass/fail outcomes, file/line references, and smallest suggested correction.
- Checkpoint with task's exact dispatched OCP ID and evidence; report any overlap with existing follow-ups before further delegation.

## Deliver
- docs/release-review/07-fu-wire-byte-stream.md in an isolated branch/worktree; no implementation patch.
- If report writing is blocked, provide a reviewable patch and exact blocker.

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

