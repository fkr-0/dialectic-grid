# Falsify status accessor side effects and ordering

## Identity
DG07-STATUS-ACCESS-ORDER-20261120-613ECD-B
Parent: DIALECTIC-GRID-20261120-DG07-ERROR-STATUS-SHAPE-20261120-613ECD

## Goal
Independently verify getter evaluation count and ordering for ok, status, text with side-effecting getters, revocable proxies and status mutation during async text(). Avoid existing general accessor failure lane by focusing specifically on time-of-check/time-of-use mutation and read-once status snapshot.

## Context
- Repo dialectic-grid; baseline 25b4265de3afcd0847f22a4fe389b73e6662857a, compare agent/dg-040-web-analysis 7f07e440acdb1cd5dc9b975ec1f69b23424e27e5.
- Existing evidence: docs/release-review/07-fu-status-shape.md and tests/07_fu_status_shape.test.mjs on agent/dg07-status-shape-613ecd.
- Compare current error branch on 7f07e44 and baseline, record exact accessor order/counters and propose single-read status semantics.

## Scope
- HOST ONLY in a new isolated managed worktree. Original and implementation sources read-only. No endpoints, firmware/device, network requests, production edits, push, CI, deployment, cleanup, or next.md.
- Own only tests/07_fu_status_access_order.test.mjs and docs/release-review/07-fu-status-access-order.md.
- Before work inspect OCP task catalog for matching active follow-up and reuse; respect adjacent byte budget, Unicode, timeout, UI sink, and accessor failure task ownership.

## Acceptance
- At least five independent deterministic fake-fetch test cases; exact observed outcomes with fetch/text/accessor counts.
- Source line citations for web/analysis.mjs and relevant web/app.mjs if used.
- Run node --test tests/07_fu_status_shape.test.mjs (where available), node --test tests/web_core.mjs and own node --test command; report exact pass/fail and test counts.
- Document negative controls, minimal proposed contract, overlap assessment, limitations.
- Review test files and results (not only prose); finish with task-exact agent_checkpoint and OCP-RECEIPT.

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
boundaries above. Use operator skill yourself even if workers are not needed, for
task/checkpoint evidence.

SPECIAL CAMPAIGN RULE: Dispatch AT LEAST THREE actual distinct follow-up ChatGPT ABC
operator OCP prompts based on your own investigation, with precise narrower ownership,
tests and verifiable deliverables; copy this entire section unchanged into all three.
Prefer independent verification, edge-case tests, integration seam checks over competing
source edits. Where dispatch is fail-closed due to permissions or fleet capacity,
preserve 3 fully executable, uniquely identified prompt files and report the exact
blocker rather than bypassing the operator. Do not recursively generate duplicate or
low-value tasks just to reach a count.
