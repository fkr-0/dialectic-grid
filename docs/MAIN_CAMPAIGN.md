# Main campaign architecture

Status: Act-II Phase 6 receipt-gated institutional branch implemented. Phases 1–5 remain stable compatibility boundaries; Phase 6 consumes the canonical institutional-reasoning receipt at the existing Registry Annex without rewriting earlier campaign, learning/mastery, faction, reward, federation, snapshot, or capability authority.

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
├── Breakwater entry + ordinary-review mandate
├── optional Act-II institutional knowledge receipt
│   ├── stable receipt ID
│   ├── authoritative learning-event cursor
│   └── stable mastery capability ID
├── optional receipt-gated institutional branch
│   ├── stable institutional choice ID
│   ├── bounded appeal scope
│   ├── voluntary-exit guarantee
│   └── bounded emergency-authority ticks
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
    ├── PostActOneResolutionCommitted
    ├── ActTwoEntered
    ├── ActTwoReviewCommitted
    ├── ActTwoKnowledgeReceiptRecorded
    └── ActTwoInstitutionalDecisionCommitted
```

Every authoritative Phase 1 transition is represented by a stable enum ID and a monotonic event sequence. `CampaignState::replay` reconstructs campaign-only history through the preserved Phase-4 boundary; Phase-5 histories that contain an external-learning receipt require `CampaignState::replay_with_learning`, which verifies the receipt against canonical learning/mastery authority instead of trusting campaign bytes alone. Duplicate, out-of-order, off-site, malformed-actor, invalid-transition, and mismatched-provenance events fail closed without partial mutation.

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

## Act II Phase 5 — institutional reasoning mastery + knowledge receipt

Phase 5 adds no site, faction settlement, campaign-local quiz score, or campaign DGF1 kind. After Breakwater ordinary review, the existing Public Key Lab unlocks `quest institutional`. The challenge remains inside the canonical learning pipeline: `CryptoQuestState` produces normal `LearningEvent`s, `ReviewSchedule` keeps retry/review authority, and the canonical `MasteryState` derives capability evidence from those events.

The four-stage challenge uses philosophical traditions as conceptual tensions rather than historical endorsements or costume NPCs:

| Stage | Required reasoning distinction | Conceptual tension |
|---|---|---|
| authenticated record vs entitlement | provenance/identity binding does not itself prove institutional legitimacy or eligibility | Schmitt helps frame the problem of decision/authority without making a signature a normative entitlement |
| formal assent vs materially uncoerced consent | signed assent, voluntariness, material bargaining conditions, and meaningful refusal/exit remain separate questions | Marx foregrounds material power; Rand foregrounds voluntary exchange; the scoring authority requires the distinction, not a philosopher name |
| emergency necessity vs permanent authority | real necessity may justify a bounded temporary measure without establishing unlimited permanent power | Schmitt's exception problem is treated as diagnosis rather than endorsement; Camus supplies a contrasting emphasis on limits/common measure |
| situated responsibility under constraint | constraint does not disappear, yet situated agency still bears responsibility and can incur limits/solidarity obligations | Sartre's situated freedom and Camus's solidarity/limits are used as tensions, not as fictional policy prescriptions |

Answers are concept-group scored. Partial answers receive partial credit and remain retryable under the same confidence/mastery/review mechanics as the existing RSA/ElGamal sequence. Merely naming `Schmitt Marx Sartre Camus Rand` scores zero: historical-name recall is deliberately not the mastery authority.

### Canonical mastery progression

The canonical mastery graph grows additively from **7 nodes / 5 edges** to **8 nodes / 7 edges**, still below `MAX_MASTERY_NODES=16` and `MAX_MASTERY_EDGES=32`. Every pre-existing node ID and meaning is unchanged. The new stable node is:

```text
MasteryNodeId(6)
key: institutional.reasoned-authority
source: quest institutional, final stage
threshold: 6000 bp
prerequisites:
  - pkc.identity-trust >= 6000 bp
  - pkc.authenticated-exchange >= 6000 bp
```

RSA and ElGamal therefore remain real prerequisites rather than flavor text. The new capability is replay-derived from canonical `LearningEvent`s; no campaign field can manufacture its mastery.

Adding a fourth four-stage quest also raises the canonical bounded review-card ceiling from 12 to **16**. The shape is still deterministic: one card per `(quest, stage)` and all previous review semantics remain unchanged.

### Durable receipt and later-branch prerequisite

On successful final-stage mastery, campaign authority appends exactly one typed `ActTwoKnowledgeReceiptRecorded` event. Its payload is intentionally narrow:

```text
receipt.act2-institutional-reasoning
  learning_event_sequence: u64
  mastery_node: MasteryNodeId(6)
```

The campaign does **not** copy full learning state. Receipt admission validates the exact canonical learning prefix at the claimed cursor, requires completed RSA and ElGamal foundations, requires the cursor to point to the passing/completing final institutional stage, replays canonical mastery, and requires `institutional.reasoned-authority` to be mastered at that cursor. The cursor must also be newer than the earlier Act-I knowledge receipt.

`CampaignState::replay_with_learning` is the Phase-5 exact replay seam because receipt provenance cannot be authenticated from campaign bytes alone. Plain campaign-only replay deliberately fails closed when it encounters the new receipt without canonical learning authority. Fabricated cursors, stale cursors, skipped Breakwater state, mismatched mastery IDs, duplicate receipts, sequence gaps, and missing learning authority all reject atomically without mutating campaign state.

Once admitted, `current_objective()` changes from the preserved Phase-4 boundary `act2.breakwater-review-complete` to `act2.later-branch-prerequisite-ready`. The public story status exposes the stable receipt/cursor/capability. That remains the exact Phase-5 boundary: Phase 6 begins only when the player explicitly uses that receipt to commit the later institutional design.

### Federation readiness without campaign federation

Federation coordination was rechecked before touching the learning codec. No live federation claim overlapped the narrow seam, and the newest federation handoff reported no wire-format changes. Phase 5 therefore extends only the existing **learning** quest tag set (`institutional = 3`) plus the existing review-card snapshot quest tag; world/governance/interaction/transport/reorder/security semantics are unchanged and campaign events still have no DGF1 tag.

Focused measured evidence on the Phase-5 tree:

- max-subject institutional DGF1 learning packet: **138 bytes**, below the strict `<4096` requirement;
- 17-event Phase-5 learning-provenance journal: **17/256 events**, maximum packet **86 bytes**, total **1462 bytes**, exact reconnect replay;
- institutional four-card learning snapshot fixture: **2590 bytes**, round-trips with all four review cards tagged to the institutional quest;
- existing cross-domain cold snapshot after the extra mastery node: **2716 bytes**, **3** chunks / **2872** chunk-wire bytes, post-delta **99** bytes, rendered-frame bytes **0**.

No spare capacity is interpreted as authorization for a campaign semantic kind. Campaign federation remains a later dedicated/versioned decision.

## Act II Phase 6 — receipt-gated Registry institutional design

Phase 6 returns to the already-qualified **Registry Annex / Mira Voss** seam at `(40,4)`; it adds no site, actor costume, quiz, generic content pack, or federation schema. After the exact `receipt.act2-institutional-reasoning` exists, `talk mira` exposes one concrete design conflict: authenticated records can establish provenance and identity binding without establishing entitlement; formal assent must not substitute for materially meaningful refusal; emergency authority must remain bounded; and whichever institution receives power also receives situated responsibility for appeal, exit, and shared infrastructure.

The authoritative transition is exactly one new local event, `ActTwoInstitutionalDecisionCommitted { choice, receipt }`. The event carries the same narrow receipt identity/cursor/mastery tuple already admitted in Phase 5. Application requires it to equal the recorded receipt **and** revalidates that receipt against canonical learning/mastery history. Missing, fabricated, stale, mismatched, duplicate, out-of-order, wrong-location, or oversized-actor attempts therefore fail on the cloned next state before mutation.

Two outcomes are intentionally defensible and mechanically incomparable:

| Stable choice | Institutional design | Durable consequences |
|---|---|---|
| `choice.reviewable-eligibility-firewall` | keep the common authenticated record substrate but firewall it from entitlement decisions; two ordinary appeal scopes separate eligibility review; refusal remains available; a one-tick emergency bridge must expire into public review | Harbor trust `+150`; Review Bench trust `+300`; Review Bench capacity `+1`; `appeal_scope=2`; `voluntary_exit_guarantee=true`; `emergency_authority_ticks=1` |
| `choice.reciprocal-credential-exit` | make authenticated credentials portable across reciprocal providers; one bounded portability-review scope; enforceable participant exit; no unilateral emergency entitlement survives provider handoff | Charter trust `+250`; Meshwright trust `+300`; Meshwright capacity `+1`; `appeal_scope=1`; `voluntary_exit_guarantee=true`; `emergency_authority_ticks=0` |

Neither choice denies cryptographic authenticity, treats a signature as legitimacy, or collapses the earlier Harbor/Charter/Tidegate/Breakwater record into a morality scalar. Both preserve meaningful refusal, but they allocate review burden, institutional capacity, and emergency discretion differently. The result is terminal-visible in `story`, `factions`, Mira dialogue, and the commit status. Same campaign inputs plus the same canonical learning history produce the same 18-event projection.

The final Phase-6 event count is **18**, still below `MAX_CAMPAIGN_EVENTS=64`; campaign events remain local replay authority only. No DGF1 campaign kind, DGS1 campaign field, federation transport/capability change, or snapshot semantic change is introduced.

## Act II Phase 7 — one authenticated credential/service handoff

Phase 7 keeps the exact 18-event Phase-6 state as its historical boundary until the player actually resolves one downstream case. Mira points the player back to the existing **Public Key Lab / Jun Park** seam; no new site, faction, quest, semantic entity, campaign DGF1 kind, snapshot field, or federation transport behavior is added.

The shared fictional case is `case.registry-relay-handoff-17`. Jun verifies that Relay-17's signed Registry credential is authentic and was valid under the outgoing service provider. The incoming provider accepts that provenance record while disputing whether it alone carries entitlement or uninterrupted service across the provider handoff. Cryptographic validity is therefore authoritative evidence about provenance, not an automatic service entitlement.

The only new authoritative transition is:

```text
ActTwoCredentialHandoffResolved {
  institutional_choice,
  disposition,
  mechanism,
  receipt,
}
```

The event is unreachable without `act2.institutional-branch-complete`, carries the exact Phase-6 stable choice and Phase-5 institutional receipt, and revalidates that receipt against canonical `LearningEvent` + mastery authority before any mutation. Its mechanism must be the one actually available for the selected institutional design and case disposition. Same Phase-6 state, learning history, disposition, and mechanism replay identically through `CampaignState::replay_with_learning`.

Both Phase-6 designs retain two defensible dispositions with materially different costs:

| Phase-6 design | disposition | available mechanism | durable case consequence |
|---|---|---|---|
| `choice.reviewable-eligibility-firewall` | `disposition.continuity-first` | `mechanism.emergency-review-bridge` | spend the one emergency tick, one appeal scope, and one Review Bench capacity unit; maintain provisional service continuity; Harbor/Review Bench trust rises |
| `choice.reviewable-eligibility-firewall` | `disposition.authority-boundary-first` | `mechanism.ordinary-eligibility-review` | spend one appeal scope and one Review Bench capacity unit; preserve the emergency tick; service pauses pending ordinary review; Review Bench trust rises more strongly |
| `choice.reciprocal-credential-exit` | `disposition.continuity-first` | `mechanism.reciprocal-portable-transfer` | spend one Meshwright capacity unit; exercise meaningful provider exit while maintaining continuity under fresh provider terms; appeal scope is preserved and emergency authority remains exactly zero |
| `choice.reciprocal-credential-exit` | `disposition.authority-boundary-first` | `mechanism.meaningful-provider-exit` | exercise provider exit without inferring entitlement; preserve appeal scope and Meshwright capacity; service pauses pending independently authorized terms; emergency authority remains exactly zero |

Service outcome is stored separately as `service.provisional-bridge`, `service.paused-pending-review`, `service.reciprocal-transfer`, or `service.exited-pending-terms`; provider exit, remaining appeal scope, remaining emergency authority, faction capacity, and faction trust remain separate state dimensions. No combined legitimacy or morality score is introduced.

Forged Phase-7 events fail closed on the cloned next state for skipped Phase 6, mismatched Phase-6 choice or receipt, unavailable branch mechanism, duplicate/out-of-order sequence, wrong location, oversized actor, insufficient institutional capacity/review/emergency authority, missing learning authority, or stale/truncated learning history. The reciprocal-exit route additionally rejects any attempt to manufacture an emergency-authority spend: Phase 6 gave it zero ticks and Phase 7 preserves that zero-authority boundary.

The completed case is exactly **19 campaign events** with objective `act2.credential-handoff-complete`. Campaign federation remains separately deferred/versioned.

## Campaign commands through Phase 7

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
institution registry appeal|exit
handoff continuity|boundary
compact night-loop-pass|mutual-appeal-compact
compact accept|refuse <compact-id>
branch harbor|charter
factions
quest institutional
answer <reasoning> [confidence=N]
```

These coexist with existing movement, mastery, public-key quests, semantic entities, governance, builder, and federation behavior. No existing public command was removed.

## Replay and failure semantics

Phases 1–4 preserve the original campaign event meanings through `ActTwoEntered` and `ActTwoReviewCommitted`. Phase 5 appends the provenance-bearing `ActTwoKnowledgeReceiptRecorded`; Phase 6 appends only `ActTwoInstitutionalDecisionCommitted`; Phase 7 appends only `ActTwoCredentialHandoffResolved`. Histories through the Phase-4 boundary still replay with `CampaignState::replay`; histories containing the Phase-5/6/7 learning receipt require `CampaignState::replay_with_learning`, which reconstructs the exact campaign/faction/contract/argument/Tidegate/Breakwater/institutional/handoff projection while revalidating external learning/mastery provenance. Duplicate sequence numbers, out-of-order events, overlong actors, wrong dialogue answers, off-site interactions, skipped compact/Tidegate/Breakwater/receipt/institutional prerequisites, fabricated or mismatched receipts, mismatched institutional choices, unavailable handoff mechanisms, and duplicate handoff dispositions all fail before authoritative mutation. Capacity/trust/counter updates occur only on the cloned next state after every precondition passes.

The public `Game` still adds Act-I rewards only after `CampaignState::commit_branch` succeeds, which prevents duplicate reward farming. Tidegate adds no player-resource reward; its visible consequence is the selected faction-capacity cost plus bounded relief/action/exception counters.

The campaign stores the original nonzero Act-I learning cursor only after `Game` proves the RSA/ElGamal/mastery gate using existing `CryptoQuestState` and canonical `MasteryState`. Phase 5 adds the separately typed institutional receipt only after canonical learning/mastery replay proves its provenance. Neither receipt duplicates learning-state authority, and Phase 5 still allocates no campaign DGF1 tag or campaign snapshot field.

## Remaining architecture/content gaps after Phase 7

The selected institutional design is now exercised once under a concrete authenticated provider handoff, including the branch's actual review, capacity, exit, continuity, and emergency-authority limits. A meaningful next campaign segment could expose the **aftermath of this exact case** to one bounded public accountability/recovery hearing: provisional continuity would owe expiry/review, a review pause would owe a decision, reciprocal transfer would owe evidence that the new terms stayed independently authorized, and provider exit would owe a materially usable recovery path. That should remain one gameplay segment and must consume the Phase-7 service/exit/capacity state rather than inventing a generic hearing detached from the case.

Campaign federation/snapshot authority remains deliberately deferred. Phase 7 changes no federation source or wire semantics. Any future campaign-federation work must coordinate separately with `dialectic-grid-federation` and justify an explicit versioned campaign semantic kind/projection rather than silently reusing spare transport capacity.
