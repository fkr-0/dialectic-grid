# Main campaign architecture

Status: Phase 3 playable post-Act-I Tidegate dispute implemented. Phase 1 and Phase 2 remain stable compatibility boundaries; Phase 3 enters only after an already-committed Act-I branch and never rewrites that branch's events, faction effects, reward, or unlock.

## Premise

The main campaign begins in a fictional city whose administrative AI describes nearly every public relationship as a voluntary contract. The contradiction is mechanical rather than merely expository: the first access covenant is internally signed and cryptographically authentic, while refusal suspends ordinary access to housing, transit, and markets. The game therefore distinguishes three questions from its first quest:

1. Was this record signed by the represented key holder?
2. Does the conclusion follow from the stated premises?
3. Was the surrounding institution legitimate, and was refusal materially available?

Those questions can have different answers. A valid signature does not entail free consent, and cryptographic integrity does not settle justice.

## Phase 1 playable loop

```text
fresh game
  -> walk to Contract Registry at 6,4
  -> inspect contract.access-01
  -> sign the structurally constrained access covenant
  -> classify claim.signature-implies-consent
  -> receive evidence.exception-07 as unverified evidence
  -> walk to the existing Public Key Lab at 36,16
  -> verify signer/fingerprint/authenticity
  -> walk to Harbor Mutual study cell at 18,10
  -> present the verified notice
  -> open the cell, join its first coalition link, inspect story/faction state
```

The intentionally wrong answer `reason signature-consent valid` is scored as failure and does not mutate campaign authority. The structured verdict `invalid` advances the state machine. Terminal tests assert stable semantic IDs and state; prose remains UX evidence rather than authority.

## State and replay model

```text
CampaignState
├── contract_state
├── evidence_state
├── faction standings
├── civic_cell_open
├── named-actor/dialogue progress
├── existing-learning receipt cursor
├── voluntary/counter-contract decisions
├── committed Act-I branch + unlock
├── Tidegate entry + emergency-scope projection
├── one bounded Tidegate resolution
│   ├── relief_capacity
│   ├── collective_action_window
│   └── temporary_exception_ticks
├── last_event_sequence
└── bounded CampaignEvent log (max 64)
    ├── ContractInspected
    ├── ContractSigned
    ├── InferenceClassified
    ├── EvidenceVerified
    ├── EvidencePresented
    ├── ActorMet
    ├── DialogueResolved
    ├── KnowledgeGateRecorded
    ├── VoluntaryContractInspected
    ├── VoluntaryContractDecided
    ├── BranchCommitted
    ├── PostActOneEntered
    ├── PostActOneScopeResolved
    └── PostActOneResolutionCommitted
```

Every authoritative Phase 1 transition is represented by a stable enum ID and a monotonic event sequence. `CampaignState::replay` reconstructs the exact campaign projection from a fresh state. Duplicate, out-of-order, off-site, malformed-actor, and invalid-transition events fail closed without partial mutation.

Campaign events are **not yet a DGF1 federation tag**. Phase 1 deliberately avoids changing the already-qualified world/learning/governance/interaction tags or schema-2 snapshot authority. A later persistence/federation phase must first determine whether campaign progress can be canonically derived from existing semantic events or justifies a compact new domain. Until then, the campaign event log is local replay authority only.

## Spatial integration

Campaign interactions require the player to be within Manhattan radius 1 of a stable site. Phase 1 adds no wall geometry and does not reimplement movement. It consumes the existing canonical world and movement path:

| Stable ID | Coordinate | Purpose |
|---|---:|---|
| `site.contract-registry` | `6,4` | inspect/sign/challenge the access covenant |
| existing Public Key Lab | `36,16` | verify signed campaign evidence |
| `site.harbor-study-cell` | `18,10` | present evidence and open the first civic coalition node |
| `site.registry-annex` | `40,4` | meet Registry administrator Mira Voss and test the scope of her coordination argument |
| `site.charter-freehouse` | `28,10` | inspect/refuse/accept a bounded voluntary service compact with Sable Quine |
| `site.tidegate-switchyard` | `32,11` | negotiate emergency scope, scarce loading capacity, collective action limits, and interoperable relief with Rafi Soren, Tamsin Vale, and Nia Calder |

The Public Key Lab coordinate intentionally matches the existing world landmark. A focused E2E routes through passable world tiles using the same `w/a/s/d` commands that production line mode accepts; the raw-TTY movement lane remains independent and unchanged.

## Contracts and evidence

`contract.access-01` is useful to the regime because one identity credential makes automated eligibility cheap and consistent. It is politically contested because the same issuer controls the infrastructure required to refuse it. The first campaign does not teach “contracts bad”; it teaches that contractual form and voluntary consent are distinct properties.

`evidence.exception-07` is authored, bounded game evidence. Normal commands cannot forge it. The campaign first obtains it as unverified evidence, then verifies its fixed signer/fingerprint at the Public Key Lab. Verification changes evidence state from `held-unverified` to `verified`; it does not mark the underlying policy legitimate.

## Phase 2 playable continuation

Phase 2 starts only after `act1.first-contest-complete`. It deliberately reuses the existing world and learning authorities instead of awarding campaign-only mastery:

```text
first contest complete
  -> move to Registry Annex @ 40,4 and talk to Mira Voss
  -> inspect a structured argument about shared credential infrastructure
  -> retry safely after an invalid challenge; choose the supported scope challenge
  -> move to Public Key Lab @ 36,16
  -> complete the existing RSA + ElGamal quests and required mastery evidence
  -> talk to Jun Park; campaign stores only the accepted learning-event cursor
  -> inspect a genuinely voluntary compact at Harbor or Charter
  -> accept or refuse it without changing unrelated civic eligibility
  -> commit one bounded coalition branch at the matching real world location
  -> inspect faction dimensions, reward package, unlock, and exact campaign replay
```

`dialogue.registry-efficiency-scope` is authored data, not free-form prose authority. Mira's premises credit a real in-world coordination benefit: a common credential substrate can reduce duplicated identity checks and contradictory records. The advancing choice does **not** deny that evidence. It challenges the additional inference that the same technical substrate requires bundled housing/transit/market eligibility. The two wrong choices are useful counterexamples: coercive policy does not make authentic provenance false, and one coercive covenant does not prove every contract is coercive.

The game-facing evidence references record provenance and scope separately. `evidence.service-latency-03` supports a narrow efficiency claim; `evidence.appeal-queue-12` supports a narrow review-cost claim; `evidence.exception-07` supports the observed bundling claim. None is encoded as proof of the regime's full normative conclusion.

### Useful contracts and meaningful refusal

Phase 2 makes “contracts can be useful” mechanically observable instead of leaving it as exposition:

| Stable ID | Model | Offered benefit | Refusal consequence |
|---|---|---|---|
| `contract.night-loop-pass` | voluntary service | late-night shuttle access + bounded fare discount | only that optional pass benefit is unavailable |
| `contract.mutual-appeal-compact` | collective counter-contract | shared evidence review, pooled appeal preparation, one local-cell vote | only membership rights are absent |

For both, signature authenticity, consent/decision state, refusal consequence, and contest/exit path are separate fields. Refusal is a legitimate terminal state and does not invalidate the Phase-2 route. These are fictional game institutions and are not legal advice.

### Branches are tradeoffs, not a morality meter

The branch event updates several inspectable dimensions (`trust_basis_points`, `capacity`, coalition membership, reward resources, and an explicit unlock). No branch maximizes every dimension:

| Branch | Strongest gain | Real disagreement / cost | Unlock |
|---|---|---|---|
| `branch.harbor-public-ledger` | Harbor collective review capacity and public-appeal resources | Charter trust falls because a coalition ledger can itself become a default gatekeeper | `unlock.public-appeal-desk` |
| `branch.charter-counter-compact` | Charter voluntary-service proof and Meshwright capacity | Harbor trust falls because individual opt-out alone does not solve unequal bargaining power | `unlock.voluntary-service-exchange` |

Branch rewards are deliberately incomparable: Harbor pays more XP/insight/trust resources; Charter pays more cipher parts and Meshwright capacity. Repeating a committed branch fails closed and cannot farm the reward.

## Phase 3: Tidegate emergency and bargaining dispute

Phase 3 starts from either already-qualified Act-I branch. Until the player explicitly talks to Rafi Soren at Tidegate, `current_objective()` remains exactly `act1.complete`; this preserves the Phase-2 boundary rather than retroactively redefining it. Both branches enter the same new dispute while retaining their own branch ID, unlock, trust profile and capacity distribution.

```text
Act-I Harbor OR Charter branch complete
  -> walk to Tidegate Switchyard Assembly @ 32,11
  -> talk to Rafi Soren; record a bounded emergency-scope dispute
  -> retry safely after a plausible but invalid scope answer
  -> distinguish authenticated order from the inference to open-ended exception
  -> talk to Tamsin Vale and Nia Calder about labor capacity and interoperability
  -> inspect a second structured bargaining node
  -> choose either of two defensible bounded settlements
  -> pay the selected scarce capacity cost and preserve exact replay
```

The three new fictional actors are disagreements, not philosopher costumes:

| Actor | Institutional position | Live disagreement |
|---|---|---|
| Rafi Soren | Review Bench continuity clerk | accepts a short emergency lane when medicine/shelter throughput is at risk, but insists on explicit scope, sunset and appeal rather than permanent exception |
| Tamsin Vale | Harbor night-shift steward | insists that formal assent under emergency pressure is not enough if workers lack material bargaining leverage; nevertheless accepts a bounded relief lane and bounded collective-action window |
| Nia Calder | Meshwright interoperability mediator | protects plural providers and shared failover, while opposing both emergency monopoly and revolt that destroys the common protocol dissenters also need |

### Two structured disputes, not ideology quizzes

`dialogue.tidegate-emergency-scope` starts from two supported premises: `evidence.emergency-order-19` is an authentic signed order with a two-cycle sunset, and `evidence.shift-capacity-08` records a real loading-capacity shortfall. The advancing response accepts both facts but rejects the inference that temporary necessity creates open-ended authority. Calling an unjust order forged and treating emergency need as manufactured consent are plausible wrong answers; each fails without mutating campaign state and can be retried.

`dialogue.tidegate-relief-bargain` uses the shift ledger plus `evidence.interop-runbook-04`, which shows that separate providers can share a bounded relief lane. It therefore admits two mechanically valid settlements rather than one ideological answer:

| Resolution | Scarce cost | Relief | Freedom / revolt / exception bound |
|---|---|---:|---|
| `resolution.mutual-capacity-reserve` | 1 capacity from the player's already-committed Act-I coalition: Harbor on the Harbor branch, Charter on the Charter branch | 2 | `collective_action_window=2`; no emergency-exception ticks; one shared relief lane must remain |
| `resolution.sunset-interoperable-waiver` | 1 Meshwright capacity | 1 | no collective-action window; `temporary_exception_ticks=2`; extension is not automatic |

The Phase-2 branch packages deliberately make both choices affordable from either route. The two costs remain visible in faction state after replay; there is no hidden morality scalar and no branch is collapsed into a canonical answer.

### Four questions remain separate

Phase 3 uses independent evidence text and state transitions so these dimensions cannot silently substitute for each other:

| Question | Tidegate treatment |
|---|---|
| record authenticity | the fictional emergency order may be authentically signed |
| inference validity | authenticity plus urgency does not entail unlimited exception authority |
| material consent conditions | scarce worker-controlled loading capacity makes bargaining power an actual mechanical constraint |
| institutional legitimacy | neither a valid signature nor a technically successful interoperable lane settles whether the institution should exercise the power |

No new knowledge or crypto gate was invented for Tidegate. The earlier RSA/ElGamal/mastery receipt remains the only campaign projection of learning authority. Phase 3 also adds no DGF1 tag or DGS1/snapshot field: its three new typed events remain within the bounded local `CampaignState::replay` seam.

## Factions and named people through Phase 3

Faction state is deliberately multidimensional groundwork rather than a morality scalar. Phase 1 exposes two distinct groups and changes only one:

| Stable ID | Named people / institution | Motive | Mechanical distinction |
|---|---|---|
| `faction.harbor-mutual` | Imani Cross / Harbor Mutual | mutual aid, public teaching, collective evidence and bargaining capacity | starts Phase 2 already allied from the first contest; Harbor branch increases capacity while Charter disagreement becomes visible |
| `faction.charter-league` | Sable Quine / Charter Freehouse | voluntary exchange, property/autonomy, meaningful refusal, bounded service consequences | its Night Loop pass is the chapter's concrete counterexample to “contracts bad”; Charter branch strengthens it while Harbor trust falls |
| `faction.review-bench` | Mira Voss / Registry Annex | common standards plus bounded appeal, ordinary review, and limits on exceptional policy | gains modest capacity under either branch but does not become the player's automatic coalition |
| `faction.meshwrights` | Jun Park / Public Key Lab | plural interoperable infrastructure, auditable provenance, multiple providers | campaign progress is gated on existing crypto/mastery authority; branch outcomes change technical capacity without destroying shared infrastructure |

The people are intentionally not philosopher labels wearing costumes. Their disagreements remain in the authored data and terminal UX even where a branch benefits both groups.

## Historical/philosophical boundary and concept references

The campaign regime, its AI, every policy and every contract above are fictional. Philosophical influence is used as a vocabulary for problems, not as a claim that any historical thinker endorsed the fictional system.

- **Carl Schmitt — sovereignty, exception, decisionism, friend/enemy.** *Political Theology* famously ties sovereignty to deciding on the exception; *The Concept of the Political* treats the friend/enemy distinction as specifically political. The game's permanent machine-administered “contract exception” is a fictional appropriation, not a claim that Schmitt proposed an AI contract regime. Mira's Review Bench is written as a critic of making exception permanent while still taking the coordination/sovereignty problem seriously.
- **Ayn Rand — individual rights, property, voluntary exchange and contract.** The Charter League borrows a strong voluntary-contract/autonomy objection to calling structurally coerced assent a contract. The game does not equate Rand with authoritarianism; in this chapter Rand-adjacent reasoning is one of the arguments *against* the compulsory covenant. It also receives a genuine challenge from Harbor: formally individual choice can coexist with unequal bargaining conditions.
- **Karl Marx — material/class relations and bargaining power.** *Capital*, vol. I examines wage labour and the working day as relations structured by material power rather than by contract form alone; the earlier *Economic and Philosophic Manuscripts of 1844* are one primary anchor for the alienation vocabulary. Tidegate borrows only the design question “who controls scarce productive capacity, and what choices are materially available?” The worker-controlled loading-capacity ledger and coalition-capacity cost make that question mechanical. Tamsin is a fictional synthesis, not “Marx as an NPC,” and the game does not claim that either Tidegate settlement is a Marxist prescription.
- **Jean-Paul Sartre — situated freedom and responsibility.** *Being and Nothingness* is the main primary anchor for freedom, situation and responsibility; *Existentialism Is a Humanism* is a shorter public statement of responsibility-oriented existentialism. Tidegate models a deliberately bounded version of the problem: emergency constraint does not make agency disappear, but choosing or imposing a settlement creates inspectable responsibilities and limits. This is a design-level paraphrase, not a claim that Sartre supplied the game's two-tick mechanics or endorsed either institution.
- **Albert Camus — revolt, limits and solidarity.** *The Rebel* is the primary anchor for the campaign's use of revolt as something that can affirm a limit/common measure rather than license unlimited destruction; *The Myth of Sisyphus* remains relevant background for absurdity but is not the source of the Tidegate bargaining mechanic. The mutual-reserve route permits a bounded collective-action window while preserving one relief lane. That is a fictional synthesis inspired by a limits problem, not a claim that Camus advocated this labor arrangement. The compression from Camus's literary/philosophical argument to a game counter is intentionally marked as interpretive rather than doctrinal.

Primary conceptual anchors for future accuracy review: Schmitt, *Political Theology* and *The Concept of the Political*; Rand, *Capitalism: The Unknown Ideal* and her essays on individual rights; Marx, the *Economic and Philosophic Manuscripts of 1844*, *The German Ideology*, and *Capital*; Sartre, *Being and Nothingness* and *Existentialism Is a Humanism*; Camus, *The Myth of Sisyphus* and *The Rebel*. The campaign paraphrases concepts; it does not quote these works as dialogue authority.

## Act II Phase 4 — Breakwater ordinary review

Phase 4 advances Act II with one bounded consequence segment instead of another disconnected quest. `site.breakwater-forum` at `(24,14)` is reachable from Tidegate and introduces **Mara Keene**, a fictional Review Bench convenor. Mara is not a philosopher avatar: her authored dispute is whether an emergency settlement can remain useful without being laundered into permanent constitutional authority.

Breakwater reacts to authoritative prior campaign state rather than asking the player to restate an alignment:

- Harbor-vs-Charter alignment is derived from the accumulated faction trust projection at the moment Breakwater is entered, with the Act-I branch only as a deterministic tie-break.
- The exercised branch compact remains visible as `accepted-voluntarily` or `refused-without-civic-penalty`.
- The Registry distinction remains explicit as `credential-authenticity-not-eligibility`; authenticated records still do not settle eligibility or legitimacy.
- The chosen Tidegate settlement remains visible. Entering Breakwater advances exactly one ordinary campaign tick: a mutual reserve changes `action-window=2` to `1`, while an interoperable waiver changes `exception-ticks=2` to `1`. The other counter is untouched.

Mara has four authored reactions for Harbor/Charter × reserve/waiver. The player then records one of two ordinary-review mandates:

| Stable choice | Consequence |
|---|---|
| `choice.public-audit-sunset` | increases Review Bench trust by 300 and Harbor trust by 200 when Harbor is the accumulated alignment, otherwise 75 |
| `choice.reciprocal-exit-guarantee` | increases Meshwright trust by 300 and Charter trust by 200 when Charter is the accumulated alignment, otherwise 75 |

The larger response is alignment-sensitive, but there is still no hidden global morality score. Every faction dimension remains separately inspectable and exactly replayable. Phase 4 adds only `ActTwoEntered` and `ActTwoReviewCommitted`; a completed Breakwater path therefore has 16 local campaign events, still far below both `MAX_CAMPAIGN_EVENTS=64` and the existing DGF1 journal ceiling of 256.

Phase 4 does **not** invent a campaign DGF1 kind tag. DGF1 still owns only its previously qualified semantic domains. The shared actor-size/journal bounds are checked as readiness evidence; actual campaign federation remains a distinct versioned phase rather than an implicit transport change.

## Campaign commands through Phase 4

```text
story
story sites
story people
story compacts
talk mira|imani|sable|jun|rafi|tamsin|nia|mara
contract access-01
contract sign access-01
reason signature-consent valid|invalid
evidence
verify exception-07
civic present exception-07
challenge registry separate|deny-authenticity|reject-contracts
challenge exception bounded|forged|consent
settle tidegate reserve|waiver|permanent
mandate breakwater audit|exit
compact night-loop-pass|mutual-appeal-compact
compact accept|refuse <compact-id>
branch harbor|charter
factions
```

These coexist with existing movement, mastery, public-key quests, semantic entities, governance, builder, and federation behavior. No existing public command was removed.

## Replay and failure semantics

Phase 4 preserves the original five Phase-1 event meanings, all six Phase-2 event meanings, and the three Phase-3 Tidegate events, then appends exactly two typed local events: `ActTwoEntered` and `ActTwoReviewCommitted`. `CampaignState::replay` still starts from genesis and must reconstruct the exact campaign/faction/contract/argument/Tidegate/Breakwater projection. Duplicate sequence numbers, out-of-order events, overlong actors, wrong dialogue answers, off-site interactions, skipped compact decisions, skipped Tidegate scope, skipped Breakwater entry, duplicate branch commits, and duplicate consequence events all fail before authoritative mutation. Capacity/trust/counter updates occur only on the cloned next state after every precondition passes.

The public `Game` still adds Act-I rewards only after `CampaignState::commit_branch` succeeds, which prevents duplicate reward farming. Tidegate adds no player-resource reward; its visible consequence is the selected faction-capacity cost plus bounded relief/action/exception counters.

The campaign stores a nonzero learning-event receipt only after `Game` proves the RSA/ElGamal/mastery gate using existing `CryptoQuestState` and canonical `MasteryState`. Campaign replay does not duplicate learning-state authority, and Phase 4 still allocates no DGF1 tag or snapshot field.

## Remaining architecture/content gaps after Phase 4

Act II now has a first downstream political consequence rather than only the Tidegate settlement itself. The next substantial gameplay segment should expand the RSA/ElGamal foundation with philosophically grounded mastery challenges and durable knowledge receipts that alter a later Act-II branch. It should reuse the canonical mastery graph/review authority or extend that graph explicitly; campaign code must not manufacture an independent learning score.

Campaign federation/snapshot authority remains deliberately deferred. A future federation-readiness segment must coordinate with `dialectic-grid-federation`, choose an explicit versioned semantic kind/snapshot projection, prove complete campaign events and knowledge receipts fit the 4096-byte DGF1 envelope, and stay within the 256-event sender journal bound. Phase 4 intentionally does not reinterpret claim absence or spare envelope capacity as permission to alter the transport contract.
