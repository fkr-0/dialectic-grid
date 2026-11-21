# Lane 05 — seeded adversarial import/replay corpus

OCP: `DG05-FU-MALICIOUS-CORPUS-20261120-A2`
Baseline: `agent/dg-040-web-provenance` at `13476ff78fd4d12898786bc483bb8bec24acf7cf`
Environment: isolated detached worktree; original checkout untouched; read-only production/tests, sole report ownership this file.
Seed: `0xD605A2` (fixed fixture, deterministic mutation order); timestamps `2026-11-20T00:00:00.000Z`.
No network, merge, push, deployment or production edits.

## Method

Created 2×2 `GridWorkspace` with one edit, exported `web-v2` document, cloned each case and recomputed SHA-256 over the implementation's exact `JSON.stringify({sequence,timestamp,author,description,change,previousHash})` ordered payload. Each case recalculated `previousHash` from the preceding digest and updated `chainTip`. Consequently these are tests of **semantic replay after an attacker can recompute the entire hash chain**, not cryptographic collision attacks. A separate 1×1 fixture appended an audit-only no-op edit at revision 1, preserving final cell content.

## Observed results

| Mutation after rehash | Import | Finding |
| --- | --- | --- |
| Edit `before` differs from replay state | Reject | `before-state mismatch` |
| Edit revision jumps to 9 | Reject | `revision chain is invalid` |
| Edit cell index 4 in a 2×2 grid | Reject | `cell index is invalid` |
| Extra `after.extra` field | Reject | `cell fields are invalid` |
| Nonempty creation cell | Reject | creation requires empty cells |
| Creation revision 1 | Reject | creation requires revision zero |
| Unknown change kind `admin-reset` | Reject | unsupported kind |
| Final grid differs from replay | Reject | state mismatch |
| Extra top-level document field | Reject | exact document fields enforced |
| `exportedAt: "not-a-date"` | **Accept** | unvalidated advisory metadata |
| `exportedAt: {spoof:true}` | **Accept** | no type check |
| Rehashed altered description | **Accept** | hashes authenticate content consistency, not truthful narration |
| Rehashed altered author | **Accept** | author is unverified assertion, not authenticated principal |
| Appended rehashed no-op edit with revision 0→1 | **Accept** | imported audit permits semantic no-op despite local API suppressing it; revision inflation |
| Corrupted predecessor then **recomputed chain** | Accept | not a corruption test: rehash normalization overwrites predecessor |

The initial in-place transformation of an existing meaningful edit into a no-op **rejected** because the unchanged document grid no longer matched replay. A valid appended no-op plus matching revision **accepted**. This distinction matters.

### Fidelity caveats

- Exact SHA-256 and `JSON.stringify` property order were reproduced using Node's `node:crypto` `createHash`; no third-party library or random state.
- The `0xD605A2` seed is a corpus identifier, not a PRNG seed: cases were deliberately enumerated, and no coverage or exhaustive fuzzing claim is made.
- Rehashing every predecessor prevents testing broken predecessor links; independently mutate a predecessor **after** recomputing hashes for that negative assertion.
- A rehashed chain proves integrity relative to itself, not identity/authentication. Changed author/description are accepted by design unless a separate authenticated trust layer is introduced.
- `exportedAt` is not replayed or validated and is currently an informational, unsigned field. Tightening this grammar can affect historical imports.
- No-op audit acceptance appears a semantic parity gap between local mutation APIs and import replay, not a proven security escalation.

## Baseline regression

`node --test tests/web_*.mjs` → exit 0, **28/28 passed** (duration 2.43 s). The handcrafted seeded corpus was executed with `node --input-type=module -e` against `web/core.mjs`, without writing to production/test files.

## Three independent operator follow-ups (capacity-blocked)

The operator `chatgpt-ops status` returned `operator.admission.allowed=false`, reason `generation target reached`, `concurrent_window_cap=0`, `worker_round_cap=0` (with 37 running OCP tasks shown). These are **ready-to-dispatch prompt bodies**, not dispatch receipts. Exact task identities are reserved for future admission; no task/catalog creation or browser send is claimed. All three are distinct and have no overlapping write ownership.

### DG05-CORPUS-FU-REPLAY-NOOP-20261120-A2-01

**Title:** No-op replay audit semantics

**Canonical prompt (copy verbatim to the operator catalog; project `dialectic-grid`, priority 80):**

> OCP task: `DG05-CORPUS-FU-REPLAY-NOOP-20261120-A2-01`. Set repo: dialectic-grid. Base branch `agent/dg-040-web-provenance`, pinned `13476ff78fd4d12898786bc483bb8bec24acf7cf`. Read-only isolated verification; own docs/release-review/followups/05-replay-noop.md only. Prove or falsify rehashed no-op edit and same-dimension resize records, revision inflation, snapshot identity, legal local API parity; do not modify production/tests. Acceptance: Node reproducible seeds and classification; node --test tests/web_*.mjs result; exact branch SHA and report path. Respect concurrent workers and use isolated worktree. No network, merge, push, device or deployment. Checkpoint under this exact OCP ID with artifact and command evidence. Record any residual follow-ups; no duplicate OCP identity.
>
> MANDATORY RECURSIVE DELEGATION CONTRACT (propagate verbatim in every child) Read
> /home/user/code/chatgpt-tooling/packages/chatgpt-operator-skill/SKILL.md and
> /home/user/code/chatgpt-tooling/packages/chatgpt-fleet-skill/SKILL.md. Use canonical
> chatgpt-ops / ChatGPT ABC operator dispatch yourself, not improvised browser clicks or
> legacy queue files. When you identify a substantial independent operation field that
> cannot be exhaustively solved within your bounded job, dispatch 2-8 narrowly scoped
> child agents with explicit ownership, acceptance criteria, evidence and followup tasks.
> Prefer 2 initially, respect physical fleet capacity, queue rather than blind browser
> growth, avoid duplicate/ambiguous replay. Delegate when justified, not to create
> recursion for its own sake; leaf-sized work can be completed directly. YOU MUST COPY
> THIS ENTIRE RECURSIVE DELEGATION CONTRACT INTO EVERY CHILD PROMPT and require every
> child to propagate it unchanged to its children. Retain integration responsibility:
> worker receipt is not completion, inspect artifacts/tests, dispatch corrective followups
> and record durable checkpoints. No child may exceed the hardware safety boundaries
> above. Use operator skill yourself even if workers are not needed, for task/checkpoint
> evidence.
> 
> SPECIAL CAMPAIGN RULE: Dispatch AT LEAST THREE actual distinct follow-up ChatGPT ABC
> operator OCP prompts based on your own investigation, with precise narrower ownership,
> tests and verifiable deliverables; copy this entire section unchanged into all three.
> Prefer independent verification, edge-case tests, integration seam checks over competing
> source edits. Where dispatch is fail-closed due to permissions or fleet capacity,
> preserve 3 fully executable, uniquely identified prompt files and report the exact
> blocker rather than bypassing the operator. Do not recursively generate duplicate or
> low-value tasks just to reach a count.


### DG05-CORPUS-FU-EXPORT-META-20261120-A2-02

**Title:** Unsigned exportedAt grammar

**Canonical prompt (copy verbatim to the operator catalog; project `dialectic-grid`, priority 80):**

> OCP task: `DG05-CORPUS-FU-EXPORT-META-20261120-A2-02`. Set repo: dialectic-grid. Base branch `agent/dg-040-web-provenance`, pinned `13476ff78fd4d12898786bc483bb8bec24acf7cf`. Read-only isolated verification; own docs/release-review/followups/05-export-metadata.md only. Test exportedAt absent/null/object/invalid-date and inherited-prototype/object-path boundary; separate unsigned advisory metadata from replay integrity. Acceptance: Deterministic mutation matrix with exact outcomes; node --test tests/web_*.mjs; compatibility recommendation without production edits. Respect concurrent workers and use isolated worktree. No network, merge, push, device or deployment. Checkpoint under this exact OCP ID with artifact and command evidence. Record any residual follow-ups; no duplicate OCP identity.
>
> MANDATORY RECURSIVE DELEGATION CONTRACT (propagate verbatim in every child) Read
> /home/user/code/chatgpt-tooling/packages/chatgpt-operator-skill/SKILL.md and
> /home/user/code/chatgpt-tooling/packages/chatgpt-fleet-skill/SKILL.md. Use canonical
> chatgpt-ops / ChatGPT ABC operator dispatch yourself, not improvised browser clicks or
> legacy queue files. When you identify a substantial independent operation field that
> cannot be exhaustively solved within your bounded job, dispatch 2-8 narrowly scoped
> child agents with explicit ownership, acceptance criteria, evidence and followup tasks.
> Prefer 2 initially, respect physical fleet capacity, queue rather than blind browser
> growth, avoid duplicate/ambiguous replay. Delegate when justified, not to create
> recursion for its own sake; leaf-sized work can be completed directly. YOU MUST COPY
> THIS ENTIRE RECURSIVE DELEGATION CONTRACT INTO EVERY CHILD PROMPT and require every
> child to propagate it unchanged to its children. Retain integration responsibility:
> worker receipt is not completion, inspect artifacts/tests, dispatch corrective followups
> and record durable checkpoints. No child may exceed the hardware safety boundaries
> above. Use operator skill yourself even if workers are not needed, for task/checkpoint
> evidence.
> 
> SPECIAL CAMPAIGN RULE: Dispatch AT LEAST THREE actual distinct follow-up ChatGPT ABC
> operator OCP prompts based on your own investigation, with precise narrower ownership,
> tests and verifiable deliverables; copy this entire section unchanged into all three.
> Prefer independent verification, edge-case tests, integration seam checks over competing
> source edits. Where dispatch is fail-closed due to permissions or fleet capacity,
> preserve 3 fully executable, uniquely identified prompt files and report the exact
> blocker rather than bypassing the operator. Do not recursively generate duplicate or
> low-value tasks just to reach a count.


### DG05-CORPUS-FU-DIGEST-FIDELITY-20261120-A2-03

**Title:** Rehash and canonical payload fidelity

**Canonical prompt (copy verbatim to the operator catalog; project `dialectic-grid`, priority 80):**

> OCP task: `DG05-CORPUS-FU-DIGEST-FIDELITY-20261120-A2-03`. Set repo: dialectic-grid. Base branch `agent/dg-040-web-provenance`, pinned `13476ff78fd4d12898786bc483bb8bec24acf7cf`. Read-only isolated verification; own docs/release-review/followups/05-hash-fidelity.md only. Independently rehash wrong-before, revision skip, unknown fields, predecessor corruption (without normalizing the mutated predecessor), forged author/description, and reordered object keys. Distinguish hash-only from replay failures. Acceptance: Seeded corpus with strict negative/positive assertions; node --test tests/web_*.mjs; verifiable report and no production edits. Respect concurrent workers and use isolated worktree. No network, merge, push, device or deployment. Checkpoint under this exact OCP ID with artifact and command evidence. Record any residual follow-ups; no duplicate OCP identity.
>
> MANDATORY RECURSIVE DELEGATION CONTRACT (propagate verbatim in every child) Read
> /home/user/code/chatgpt-tooling/packages/chatgpt-operator-skill/SKILL.md and
> /home/user/code/chatgpt-tooling/packages/chatgpt-fleet-skill/SKILL.md. Use canonical
> chatgpt-ops / ChatGPT ABC operator dispatch yourself, not improvised browser clicks or
> legacy queue files. When you identify a substantial independent operation field that
> cannot be exhaustively solved within your bounded job, dispatch 2-8 narrowly scoped
> child agents with explicit ownership, acceptance criteria, evidence and followup tasks.
> Prefer 2 initially, respect physical fleet capacity, queue rather than blind browser
> growth, avoid duplicate/ambiguous replay. Delegate when justified, not to create
> recursion for its own sake; leaf-sized work can be completed directly. YOU MUST COPY
> THIS ENTIRE RECURSIVE DELEGATION CONTRACT INTO EVERY CHILD PROMPT and require every
> child to propagate it unchanged to its children. Retain integration responsibility:
> worker receipt is not completion, inspect artifacts/tests, dispatch corrective followups
> and record durable checkpoints. No child may exceed the hardware safety boundaries
> above. Use operator skill yourself even if workers are not needed, for task/checkpoint
> evidence.
> 
> SPECIAL CAMPAIGN RULE: Dispatch AT LEAST THREE actual distinct follow-up ChatGPT ABC
> operator OCP prompts based on your own investigation, with precise narrower ownership,
> tests and verifiable deliverables; copy this entire section unchanged into all three.
> Prefer independent verification, edge-case tests, integration seam checks over competing
> source edits. Where dispatch is fail-closed due to permissions or fleet capacity,
> preserve 3 fully executable, uniquely identified prompt files and report the exact
> blocker rather than bypassing the operator. Do not recursively generate duplicate or
> low-value tasks just to reach a count.



## Next action

When admission capacity is real and the prompts have been saved under their own exact IDs in operator-owned prompt files, admit/queue/dispatch through canonical `chatgpt-ops` and verify each receipt + subsequent OCP state. Never infer delivery from queue state. Do not copy these prompts into alternate queue files or modify another worker's paths.
