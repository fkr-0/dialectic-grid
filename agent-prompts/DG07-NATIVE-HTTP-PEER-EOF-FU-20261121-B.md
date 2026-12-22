# DG07-NATIVE-HTTP-PEER-EOF-FU-20261121-B

@projmgrauth
Set repo: dialectic-grid

## Canonical operator-control-plane follow-up
Unique OCP task identity: DG07-NATIVE-HTTP-PEER-EOF-FU-20261121-B
Suggested catalog prompt ID: dialectic-grid-dg07-native-http-peer-eof-fu-20261121-b
Parent: DIALECTIC-GRID-NATIVE-STREAM-20261120-A58BBE
Priority: 80

## Exclusive ownership
Verify native Node fetch behavior when the peer ends a response incorrectly, not when the client aborts it. This is a protocol EOF/framing classification lane; do not re-test the generic AbortSignal deadline or native ReadableStream.cancel path already covered by adjacent tasks.

Create only:
- tests/07-fu-native-http-peer-eof.mjs
- docs/release-review/07-fu-native-http-peer-eof.md

## Investigation and acceptance
- Use a bounded loopback HTTP fixture for Content-Length underflow, premature peer close, chunked EOF, and a valid zero-length response.
- Compare peer-originated truncation with explicit client AbortController cancellation using the same Node runtime.
- Record request/response finish/close events, body-reader settlement, exact error names/messages as observed, and monotonic timings.
- Exercise the candidate provider wrapper only with local fixture data; never contact a configured or external provider.
- Determine whether the provider's timeout wrapper collapses peer EOF and abort into different or indistinguishable failure classes. Keep observed behavior separate from recommendations.
- Include at least 8 deterministic assertions, negative controls, Node version, SHA-256 for test/report, source line references and exact test exit.
- node --test tests/07-fu-native-http-peer-eof.mjs must exit 0 or produce an explicit falsifying failure report.
- No production source edits, no shared-file edits, no commit/push/tag, no external network, no browser/device/CI/deploy, no legacy next.md.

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
