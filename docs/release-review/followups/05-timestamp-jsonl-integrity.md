# JSONL hash integrity and portability seam — DG05-FU-TIMESTAMP-C2-JSONL-INTEGRITY-20261120-C

Parent: [05-timestamp-seam.md](05-timestamp-seam.md) / [05-export-budget.md](05-export-budget.md). Canonical OCP task: `DIALECTIC-GRID-DG05-C2-JSONL-INTEGRITY-20261120-20261120-0C279A`. Host-only, no production edits. Pinned HEAD `25b4265de3afcd0847f22a4fe389b73e6662857a`; installed Node `v26.13.1`. Existing unrelated untracked files preserved.

## Source boundary

- `web/core.mjs:68-84`: SHA-256 preimage is ordered `JSON.stringify({sequence,timestamp,author,description,change,previousHash})`, encoded with `TextEncoder` to UTF-8, with lowercase hexadecimal digest. Timestamp remains the literal original string, including a textual offset.
- `web/core.mjs:124-169`: `AuditTrail.fromRecords` verifies field set, sequence, timestamp parse, previous hash and hash; `jsonl()` first verifies, then emits each complete record using `JSON.stringify(record)` and a final LF. JSONL itself has **no standalone importer**; verification of parsed lines uses `AuditTrail.fromRecords(lines)`.
- `web/core.mjs:185-199,236-275,319-347`: `GridWorkspace.importDocument` checks audit, declared chain tip, and replay of grid state; `exportDocument` and `exportJson` include grid and chain tip; `exportAuditJsonl` exports audit records only. JSONL cannot independently assert the current grid matches its replay because it carries neither grid snapshot nor external trusted anchor.
- `Date.parse` acceptance is a portability seam independent of SHA-256 correctness; successful Node verification does not establish browser-engine portability.

## Reproducible host fixture

Run in repository root, without network and without writing files:

```sh
git rev-parse HEAD
git status --short
node --version
node --test tests/web_core.mjs
node --input-type=module -e 'import{GridWorkspace,AuditTrail}from"./web/core.mjs";import{createHash}from"node:crypto";const z="2026-11-20T12:34:56.789Z",o="2026-11-20T13:34:56.789+01:00";const w=await GridWorkspace.create({title:"JSONL seam",rows:1,columns:1,author:"audit",timestamp:z});await w.editCell(0,{thesis:"literal timestamp",antithesis:"",synthesis:""},{author:"audit",timestamp:o});const d=await w.exportDocument(),r=(await w.exportAuditJsonl()).trimEnd().split("\\n").map(JSON.parse);const pre=x=>JSON.stringify({sequence:x.sequence,timestamp:x.timestamp,author:x.author,description:x.description,change:x.change,previousHash:x.previousHash});const hash=x=>createHash("sha256").update(new TextEncoder().encode(pre(x))).digest("hex");async function test(label,records,tip=d.chainTip){let a,b;try{a=(await AuditTrail.fromRecords(records)).chainTip}catch(e){a="REJECT: "+e.message}try{b=(await GridWorkspace.importDocument({...d,provenance:records,chainTip:tip})).chainTip}catch(e){b="REJECT: "+e.message}console.log(JSON.stringify({label,a,b}))}console.log(JSON.stringify({equal:JSON.stringify(r)===JSON.stringify(d.provenance),hashes:r.map(x=>x.hash),recomputed:r.map(hash),preimages:r.map(pre)}));await test("original",r);let x=structuredClone(r);x[1].timestamp=z;await test("timestamp_raw",x);x[1].hash=hash(x[1]);await test("timestamp_rehashed",x);await test("timestamp_rehashed_tip",x,x[1].hash);x=structuredClone(r);x[1].change.after.thesis="forged";x[1].hash=hash(x[1]);await test("content_rehashed_tip",x,x[1].hash);x=structuredClone(r);x[0].timestamp=o;x[0].hash=hash(x[0]);x[1].previousHash=x[0].hash;x[1].hash=hash(x[1]);await test("chain_rehashed",x);await test("chain_rehashed_tip",x,x[1].hash)'
```

Observed `HEAD=25b4265de3afcd0847f22a4fe389b73e6662857a`, `Node=v26.13.1`, `node --test tests/web_core.mjs`: **24 passed, 0 failed**, duration 161.677529 ms (single run, not performance baseline). `git status --short` listed pre-existing/unrelated `?? agent-prompts/`, `?? bridge.yml`, `?? docs/release-review/`, `?? docs/reviews/`, `?? prompts/`.

## Exact hash and preimage evidence

Fixture contains creation and one edit. JSONL parsed records exactly equal the document's `provenance` array by JSON serialization. Independent Node `createHash` digests match both record hashes:

| Sequence | Literal timestamp | Previous hash | SHA-256 |
| --- | --- | --- | --- |
| 1 | `2026-11-20T12:34:56.789Z` | 64 zeroes | `a83bd7c835324617b524f840b2a6355fe5d851d3634f859183649af6a66dca43` |
| 2 | `2026-11-20T13:34:56.789+01:00` | `a83bd7c835324617b524f840b2a6355fe5d851d3634f859183649af6a66dca43` | `08934faa3cb8dd9b3270e03bd7cd9e26c5a68811da2258f5bd52a974cdc9ae9f` |

The full literal preimages are printed by the reproduction command. Relevant second preimage, verbatim (the offset is not normalized):

```json
{"sequence":2,"timestamp":"2026-11-20T13:34:56.789+01:00","author":"audit","description":"edit cell 1,1","change":{"kind":"edit-cell","index":0,"before":{"thesis":"","antithesis":"","synthesis":""},"after":{"thesis":"literal timestamp","antithesis":"","synthesis":""},"baseRevision":0,"revision":1},"previousHash":"a83bd7c835324617b524f840b2a6355fe5d851d3634f859183649af6a66dca43"}
```

## Tamper classification (observed)

| Mutated records | `AuditTrail.fromRecords` | `GridWorkspace.importDocument` |
| --- | --- | --- |
| Original | accepts, tip `08934faa…` | accepts / replay |
| Change record 2 timestamp to canonical UTC, retain hash | rejects: `audit record 2 hash mismatch` | same rejection |
| Change record 2 timestamp and recompute only its hash | accepts, tip `996681e5d57bf4bdf5b1996d5de700c78e0daac94882df13c31095e3c201ecfe` | rejects: `document chain tip does not match immutable provenance` |
| Also update document chain tip | accepts | accepts; replay state unchanged |
| Change record 2 `change.after.thesis` to `forged`; rehash and update tip | accepts, tip `b2a60d7df90769a18a787c2815fea0db257eb41172ec607878ce9bdbca405eed` | rejects: `document state does not match immutable provenance replay` |
| Change record 1 timestamp; rehash record 1 and successor previousHash/hash; retain original document tip | accepts, tip `2049f545a42e214218c1c24d232fff19998885c55b1c5ba49fe8e485158557d2` | rejects tip mismatch |
| Same full-chain rewrite, update document tip | accepts | accepts / replay |

**Security boundary:** A bare SHA-256 chain is tamper-evident only relative to a previously trusted tip or authenticated digest/signature. An adversary controlling every serialized field can rehash entire history and update the declared tip; import acceptance then proves internal consistency, not external authenticity. Exported `exportedAt` is not part of the audit hash and may change without affecting provenance. Rehashing a semantically changed history while consistently changing the document grid would likewise evade *internal* consistency checks absent external trust; not exercised in this bounded fixture.

## Alternate-runtime uncertainty

Only Node v26.13.1 was tested; browser Chromium/Firefox/WebKit, other JS engines and non-JS serializers were **not** executed. `Date.parse` legacy interpretations (especially zone-less, noncanonical, impossible dates) can diverge across engines and local timezones. Hashes also depend on field order, nested `change` property order, UTF-16 string semantics and JSON escape behavior. Exact JavaScript-style canonical preimage and UTF-8 byte equivalence must be tested before claiming portability; do not normalize old timestamps or rewrite historical records on import. The companion C2-A owner covers timezone parse acceptance and C2-B covers new-write atomicity, neither duplicated here.

## Three distinct executable follow-up prompts (dispatch blocked by ownership)

The special campaign rule requests three actual ChatGPT ABC OCP dispatches. The repository authorization permits writing **only this report**; creating three separate prompt files would violate that boundary. The exposed typed OCP catalog can list/search but has no prompt-create operation; a search `q=DG05-C2-JSONL` returned zero prompts. Therefore no dispatch is claimed. The following are fully specified prompt bodies to materialize as three separately named prompt files *only after explicit scope expansion*. Each must inherit the exact recursive delegation contract appended below.

### Prompt 1: `DG05-JSONL-C3-EXTERNAL-ANCHOR-20261120-A`

Owner: independent verifier. Host only; original repository read-only. Artifact after authorization: `docs/release-review/followups/05-jsonl-external-anchor.md`. Demonstrate independently by explicit node command that (a) complete chain rewrite plus document/grid rewrite imports successfully, (b) comparison against independently retained original SHA-256 tip rejects, and (c) detached signature or signed checkpoint is a proposal, not existing behavior. Preserve original and forged chain-tip digests and print exact commands/output; do not edit production. Completion: clear security boundary, test matrix, follow-up implementation proposal, checkpoint under exact OCP identity. Do not duplicate C2-A/B.

### Prompt 2: `DG05-JSONL-C3-PREIMAGE-ORDER-20261120-B`

Owner: independent serialization verifier. Host only; original repository read-only. Artifact after authorization: `docs/release-review/followups/05-jsonl-preimage-order.md`. Test nested `change` key-order changes, record top-level key reordering, LF/CRLF JSONL transport changes, JSON whitespace, escaped Unicode, and hash reproduction. Distinguish syntactic JSONL framing from semantic canonical preimage; independently compute SHA-256 over explicit UTF-8. Include exact bounded commands and hash evidence, uncertainty and follow-ups; no production edits. Completion: matrix of accepted/rejected by `AuditTrail.fromRecords` and `GridWorkspace.importDocument` and exact OCP checkpoint.

### Prompt 3: `DG05-JSONL-C3-CROSS-ENGINE-20261120-C`

Owner: compatibility verifier. Host only; original repository read-only. Artifact after authorization: `docs/release-review/followups/05-jsonl-cross-engine.md`. Inventory already-installed local JS engines/browser automation without network, verify identical JSON preimage bytes and SHA-256 across available engines for offset, zone-less, impossible leap, escaped/surrogate text fixtures. Separate `Date.parse` acceptance from digest parity, use graceful unavailable-engine classifications, do not install packages. Include exact engine versions, commands, outputs, actionable followups and exact OCP checkpoint. Do not duplicate C2-A timezone-only matrix.

### Mandatory recursive delegation contract — append verbatim to each child prompt

MANDATORY RECURSIVE DELEGATION CONTRACT (propagate verbatim in every child) Read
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

## Actionable next steps

1. Obtain explicit expansion allowing three uniquely owned prompt-file paths and three child report paths, then register them through the canonical operator and dispatch subject to capacity; no implicit scope expansion.
2. Add detached external anchor/signature and legacy-vs-strict new-write timestamp policy only under separate implementation authorization.
3. Add portable preimage golden vectors across JS engines and serializers, with byte-exact hash checks.
4. Retain import compatibility with existing literal timestamps and v2 historical hashes until a versioned migration is approved.

No network, production edit, CI, push, merge, deploy, or device operation performed.
