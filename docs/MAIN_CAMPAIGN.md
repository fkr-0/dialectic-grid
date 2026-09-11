# Main campaign architecture

Status: Act-II Phase 21 Breakwater civic-synthesis / public-teaching consequence implemented. Phases 1–20 remain stable compatibility boundaries; Phase 21 consumes only the exact already-public Phase-20 Harbor answerability operation/artifact plus its mutually exclusive review-answerability-replied or dissent-civic-memory-recorded flag and public-answerability visibility. Mara Keene receives that record at the existing Breakwater Forum only through the inspectable-trail function already authored into her `Breakwater ordinary-review convenor` role, while ordinary-review, admission, and resource authority remain unexercised: review-answerability replies may yield one civic synthesis explaining why the already-admitted Phase-15 review remains answerable to reasons and publicly contestable, while dissent civic-memory records may yield one public context/teaching record that remains receivable and challengeable. Phase 21 changes no faction standing or capacity and creates no adjudication, second review, implementation, funding, allocation, fulfillment, service, labor, provider, contract, interoperability, administrative, emergency, appeal/recovery, learning/mastery, cryptographic, federation, snapshot, or provenance authority.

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
├── retained Relay-17 Phase-7/8/9/10/11 history
│   ├── provider/service + hearing/recovery tuple
│   ├── implementation operation + local artifact
│   ├── Freehouse response + local acknowledgment/refusal
│   └── Harbor operation + local settlement/reroute/handoff
├── optional Tidegate civic settlement (Phase 12)
│   ├── route-or-record operation
│   ├── bounded local typed artifact
│   └── unresolved/non-service observation flag
├── optional Tidegate labor settlement (Phase 13)
│   ├── staff-or-record operation + bounded local labor artifact
│   ├── labor-duty completion + unresolved-load observation
│   └── bounded worker-controlled relief-capacity consequence
├── optional Breakwater public-resource consequence (Phase 14)
│   ├── allocate-or-record operation + bounded local public artifact
│   ├── Review Bench trust/capacity consequence
│   └── allocation-completed + public-accountability observation
├── optional Registry civic-docket consequence (Phase 15)
│   ├── admit-existing-allocation or record-accountability operation
│   ├── bounded local docket artifact + Review Bench trust consequence
│   └── review-admitted + accountability-recorded flags; no second capacity spend
├── optional Public Key Lab civic publication (Phase 16)
│   ├── publish-review-notice or publish-accountability-index operation
│   ├── bounded local public-notice/audit-index artifact + Meshwright trust consequence
│   └── public visibility flags; no capacity spend, review admission, service, labor, or crypto authority
├── optional Harbor civic watch/public bulletin (Phase 17)
│   ├── mirror-review-watch or mirror-accountability-watch operation
│   ├── bounded local Harbor bulletin artifact + Harbor Mutual trust consequence
│   └── civic-readership visibility/watch flags; no capacity spend or earlier-authority reopening
├── optional Charter Freehouse cross-tendency public annotation (Phase 18)
│   ├── annotate-review-watch or annotate-accountability-watch operation
│   ├── bounded local public-annotation artifact + Charter League trust consequence
│   └── mutually exclusive annotation flag + cross-tendency visibility; no capacity/service/contract authority
├── optional Tidegate public-reasoning acknowledgment/register (Phase 19)
│   ├── acknowledge-review-contestability or register-accountability-dissent operation
│   ├── bounded local public-reasoning artifact + Review Bench trust consequence
│   └── mutually exclusive acknowledgment/dissent flag + public-reasoning visibility; no capacity/adjudication/service authority
├── optional Harbor public-answerability response (Phase 20)
│   ├── reply-review-answerability or preserve-dissent-civic-memory operation
│   ├── bounded local answerability artifact + Harbor Mutual trust consequence
│   └── mutually exclusive review-reply/dissent-memory flag + public-answerability visibility; no capacity/adjudication/implementation authority
├── optional Breakwater civic synthesis/public teaching (Phase 21)
│   ├── synthesize-review-answerability or contextualize-dissent-memory operation
│   ├── bounded local civic-synthesis/context artifact; zero capacity and zero trust mutation
│   └── mutually exclusive review-synthesis/dissent-context flag + public-civic-synthesis visibility; no decision/learning/crypto authority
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
    ├── ActTwoInstitutionalDecisionCommitted
    ├── ActTwoCredentialHandoffResolved
    ├── ActTwoAccountabilityHearingResolved
    ├── ActTwoImplementationDayCompleted
    ├── ActTwoCounterpartyRelianceResolved
    ├── ActTwoDownstreamObligationCompleted
    ├── ActTwoCivicSettlementCompleted
    ├── ActTwoLaborSettlementCompleted
    ├── ActTwoPublicResourceConsequenceCompleted
    ├── ActTwoCivicDocketConsequenceCompleted
    ├── ActTwoPublicNoticeConsequenceCompleted
    ├── ActTwoCivicWatchBulletinCompleted
    ├── ActTwoPublicAnnotationCompleted
    ├── ActTwoPublicReasoningAcknowledged
    ├── ActTwoPublicAnswerabilityResponded
    └── ActTwoCivicSynthesisRecorded
```

Every authoritative campaign transition is represented by a stable enum ID and a monotonic event sequence. `CampaignState::replay` reconstructs campaign-only history through the preserved Phase-4 boundary; Phase-5–21 histories that contain the external-learning receipt require `CampaignState::replay_with_learning`, which verifies the receipt against canonical learning/mastery authority instead of trusting campaign bytes alone. Duplicate, out-of-order, off-site, malformed-actor, invalid-transition, unavailable-resource, and mismatched-provenance events fail closed without partial mutation.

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
- institutional four-card learning snapshot fixture: **2131 bytes** under compact world schema 4, round-trips with all four review cards tagged to the institutional quest;
- existing cross-domain cold snapshot after the extra mastery node and 144x20 realm expansion: **2257 bytes**, **3** chunks / **2413** chunk-wire bytes, post-delta **107** bytes, rendered-frame bytes **0**.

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

## Act II Phase 8 — Relay-17 public accountability and recovery hearing

Phase 8 returns the exact Phase-7 Relay-17 result to the already-qualified **Breakwater Forum / Mara Keene** seam at `(24,14)`. It adds no site, mastery gate, generic tribunal system, federation kind, snapshot field, or transport capability. The Phase-7 boundary remains authoritative until the player actually resolves this hearing: a completed handoff is still exactly 19 events and still reports `act2.credential-handoff-complete`.

The single new authoritative transition is:

```text
ActTwoAccountabilityHearingResolved {
  institutional_choice,
  handoff_disposition,
  handoff_mechanism,
  prior_service_state,
  remedy,
  receipt,
}
```

The event carries the exact Phase-6 institutional choice, exact Phase-7 disposition/mechanism/service tuple, and the canonical Phase-5 institutional-learning receipt. Application rechecks that the tuple is the one the selected institutional design could actually have produced, requires Breakwater location, and revalidates the receipt against retained canonical `LearningEvent` + mastery authority. The event therefore cannot turn a different handoff history into an equivalent local bool or score.

Two remedies are shared across all four Phase-7 service outcomes:

| Stable remedy | Public question |
|---|---|
| `remedy.reviewed-continuity` | Can the concrete service relationship continue or resume after ordinary accountability verifies the authority, terms and remaining recovery obligations that justify it? |
| `remedy.recovery-and-close` | If continuity is rejected, can the institution make refusal/exit materially usable through a bounded recovery path or durable closure rather than merely declaring the case over? |

The same remedy has deliberately different costs and consequences because the Phase-7 residue is different:

| Phase-7 service | `reviewed-continuity` | `recovery-and-close` |
|---|---|---|
| `service.provisional-bridge` | spend the remaining appeal scope; the provisional bridge expires into `service.reviewed-continuity` / `recovery.ordinary-review-complete`; the already-spent emergency tick remains exactly zero | spend one Review Bench recovery-capacity unit; the bridge expires into `service.closed-with-recovery` / `recovery.window-open`; emergency authority remains exactly zero |
| `service.paused-pending-review` | spend the remaining appeal scope and the one preserved emergency tick only as a bounded transition into the merits decision; result is `service.reviewed-continuity` / `recovery.ordinary-review-complete` with zero emergency authority left | spend one Review Bench recovery-capacity unit; service stays `service.paused-with-recovery` with `recovery.window-open`; the unused emergency tick is explicitly retired rather than converted into entitlement |
| `service.reciprocal-transfer` | spend the portability-review scope to prove the incoming provider's fresh terms were independently authorized and meaningfully accepted; result is `service.authorized-reciprocal` / `recovery.fresh-terms-verified` | exercise the fact that fresh terms can really be refused: service becomes `service.closed-with-recovery` / `recovery.window-open`; no emergency authority exists |
| `service.exited-pending-terms` | spend the remaining appeal scope and one Meshwright recovery-capacity unit to make exit reversible through independently authorized fresh terms; result is `service.reentered-fresh-terms` / `recovery.reentry-complete` | decline fresh terms and record `service.durable-closure` / `recovery.durable-closure`; no emergency authority exists |

Every remedy also moves the primary and institutional faction trust dimensions separately. Appeal scope, emergency authority, institutional capacity, Phase-7 service residue, aftermath service, recovery state, provider-exit exercise and faction trust remain distinct state dimensions. There is still no morality, legitimacy or ideology scalar, and neither remedy is a canonical “correct” answer.

The hearing adds new **aftermath** service/recovery fields instead of overwriting the Phase-7 `service.*` input. That matters for replay and inspection: `service.provisional-bridge`, `service.paused-pending-review`, `service.reciprocal-transfer`, or `service.exited-pending-terms` remains the exact historical Phase-7 consequence while the Phase-8 projection records what later happened to it.

### Fail-closed hearing authority

The hearing resolves on a cloned campaign state and commits only after every precondition succeeds. It rejects skipped Phase 7, a mismatched Phase-6 institutional choice, any mismatched Phase-7 disposition/mechanism/service tuple, wrong Breakwater location, oversized actor, duplicate/out-of-order event, mismatched/stale/missing learning receipt authority, depleted appeal scope, depleted institutional capacity, and unavailable bounded emergency authority.

Two emergency boundaries are explicit rather than inferred:

- `service.provisional-bridge` can enter Phase 8 only with `emergency_authority_ticks=0`; any attempted resurrection rejects before mutation.
- the reciprocal-exit institutional route can enter and leave the hearing only with zero emergency authority; its remedies cannot spend, retire, or create an emergency entitlement.

The paused firewall route is the only Phase-7 outcome that still owns one emergency tick. `remedy.reviewed-continuity` consumes it as a one-transition bound; `remedy.recovery-and-close` does not exercise it and instead retires it when the case remains paused with a material recovery path.

After the hearing, the campaign has exactly **20 local events** and objective `act2.relay-accountability-complete`. `CampaignState::replay_with_learning` reconstructs the same result from the same campaign history and canonical learning history; plain replay continues to fail closed at the Phase-5 provenance-bearing receipt. Phase 8 changes no DGF1/DGS1 campaign semantics, federation transport, snapshot semantics, semantic entities, governance authority, RSA/ElGamal/institutional mastery meaning, or existing Breakwater event meaning.

## Act II Phase 9 — Relay-17 implementation day

Phase 9 preserves the exact Phase-8 boundary: before any implementation-day operation exists, Relay-17 is still exactly **20 campaign events** with objective `act2.relay-accountability-complete`. The Breakwater hearing is not reopened or reinterpreted. Instead, the player takes that exact aftermath into one ordinary material operation and finds out whether the promised service, recovery, re-entry, refusal, or closure actually works.

The single new local transition is:

```text
ActTwoImplementationDayCompleted {
  institutional_choice,
  handoff_disposition,
  handoff_mechanism,
  historical_service_state,
  hearing_remedy,
  aftermath_service_state,
  recovery_state,
  operation,
  receipt,
}
```

That event carries the complete Phase-6/7/8 authority tuple plus the canonical Phase-5 institutional-learning receipt. Application recomputes the Phase-7 handoff and Phase-8 hearing projection, checks the exact appeal/emergency residue, and revalidates the receipt through `CampaignState::replay_with_learning` before any mutation. A Phase-9 event therefore cannot substitute a nearby service state, recovery label, remedy, or institutional design for the history that actually produced the implementation-day case.

The shared case is `case.relay-17-implementation-day`. It reuses only existing campaign routes: participant-facing ordinary service happens at **Harbor Study Cell / Imani Cross**; authoritative recovery/export work happens at **Registry Annex / Mira Voss**. No new site, actor, mastery quiz, cryptographic operation, federation kind, or snapshot field is introduced.

| Phase-8 aftermath | available Phase-9 operation | material consequence |
|---|---|---|
| `service.reviewed-continuity` / `recovery.ordinary-review-complete` | `operation.fulfill-service` at Harbor Study Cell | perform one ordinary reviewed Relay-17 service request, spend one Review Bench implementation-capacity unit, and emit `artifact.relay-17-service-use-receipt`; no emergency fallback can be synthesized |
| `service.paused-with-recovery` / `recovery.window-open` | `operation.recover-export` at Registry Annex | spend the remaining ordinary appeal/recovery scope on `artifact.relay-17-reentry-filing`; service remains paused because the filing opens the bounded route rather than pretending re-entry already happened |
| `service.authorized-reciprocal` / `recovery.fresh-terms-verified` | either `operation.fulfill-service` at Harbor Study Cell or `operation.recover-export` at Registry Annex | either perform one ordinary request under the independently authorized incoming-provider terms (`artifact.relay-17-reciprocal-use-receipt`) or exercise meaningful refusal/exit through `artifact.relay-17-portable-exit-record`; both spend one Meshwright implementation-capacity unit and keep emergency authority at zero |
| `service.reentered-fresh-terms` / `recovery.reentry-complete` | `operation.fulfill-service` at Harbor Study Cell | perform the first ordinary post-re-entry request and emit `artifact.relay-17-fresh-terms-use-receipt`; the fresh terms are the authority, not an inherited old entitlement |
| `service.closed-with-recovery` / `recovery.window-open` | `operation.recover-export` at Registry Annex | spend the remaining appeal/recovery scope on `artifact.relay-17-recovery-export`; closure remains closure while its records and portable provenance become usable |
| `service.durable-closure` / `recovery.durable-closure` | `operation.recover-export` at Registry Annex | emit `artifact.relay-17-final-closure-record` and prove the service remains inactive with no hidden provider dependency or automatic reactivation path |

Unavailable operations reject explicitly. In particular, paused, closed, and durable-closure aftermaths cannot use `relay fulfill`; durable closure is not silently reactivated. Reciprocal authorized service intentionally keeps both material responses so provider refusal/exit remains observable rather than becoming a decorative policy promise.

Phase 9 stores the selected implementation operation and its narrow local artifact separately from historical Phase-7 service and Phase-8 aftermath/recovery state. The operation also changes faction trust and, where required, one bounded institutional-capacity or appeal/recovery resource. It never converts these dimensions into a success, morality, legitimacy, or ideology score.

All qualified Phase-8 routes enter Phase 9 with zero emergency authority. Phase 9 requires that zero residue before mutation, rejects any attempted resurrection, and applies an additional explicit zero-emergency guard to the reciprocal route. The canonical receipt remains external provenance rather than a bool or score; plain campaign-only replay still fails closed on receipt-bearing history.

A successful implementation day adds exactly one event for a **21-event** state with objective `act2.relay-implementation-complete`. Campaign federation remains separately coordinated/versioned and unchanged.

## Phase 10: Charter Freehouse downstream reliance

Phase 10 begins only from the exact **21-event** `act2.relay-implementation-complete` state. It does not reopen Relay-17, conduct another hearing, or reinterpret the Phase-9 operation. Instead, **Sable Quine at Charter Freehouse / Breakbeat Commons** acts as an independent ordinary counterparty and receives exactly the material artifact that Relay-17 produced.

The single new local transition is:

```text
ActTwoCounterpartyRelianceResolved {
  institutional_choice,
  handoff_disposition,
  handoff_mechanism,
  historical_service_state,
  hearing_remedy,
  aftermath_service_state,
  recovery_state,
  implementation_operation,
  implementation_artifact,
  response,
  receipt,
}
```

The event repeats the exact Phase-6/7/8/9 authority tuple, including the selected implementation operation and artifact, and carries the canonical Phase-5 receipt. `replay_with_learning` revalidates the learning receipt and recomputes the Phase-7 handoff, Phase-8 aftermath, Phase-9 artifact, and remaining appeal/emergency residue before any mutation. The shared case is `case.relay-17-charter-freehouse-reliance`; no new site, actor, mastery test, cryptographic behavior, federation kind, or snapshot field is introduced.

Charter Freehouse has one bounded local downstream-reliance capacity unit. A successful in-scope reliance consumes that unit, increases Charter trust for making the scope operational, and emits one local typed acknowledgment. A genuine independent refusal costs no reliance capacity but changes Charter trust and records the refusal explicitly. Neither path changes the historical Phase-7 provider-exit bit, Phase-8 aftermath/recovery state, or Phase-9 operation/artifact.

| Phase-9 artifact | Phase-10 responses | independent counterparty interpretation |
|---|---|---|
| `artifact.relay-17-service-use-receipt` | `counterparty rely` or `counterparty decline` | rely on one prior reviewed service use for one bounded handoff, or record that the Freehouse still refuses a new service; the receipt is not universal entitlement |
| `artifact.relay-17-reentry-filing` | `counterparty rely` only | acknowledge a bounded recovery/re-entry filing; `service.paused-with-recovery` remains paused and the filing is not an activation token |
| `artifact.relay-17-reciprocal-use-receipt` | `counterparty rely` or `counterparty decline` | perform one handoff under the independently authorized incoming-provider terms, or preserve the Freehouse's independent refusal; no emergency entitlement follows the receipt |
| `artifact.relay-17-portable-exit-record` | `counterparty rely` only | acknowledge that refusal/exit was actually exercised and its records are portable; no replacement service is synthesized |
| `artifact.relay-17-fresh-terms-use-receipt` | `counterparty rely` or `counterparty decline` | any reliance is bound to the fresh terms that actually authorized the Phase-9 use; refusal remains independently available rather than reviving old entitlement |
| `artifact.relay-17-recovery-export` | `counterparty rely` only | import one bounded portable recovery record while `service.closed-with-recovery` remains closed |
| `artifact.relay-17-final-closure-record` | `counterparty rely` only | acknowledge durable closure as closure evidence; `service.durable-closure` remains inactive and cannot auto-reactivate |

Unavailable responses reject before mutation. Recovery/re-entry, recovery-export, and durable-closure artifacts have no service-activation response at all. The lower-level resource guard also rejects any attempted emergency-authority resurrection, any reciprocal-route emergency entitlement, insufficient Freehouse capacity, or a recovery/closure decision that purports to activate downstream service.

A successful downstream response adds exactly one event for a **22-event** state with objective `act2.relay-counterparty-reliance-complete`. The response and local acknowledgment artifact are stored as separate typed dimensions from the authoritative Phase-9 artifact. There is still no morality, legitimacy, ideology, or generic success scalar.

## Phase 11: Harbor downstream obligation

Phase 11 begins only from the exact **22-event** `act2.relay-counterparty-reliance-complete` state. It does not conduct another Relay-17 hearing or reinterpret Sable's Phase-10 choice. Instead, **Imani Cross at Harbor Study Cell** receives exactly the local Charter Freehouse acknowledgment/refusal and must make its downstream coordination consequence operational.

The single new local transition is:

```text
ActTwoDownstreamObligationCompleted {
  institutional_choice,
  handoff_disposition,
  handoff_mechanism,
  historical_service_state,
  hearing_remedy,
  aftermath_service_state,
  recovery_state,
  implementation_operation,
  implementation_artifact,
  counterparty_response,
  counterparty_artifact,
  operation,
  receipt,
}
```

The event carries the exact retained Phase-6/7/8/9/10 tuple and canonical Phase-5 receipt. `replay_with_learning` recomputes the handoff, hearing, implementation artifact, and Phase-10 response/local-artifact projection before mutation. It also checks that the material Phase-10 capacity/refusal state still matches that decision. The shared case is `case.relay-17-harbor-downstream-obligation`; no new site, actor, mastery test, cryptographic behavior, federation kind, or snapshot field is introduced.

Harbor Study Cell has one bounded local coordination unit for this segment. Every successful Phase-11 operation spends that unit, changes Harbor trust, and emits one narrow local typed artifact. The Phase-10 response and Freehouse artifact remain stored independently and are never overwritten by the Harbor result.

| Exact Phase-10 local artifact | available Phase-11 operation | Harbor consequence |
|---|---|---|
| `artifact.charter-freehouse-relay-17-service-handoff` | `harbor coordinate` or `harbor reroute` | settle one ordinary scoped handoff, or spend Harbor coordination on a reroute; neither becomes universal service entitlement |
| `artifact.charter-freehouse-relay-17-service-refusal` | `harbor reroute` only | record the independent refusal as non-fulfillment and spend the local unit on a reroute; fulfillment is explicitly unavailable |
| `artifact.charter-freehouse-relay-17-reentry-ack` | `harbor coordinate` only | hand the filing into the recovery route; Relay-17 stays paused and the filing cannot activate service |
| `artifact.charter-freehouse-relay-17-reciprocal-handoff` | `harbor coordinate` or `harbor reroute` | settle or reroute one bounded need while preserving the independent provider identity, voluntary exit, and zero emergency authority |
| `artifact.charter-freehouse-relay-17-reciprocal-refusal` | `harbor reroute` only | preserve the Freehouse refusal and reciprocal-provider identity while making non-fulfillment operationally visible |
| `artifact.charter-freehouse-relay-17-portable-exit-ack` | `harbor coordinate` only | make the exit/records portable; no replacement service is manufactured |
| `artifact.charter-freehouse-relay-17-fresh-terms-handoff` | `harbor coordinate` or `harbor reroute` | settle or reroute only under the fresh terms that authorized the prior use; old entitlement stays dead |
| `artifact.charter-freehouse-relay-17-fresh-terms-refusal` | `harbor reroute` only | preserve the fresh-terms refusal as non-fulfillment rather than silently reviving service |
| `artifact.charter-freehouse-relay-17-recovery-export-ack` | `harbor coordinate` only | make the closed service's recovery record operationally portable while keeping the service closed |
| `artifact.charter-freehouse-relay-17-closure-ack` | `harbor coordinate` only | archive/hand off durable closure evidence; Relay-17 remains inactive and cannot be reactivated by the record |

Unavailable interpretations reject before mutation. In particular, a Phase-10 refusal cannot use `harbor coordinate` as a disguised fulfillment; re-entry, portability, recovery-export, and closure acknowledgments cannot become activation tokens; reciprocal routes cannot manufacture emergency entitlement; and all Phase-11 routes require emergency authority to remain exactly zero. Insufficient Harbor coordination capacity also rejects before authoritative state changes.

A successful Harbor operation adds exactly one event for a **23-event** state with objective `act2.relay-downstream-obligation-complete`. The new operation/local artifact and reroute-observation flag are separate dimensions from the Phase-10 response/artifact, Phase-9 implementation, Phase-8 aftermath/recovery, and Phase-7 provider-exit history. There is still no morality, legitimacy, ideology, or generic success scalar.

## Phase 12: Tidegate civic settlement

Phase 12 begins only from the exact **23-event** `act2.relay-downstream-obligation-complete` state. It does not reopen Relay-17, ask Sable to rely again, or let Imani revise Harbor's result. **Nia Calder at the existing Tidegate Switchyard** receives the exact Phase-11 local artifact as route-maintenance input and either assigns one bounded interoperability duty or records the outcome locally.

The single new local transition is `ActTwoCivicSettlementCompleted`. It carries the exact retained Phase-6/7/8/9/10 tuple, Phase-10 response/artifact, Phase-11 operation/artifact, Phase-12 operation, and canonical Phase-5 receipt. `replay_with_learning` recomputes every retained decision through the Phase-11 local artifact before mutation and revalidates the learning receipt against canonical mastery authority.

`interop route` spends one existing Meshwright interoperability capacity point and increases Meshwright trust. `interop record` spends no interoperability capacity but still changes Meshwright trust and leaves a typed local route-maintenance record. Neither operation changes the Phase-10 or Phase-11 historical fields.

| Exact Phase-11 local artifact class | `interop route` | `interop record` |
|---|---|---|
| ordinary / reciprocal / fresh-terms service settlement | one bounded cross-provider route duty; provider identity and fresh terms remain scoped | record the completed local settlement without creating another entitlement |
| service reroute or refusal reroute | accept one bounded alternate route duty while preserving the original non-fulfillment | record unresolved route capacity; refusal/reroute remains visible |
| re-entry filing / portable exit / recovery export | make only the non-service record usable across one bounded route | retain a local non-service route-maintenance record |
| durable closure | **unavailable** | record final durable closure; service stays inactive |

All Phase-12 decisions require emergency authority to remain exactly zero. Reciprocal routes cannot manufacture emergency entitlement. A reroute/refusal cannot be relabeled as fulfillment. Re-entry, recovery, portability, and closure artifacts cannot become hidden service activation. Insufficient Meshwright capacity rejects a route before mutation. Wrong route, wrong actor size, skipped Phase 11, mismatched Phase-6/7/8/9/10/11 inputs, stale/missing learning authority, duplicate/out-of-order events, and unavailable operations likewise reject atomically.

A successful Tidegate operation appends exactly one event for a **24-event** state with objective `act2.relay-civic-settlement-complete`. The result remains local, typed, bounded, and non-cryptographic; it is not a DGF1 kind or snapshot payload.

## Phase 13: Tidegate shift-loading settlement

Phase 13 begins only from the exact **24-event** `act2.relay-civic-settlement-complete` state. It does not reopen Nia's route/record choice or send the case back to Relay-17, Charter Freehouse, or Harbor. **Tamsin Vale at the existing Tidegate Switchyard** receives the exact Phase-12 civic operation/local artifact as already-decided loading context and converts it into one bounded night-shift labor duty or one typed load observation.

The single new transition is `ActTwoLaborSettlementCompleted`. It carries the exact retained Phase-6/7/8/9/10/11 tuple, the exact Phase-12 civic operation/artifact, the new labor operation, and the canonical Phase-5 receipt. `replay_with_learning` recomputes the Phase-7 handoff, Phase-8 hearing, Phase-9 implementation, Phase-10 Freehouse response, Phase-11 Harbor result, and Phase-12 Tidegate route-maintenance artifact before any Phase-13 mutation.

`labor staff` spends one existing worker-controlled `relief-capacity` point created by the earlier Tidegate bargain, increases Harbor trust, and records one bounded shift duty when the exact Phase-12 artifact can support labor. `labor record` spends no loading capacity but still changes Harbor trust and writes one narrow local labor/load artifact. The Phase-10, Phase-11, and Phase-12 operation/artifact dimensions remain untouched.

| Exact Phase-12 civic artifact class | `labor staff` | `labor record` |
|---|---|---|
| interoperable service route / local service settlement record | spend one relief-loading point on one bounded service-shift duty | record the already-completed service settlement's local shift load |
| interoperable reroute / unresolved reroute record | spend one relief-loading point on a bounded mitigation duty while keeping the original reroute/refusal non-fulfillment visible | record unresolved loading demand without creating fulfillment |
| non-service interoperability route | spend one relief-loading point on record-transfer/staging work only; service remains inactive | record the recovery/portability staging burden as non-service evidence |
| non-service local record | **unavailable** | record the non-service labor/staging consequence; no service work is assigned |
| durable closure record | **unavailable** | record that durable closure leaves no service shift to staff |

Every Phase-13 path requires emergency authority to remain exactly zero. Reciprocal provider identity, voluntary exit, and fresh terms remain historical authority rather than emergency entitlement. Reroute/refusal artifacts cannot become implicit fulfillment; recovery, re-entry, portability, export, and closure artifacts cannot activate service; durable closure permits a load record only. Insufficient worker-controlled relief capacity, skipped Phase 12, mismatched Phase-6/7/8/9/10/11/12 tuple/artifacts, wrong actor/site, oversized actor, unavailable operation, duplicate/out-of-order event, or stale/missing learning authority all reject before mutation.

A successful labor settlement appends exactly one event for a **25-event** state with objective `act2.relay-labor-settlement-complete`. Depending on the operation it changes at least the typed local artifact plus Harbor trust, and a staffed path additionally consumes bounded relief-loading capacity and records labor-duty completion. Reroute/non-service/closure paths retain an explicit unresolved-load observation. No morality, legitimacy, ideology, cryptographic, federation, or snapshot scalar is introduced.

## Phase 14: Breakwater public-resource accountability

Phase 14 begins only from the exact **25-event** `act2.relay-labor-settlement-complete` state. It does not revisit Nia's interoperability route/record decision or Tamsin's staff/record decision. **Mara Keene at the existing Breakwater Forum** receives the exact Phase-13 labor operation, local labor artifact, labor-duty completion flag, and unresolved-load observation as already-settled public-load evidence.

The single new transition is `ActTwoPublicResourceConsequenceCompleted`. It carries the exact retained Phase-6/7/8/9/10/11/12/13 tuple and artifacts, the Phase-13 duty/load flags, Mara's typed civic identity, the new public-resource operation, and the canonical Phase-5 receipt. `replay_with_learning` re-derives the handoff, hearing, implementation, Freehouse response, Harbor result, Tidegate civic artifact, and Tidegate labor artifact before any Phase-14 mutation.

`public allocate` is available only for a Phase-13 artifact representing a completed bounded duty. It spends exactly one **existing Review Bench capacity** point, increases Review Bench trust, writes one typed Breakwater allocation artifact, and records public accountability. It never adds another service shift, fulfillment credit, provider route, labor decision, emergency entitlement, or reactivation. `public record` is the zero-cost alternative: it increases Review Bench trust and writes one queue/accountability observation without spending Review Bench capacity or converting recorded load into service.

| Exact Phase-13 labor artifact class | `public allocate` | `public record` |
|---|---|---|
| completed service-shift duty | spend one Review Bench point on one bounded community relief-review allocation | record the already-completed service duty/load in the public queue |
| service load observation | **unavailable** | record service demand without creating another service allocation |
| completed reroute-mitigation duty | spend one Review Bench point on one bounded mitigation-review allocation while reroute/refusal remains non-fulfillment | record unresolved public-load pressure |
| unresolved load observation | **unavailable** | record unresolved public-load pressure; no fulfillment credit |
| completed non-service record/staging duty | spend one Review Bench point on one bounded public review slot for the already-completed non-service work | record the non-service staging burden |
| non-service load observation | **unavailable** | record the non-service queue/accountability burden |
| durable-closure load observation | **unavailable** | record residual public load while durable closure remains inactive |

Every Phase-14 path requires emergency authority to remain exactly zero. Reciprocal provider identity, voluntary exit, fresh terms, reroute/refusal non-fulfillment, recovery/re-entry/portability/export non-service status, and durable closure are retained exactly. A Phase-13 load observation cannot become an allocation; an allocation cannot spend more or less than one Review Bench point; a queue record cannot hide a capacity cost. Skipped Phase 13, mismatched retained tuple/artifacts or labor flags, wrong site, oversized actor, unavailable operation, insufficient Review Bench capacity, stale/missing learning authority, duplicate/out-of-order events, emergency resurrection, hidden fulfillment, and hidden service reactivation all reject before mutation. Mara is the only representable `ActTwoActorId`, so substitution of another civic actor is excluded by the type itself as well as checked at event application.

A successful public-resource consequence appends exactly one event for a **26-event** state with objective `act2.relay-public-resource-complete`. The Phase-10/11/12/13 dimensions remain unchanged. Phase 14 changes only the typed Breakwater operation/artifact, Review Bench trust and (for allocation) capacity, the allocation-completed flag, and the public-accountability observation. No campaign DGF1 kind, federation transport field, snapshot semantic, mastery scalar, or crypto/security implementation is added.

## Phase 15: Registry civic-docket accountability

Phase 15 begins only from the exact **26-event** `act2.relay-public-resource-complete` state. It does not ask Mara to allocate/record again, Tamsin to revisit labor, Nia to revise interoperability, or Mira to reopen the Phase-6 institutional design. **Mira Voss at the existing Registry Annex** receives the exact Phase-14 public-resource operation, local public artifact, allocation-completed flag, and public-accountability observation as already-settled civic authority.

The single new transition is `ActTwoCivicDocketConsequenceCompleted`. It carries the exact retained Phase-6/7/8/9/10/11/12/13/14 tuple and artifacts, the Phase-13 duty/load flags, the Phase-14 allocation/accountability flags, Mira's existing typed identity, the new docket operation, and the canonical Phase-5 receipt. `replay_with_learning` revalidates the complete retained tuple and learning authority before any Phase-15 mutation.

Phase 15 deliberately introduces **no new fungible capacity** and performs **no second Review Bench capacity spend**. Phase 14 already paid the one Review Bench point when an allocation was created. `docket admit` executes exactly that reserved public-review allocation as one bounded Registry docket admission. `docket record` is available only to queue/observation artifacts and keeps them as accountability evidence without funded review admission.

| Exact Phase-14 local public artifact | Phase-15 operation | Registry consequence |
|---|---|---|
| `artifact.breakwater-service-relief-review-allocation` | `docket admit` | admit the already-funded service-relief review to one bounded docket; no new service request or capacity spend |
| `artifact.breakwater-service-queue-observation` | `docket record` | record service demand as accountability evidence only; no funded review or entitlement |
| `artifact.breakwater-reroute-mitigation-review-allocation` | `docket admit` | admit the already-funded mitigation review while preserving reroute/refusal as non-fulfillment |
| `artifact.breakwater-unresolved-queue-observation` | `docket record` | record unresolved public-load pressure without fulfillment credit |
| `artifact.breakwater-nonservice-staging-review-allocation` | `docket admit` | admit the already-funded staging review while recovery/portability/export remain non-service |
| `artifact.breakwater-nonservice-queue-observation` | `docket record` | record non-service staging burden only; no service, labor, or provider re-entry |
| `artifact.breakwater-durable-closure-queue-observation` | `docket record` | record residual accountability while durable closure remains inactive and record-only |

Every Phase-15 path requires emergency authority to remain exactly zero and preserves reciprocal-provider identity, voluntary exit, fresh terms, reroute/refusal non-fulfillment, recovery/re-entry/portability/export non-service status, and durable closure exactly. Allocation artifacts have exactly one downstream interpretation (`docket admit`); queue artifacts have exactly one downstream interpretation (`docket record`). There is no operation that silently upgrades a queue observation into funded review, service, labor, provider entitlement, or emergency authority.

Application is atomic on a cloned next state and requires the exact 26-event Phase-14 boundary, exact retained Phase-6–14 tuple/artifacts/flags, canonical learning receipt, Mira Voss, Registry Annex, bounded actor size, exact sequence, and the operation available for the exact Phase-14 public artifact. Wrong site/actor, skipped Phase 14, tuple/artifact/flag substitution, stale or missing learning authority, unavailable operation, duplicate/out-of-order event, emergency resurrection, reciprocal emergency entitlement, hidden fulfillment/labor/provider reactivation, or queue-to-service conversion all reject before mutation.

A successful civic-docket consequence appends exactly one event for a **27-event** state with objective `act2.relay-civic-docket-complete`. It changes the typed Registry docket operation/artifact, Review Bench trust, and the docket review/accountability flags. Phase-14 Review Bench capacity is unchanged, so the already-paid allocation cannot be double-spent. Campaign DGF1, federation transport, snapshot semantics, RSA/ElGamal/institutional mastery, governance, semantic entities, terminal/TTY foundations, and crypto/security implementation remain unchanged.

## Phase 16: Public Key Lab civic notice / audit index

Phase 16 begins only from the exact **27-event** `act2.relay-civic-docket-complete` state. It does not ask Mira to revisit the Registry docket, Mara to revisit public-resource allocation, or any earlier Relay-17 participant to reopen service, refusal, recovery, interoperability, labor, provider-exit, or closure choices. **Jun Park at the existing Public Key Lab** receives the settled Phase-15 docket operation, local docket artifact, review-admitted flag, and accountability-recorded flag as civic/public-record input only. This is publication and public visibility, not a new cryptographic or mastery mechanic and not provenance-as-entitlement.

The single new transition is `ActTwoPublicNoticeConsequenceCompleted`. It carries the exact retained Phase-6/7/8/9/10/11/12/13/14/15 tuple, artifacts, duty/load/allocation/accountability/docket flags, Jun's existing civic identity, the selected publication operation, and the canonical Phase-5 receipt. `replay_with_learning` reconstructs and revalidates that complete authority chain before any Phase-16 mutation. Phase 15 therefore remains exactly 27 events before the new event.

Phase 16 introduces **no new capacity** and consumes none. It changes only a typed Public Key Lab publication operation/artifact, Meshwright trust, and bounded public-visibility completion flags. Review Bench capacity remains exactly as Phase 15 received it, and the Phase-15 review-admitted/accountability-recorded state is immutable. `notice review` is available only when Phase 15 already admitted a review; `notice index` is available only for an accountability-only docket.

| Exact Phase-15 local civic-docket artifact | Phase-16 operation | Public Key Lab consequence |
|---|---|---|
| `artifact.registry-service-review-docket-admission` | `notice review` | publish one bounded public notice that the already-admitted service review exists; no new admission, funding, fulfillment, or entitlement |
| `artifact.registry-service-queue-accountability-docket` | `notice index` | publish service-load accountability in the civic index only; queue evidence remains record-only |
| `artifact.registry-reroute-mitigation-review-docket-admission` | `notice review` | publish the already-admitted mitigation review while reroute/refusal remains non-fulfillment |
| `artifact.registry-unresolved-accountability-docket` | `notice index` | publish unresolved-load accountability without fulfillment credit or review admission |
| `artifact.registry-nonservice-staging-review-docket-admission` | `notice review` | publish the already-admitted non-service staging review while recovery/portability/export remain non-service |
| `artifact.registry-nonservice-accountability-docket` | `notice index` | publish non-service staging burden as accountability evidence only; no service/labor/provider re-entry |
| `artifact.registry-durable-closure-accountability-docket` | `notice index` | publish durable-closure accountability while closure remains inactive and record-only |

All seven Phase-15 typed artifacts have exactly one publication interpretation. Six are reachable under the current valid resource projection; the non-service staging review admission remains typed but currently unreachable because its valid Phase-14 predecessor requires spare Review Bench capacity that the corresponding prior path does not retain. Phase 16 does not fabricate an impossible history to exercise it. Review-admission artifacts cannot be downgraded/reinterpreted as accountability-only publications, and accountability-only artifacts cannot synthesize review admission.

Application is atomic on a cloned next state and requires the exact 27-event Phase-15 boundary, exact retained Phase-6–15 tuple/artifacts/flags, canonical learning receipt, Jun Park, Public Key Lab, bounded actor size, exact sequence, and the operation available for the exact Phase-15 docket artifact. Wrong site/actor, skipped Phase 15, any retained tuple/artifact/flag substitution, stale or missing learning authority, unavailable operation, duplicate/out-of-order event, emergency resurrection, reciprocal emergency entitlement, hidden fulfillment/service/labor/provider reactivation, or accountability-to-review conversion rejects before mutation.

A successful publication appends exactly one event for a **28-event** state with objective `act2.relay-public-notice-complete`. RSA/ElGamal/institutional mastery, Tidegate, governance, semantic entities, terminal/TTY foundations, campaign DGF1, federation transport, snapshot semantics, capability semantics, and crypto/security implementation remain unchanged.

## Phase 17: Harbor civic watch / public bulletin mirror

Phase 17 begins only from the exact **28-event** `act2.relay-public-notice-complete` state. It does not ask Jun to revise publication or reopen Mira's docket, Mara's public-resource decision, Phase-11 Harbor service coordination, Freehouse reliance, Relay-17 service/recovery, labor, or institutional design. **Imani Cross at the existing Harbor Study Cell**, already established as a Harbor Mutual organizer and public-evidence tutor, receives the exact Phase-16 public-notice operation, local publication artifact, and publication flags as civic-readership input only.

The single new transition is `ActTwoCivicWatchBulletinCompleted`. It carries and revalidates the exact retained Phase-6/7/8/9/10/11/12/13/14/15/16 tuple, artifacts, duty/load/allocation/accountability/docket/publication flags, Imani's existing civic identity, the selected watch operation, and the canonical Phase-5 receipt. `replay_with_learning` reconstructs that full chain before mutation. Phase 16 remains exactly 28 events before the Phase-17 event.

Phase 17 introduces and consumes **no capacity**. Review Bench capacity, Meshwright capacity, and the already-spent/remaining Phase-11 Harbor coordination capacity are unchanged. The only mutable consequence is a typed Harbor civic-watch operation/artifact, one mutually exclusive watch-completed flag, a civic-readership-visible flag, and Harbor Mutual trust. `watch review` is available only for an already-public review notice and acknowledges that the already-admitted review is publicly monitorable; `watch index` is available only for an accountability index and makes that recorded item visible to Harbor's civic readers.

| Exact Phase-16 local publication artifact | Phase-17 operation | Harbor civic-readership consequence |
|---|---|---|
| `artifact.public-key-lab-service-review-notice` | `watch review` | one service review-watch bulletin; existing Phase-15 admission remains sole authority |
| `artifact.public-key-lab-service-accountability-index` | `watch index` | one service-load accountability-watch bulletin; queue evidence remains record-only |
| `artifact.public-key-lab-reroute-mitigation-review-notice` | `watch review` | one mitigation review-watch bulletin while reroute/refusal remains non-fulfillment |
| `artifact.public-key-lab-unresolved-accountability-index` | `watch index` | one unresolved-load accountability-watch bulletin with no fulfillment or review admission |
| `artifact.public-key-lab-nonservice-staging-review-notice` | `watch review` | one already-admitted staging review-watch bulletin while recovery/portability/export stay non-service |
| `artifact.public-key-lab-nonservice-accountability-index` | `watch index` | one non-service accountability-watch bulletin; no service/labor/provider re-entry |
| `artifact.public-key-lab-durable-closure-accountability-index` | `watch index` | one durable-closure accountability-watch bulletin while closure remains inactive/record-only |

All seven typed Phase-16 artifacts have exactly one watch interpretation. Six remain reachable under the current valid resource projection; the non-service staging review notice remains typed but currently unreachable because its Phase-15 predecessor is unreachable without spare Review Bench capacity. Phase 17 does not manufacture that history. A review notice cannot create a second admission, and an accountability index cannot become review, funded service, labor duty, provider entitlement, emergency authority, appeal/recovery reopening, or implicit fulfillment.

Application is atomic on a cloned next state and requires the exact 28-event Phase-16 boundary, exact retained Phase-6–16 tuple/artifacts/flags, canonical learning receipt, Imani Cross, Harbor Study Cell, bounded actor size, exact sequence, and the watch operation available for the exact Phase-16 publication artifact. Wrong site/actor, skipped Phase 16, any tuple/artifact/flag substitution, stale or missing learning authority, unavailable operation, duplicate/out-of-order event, emergency resurrection, reciprocal emergency entitlement, hidden service/labor/provider reactivation, synthetic review, second review admission, or conversion of refusal/reroute/non-service/closure/accountability history into fulfillment rejects before mutation.

A successful civic-watch mirror appends exactly one event for a **29-event** state with objective `act2.relay-civic-watch-complete`. RSA/ElGamal/institutional mastery, Tidegate, governance, semantic entities, terminal/TTY foundations, campaign DGF1, federation transport, snapshot semantics, capability semantics, and crypto/security implementation remain unchanged.

## Phase 18: Charter Freehouse cross-tendency public annotation

Phase 18 begins only from the exact **29-event** `act2.relay-civic-watch-complete` state. The Phase-17 Harbor bulletin remains historical authority and is not rewritten. **Sable Quine at the existing Charter Freehouse**, already established as the Charter League compact drafter who resists making coalition registries default gatekeepers, receives the exact Phase-17 civic-watch operation, local Harbor bulletin artifact, mutually exclusive watch flags, and civic-readership visibility as public-discourse input only. This does not reuse or revise her earlier Phase-10 counterparty/service-reliance decision and does not draft another contract.

The single new transition is `ActTwoPublicAnnotationCompleted`. It carries and revalidates the exact retained Phase-6/7/8/9/10/11/12/13/14/15/16/17 tuple, artifacts, duty/load/allocation/accountability/docket/publication/watch/readership flags, Sable's existing civic identity, the selected annotation operation, and the canonical Phase-5 receipt. `replay_with_learning` reconstructs that full chain before mutation. Phase 17 remains exactly 29 events before the Phase-18 event.

Phase 18 introduces and consumes **no capacity**. Review Bench capacity, Meshwright capacity, Phase-11 Harbor coordination capacity, and Charter League capacity are unchanged. Phase-15 docket state, Phase-16 publication state, and Phase-17 Harbor watch operation/artifact/flags remain unchanged. The only mutable consequence is a typed Charter public-annotation operation/artifact, one mutually exclusive review-annotation/accountability-annotation completion flag, a cross-tendency-public-discourse-visible flag, and bounded Charter League trust. `annotate review` is available only for an already-admitted review-watch bulletin and acknowledges that review while adding a bounded Charter refusal/default-institution note. `annotate index` is available only for an accountability-watch bulletin and makes the recorded item contestable/readable across civic tendencies without converting it into review or service authority.

| Exact Phase-17 Harbor watch artifact | Phase-18 operation | Charter Freehouse public-discourse consequence |
|---|---|---|
| `artifact.harbor-service-review-watch-bulletin` | `annotate review` | `artifact.charter-freehouse-service-review-public-annotation`; acknowledges the existing Phase-15 review while warning that public monitoring must not become a default service gate |
| `artifact.harbor-service-accountability-watch-bulletin` | `annotate index` | `artifact.charter-freehouse-service-accountability-public-annotation`; makes the load/queue record cross-tendency contestable without fulfillment credit or provider entitlement |
| `artifact.harbor-reroute-mitigation-review-watch-bulletin` | `annotate review` | `artifact.charter-freehouse-reroute-mitigation-review-public-annotation`; preserves the existing admitted review while refusal/reroute remains non-fulfillment |
| `artifact.harbor-unresolved-accountability-watch-bulletin` | `annotate index` | `artifact.charter-freehouse-unresolved-accountability-public-annotation`; preserves unresolved load as accountability-only, not service or review admission |
| `artifact.harbor-nonservice-staging-review-watch-bulletin` | `annotate review` | `artifact.charter-freehouse-nonservice-staging-review-public-annotation`; preserves the already-admitted staging review while recovery/portability/export remain non-service |
| `artifact.harbor-nonservice-accountability-watch-bulletin` | `annotate index` | `artifact.charter-freehouse-nonservice-accountability-public-annotation`; preserves the explicit no-service/no-labor/no-provider boundary |
| `artifact.harbor-durable-closure-accountability-watch-bulletin` | `annotate index` | `artifact.charter-freehouse-durable-closure-accountability-public-annotation`; makes closure contestable as a public record while closure remains inactive and cannot become re-entry/service/contract authority |

All seven typed Phase-17 artifacts have exactly one annotation interpretation. Six remain reachable under the current valid resource projection; `artifact.harbor-nonservice-staging-review-watch-bulletin` remains typed but currently unreachable because its valid Phase-16/15 predecessor chain lacks spare Review Bench capacity. Phase 18 does not manufacture that impossible history. Review-watch history cannot create a second review admission, and accountability-watch history cannot synthesize review. Refusal/reroute, recovery/re-entry/portability/export, non-service, provider exit/fresh terms, queue/accountability, and durable-closure history remain non-fulfillment where they were already non-fulfillment.

Application is atomic on a cloned next state and requires the exact 29-event Phase-17 boundary, exact retained Phase-6–17 tuple/artifacts/flags, canonical learning receipt, Sable Quine, Charter Freehouse, bounded actor size, exact sequence, and the annotation operation available for the exact Phase-17 civic-watch artifact. Wrong site/actor, skipped Phase 17, any tuple/artifact/flag substitution, stale or missing learning authority, unavailable operation, duplicate/out-of-order event, emergency resurrection, reciprocal emergency entitlement, hidden service/labor/provider/contract reactivation, synthetic review, second review admission, or conversion of refusal/reroute/non-service/closure/queue/accountability history into implicit fulfillment rejects before mutation.

A successful cross-tendency annotation appends exactly one event for a **30-event** state with objective `act2.relay-cross-tendency-annotation-complete`. RSA/ElGamal/institutional mastery, Tidegate, governance, semantic entities, terminal/TTY foundations, campaign DGF1, federation transport, snapshot semantics, capability semantics, and crypto/security implementation remain unchanged.

## Phase 19: Tidegate public-reasoning acknowledgment / dissent register

Phase 19 begins only from the exact **30-event** `act2.relay-cross-tendency-annotation-complete` state. The Phase-18 Charter annotation remains historical authority and is not rewritten. **Rafi Soren at the existing Tidegate Switchyard**, already established as the Review Bench continuity clerk whose emergency role is explicitly bounded by scope, sunset, and appeal, receives that public annotation only as a civic-record reader. This transition does not exercise the Tidegate emergency desk, reopen the Phase-3 settlement, or treat commentary as an administrative order.

The single new transition is `ActTwoPublicReasoningAcknowledged`. It carries and revalidates the exact retained Phase-6/7/8/9/10/11/12/13/14/15/16/17/18 tuple, all local artifacts, duty/load/allocation/accountability/docket/publication/watch/readership/annotation flags, Sable Quine as the historical Phase-18 annotation actor, Rafi as the Phase-19 reader, the selected public-reasoning operation, and the canonical Phase-5 receipt. `replay_with_learning` reconstructs and revalidates the full chain before mutation. Phase 18 remains exactly 30 events before the Phase-19 event.

Phase 19 introduces and consumes **no capacity**. Review Bench, Meshwright, Charter League, and Phase-11 Harbor coordination capacity remain unchanged; Phase-15 docket, Phase-16 publication, Phase-17 watch, and Phase-18 annotation state remain unchanged. The only mutable consequence is a typed Tidegate public-reasoning operation/artifact, one mutually exclusive review-contestability-acknowledged/accountability-dissent-registered flag, public-reasoning visibility, and bounded Review Bench trust. `acknowledge review` is available only for a Phase-18 review annotation whose Phase-15 review was already admitted; it cannot create a second review. `acknowledge dissent` is available only for an accountability annotation; it records dissent/readability without synthesizing review, entitlement, fulfillment, service, labor, funding, interoperability, emergency, contract, or recovery authority.

| Exact Phase-18 Charter annotation artifact | Phase-19 operation | Tidegate public-reasoning consequence |
|---|---|---|
| `artifact.charter-freehouse-service-review-public-annotation` | `acknowledge review` | `artifact.tidegate-service-review-reasoning-acknowledgment`; existing Phase-15 review remains sole review authority and publicly contestable |
| `artifact.charter-freehouse-service-accountability-public-annotation` | `acknowledge dissent` | `artifact.tidegate-service-accountability-dissent-register`; queue/load accountability remains readable without fulfillment or provider entitlement |
| `artifact.charter-freehouse-reroute-mitigation-review-public-annotation` | `acknowledge review` | `artifact.tidegate-reroute-mitigation-review-reasoning-acknowledgment`; existing review remains contestable while refusal/reroute remains non-fulfillment |
| `artifact.charter-freehouse-unresolved-accountability-public-annotation` | `acknowledge dissent` | `artifact.tidegate-unresolved-accountability-dissent-register`; unresolved load remains accountability-only |
| `artifact.charter-freehouse-nonservice-staging-review-public-annotation` | `acknowledge review` | `artifact.tidegate-nonservice-staging-review-reasoning-acknowledgment`; typed rule preserved although its valid predecessor chain remains unreachable without spare Review Bench capacity |
| `artifact.charter-freehouse-nonservice-accountability-public-annotation` | `acknowledge dissent` | `artifact.tidegate-nonservice-accountability-dissent-register`; explicit no-service/no-labor/no-provider/no-interop boundary remains intact |
| `artifact.charter-freehouse-durable-closure-accountability-public-annotation` | `acknowledge dissent` | `artifact.tidegate-durable-closure-accountability-dissent-register`; closure remains inactive and contestable only as a public record |

All seven typed Phase-18 artifacts have exactly one public-reasoning interpretation. Six remain reachable under the current valid resource projection; `artifact.charter-freehouse-nonservice-staging-review-public-annotation` stays typed but unreachable because its valid predecessor chain lacks Review Bench capacity. Phase 19 does not manufacture that history. Application is atomic on a cloned next state and requires the exact Phase-18 authority, canonical learning receipt, Sable's retained annotation identity, Rafi at Tidegate, bounded actor size, exact sequence, and the one operation available for the exact annotation artifact. Skipped Phase 18, any tuple/artifact/flag substitution, wrong actor/site, stale or missing learning authority, unavailable operation, duplicate/out-of-order event, emergency resurrection, reciprocal emergency entitlement, hidden service/labor/provider/contract/interoperability reactivation, synthetic or second review admission, administrative-order creation, or conversion of refusal/reroute/non-service/closure/queue/accountability history into implicit fulfillment rejects before mutation.

A successful public-reasoning acknowledgment appends exactly one event for a **31-event** state with objective `act2.relay-public-reasoning-acknowledgment-complete`. RSA/ElGamal/institutional mastery, Tidegate settlement/emergency scope, governance, semantic entities, terminal/TTY foundations, campaign DGF1, federation transport, snapshot semantics, capability semantics, and crypto/security implementation remain unchanged.

## Phase 20: Harbor public answerability / deliberative response

Phase 20 begins only from the exact **31-event** `act2.relay-public-reasoning-acknowledgment-complete` state. The Phase-19 Tidegate reasoning record remains historical authority and is not rewritten. **Imani Cross at the existing Harbor Study Cell** receives it solely through her already-authored public-evidence-tutor role. This reuse is intentionally separate from her earlier Phase-11 Harbor coordination and Phase-17 civic-watch roles: Phase 20 neither spends Harbor coordination capacity nor reopens either prior decision.

The single new transition is `ActTwoPublicAnswerabilityResponded`. It carries and revalidates the exact retained Phase-6/7/8/9/10/11/12/13/14/15/16/17/18/19 tuple, all local artifacts, duty/load/allocation/accountability/docket/publication/watch/readership/annotation/public-discourse/public-reasoning flags, Sable Quine and Rafi Soren as historical actors, Imani as the bounded response actor, and the canonical Phase-5 receipt. `replay_with_learning` reconstructs that entire chain before mutation. Phase 19 remains exactly 31 events before the Phase-20 event.

Phase 20 introduces and consumes **zero capacity**. Review Bench, Meshwright, Charter League, Harbor Mutual, Phase-11 Harbor coordination, and Tidegate relief/loading capacities remain unchanged. Phase-15 docket, Phase-16 publication, Phase-17 watch, Phase-18 annotation, and Phase-19 reasoning state remain unchanged. The only mutable consequence is a typed Harbor answerability operation/artifact, one mutually exclusive review-answerability-replied/dissent-civic-memory-recorded flag, public-answerability visibility, and bounded Harbor Mutual trust.

| Exact Phase-19 Tidegate reasoning artifact | Phase-20 operation | Harbor answerability consequence |
|---|---|---|
| `artifact.tidegate-service-review-reasoning-acknowledgment` | `answerability review` | `artifact.harbor-service-review-answerability-reply`; the already-admitted Phase-15 review remains publicly answerable without another admission or decision order |
| `artifact.tidegate-service-accountability-dissent-register` | `answerability dissent` | `artifact.harbor-service-accountability-civic-memory`; dissent stays contextualized/challengeable without fulfillment or provider entitlement |
| `artifact.tidegate-reroute-mitigation-review-reasoning-acknowledgment` | `answerability review` | `artifact.harbor-reroute-mitigation-review-answerability-reply`; refusal/reroute remains non-fulfillment and no body is ordered to decide again |
| `artifact.tidegate-unresolved-accountability-dissent-register` | `answerability dissent` | `artifact.harbor-unresolved-accountability-civic-memory`; unresolved load remains accountability-only civic memory |
| `artifact.tidegate-nonservice-staging-review-reasoning-acknowledgment` | `answerability review` | `artifact.harbor-nonservice-staging-review-answerability-reply`; typed rule preserved while its valid predecessor chain remains unreachable without spare Review Bench capacity |
| `artifact.tidegate-nonservice-accountability-dissent-register` | `answerability dissent` | `artifact.harbor-nonservice-accountability-civic-memory`; explicit no-service/no-labor/no-provider/no-contract/no-interop boundary remains intact |
| `artifact.tidegate-durable-closure-accountability-dissent-register` | `answerability dissent` | `artifact.harbor-durable-closure-accountability-civic-memory`; closure remains inactive and challengeable only as civic memory |

All seven typed Phase-19 artifacts have exactly one Phase-20 interpretation. Six are reachable under the existing valid projection; `artifact.tidegate-nonservice-staging-review-reasoning-acknowledgment` remains typed but unreachable because its valid predecessor chain lacks Review Bench capacity. Phase 20 does not manufacture that impossible history. Review-contestability history cannot create a second review admission or adjudication; dissent history cannot synthesize review, appeal, entitlement, fulfillment, allocation/funding, labor/provider/contract/interoperability authority, emergency power, implementation, or an administrative order.

Application is atomic on a cloned next state and requires the exact 31-event Phase-19 boundary, exact retained Phase-6–19 tuple/artifacts/flags, canonical learning receipt, retained Sable/Rafi historical identities, Imani Cross at the Harbor Study Cell, bounded actor size, exact sequence, and the one answerability operation available for the exact Phase-19 artifact. Skipped Phase 19, tuple/artifact/flag substitution, wrong actor/site, stale or missing learning authority, unavailable operation, duplicate/out-of-order event, emergency resurrection, reciprocal emergency entitlement, hidden allocation/funding/service/labor/provider/contract/interoperability reactivation, synthetic/second review admission, administrative-order synthesis, or conversion of refusal/reroute/non-service/closure/queue/accountability/dissent history into fulfillment rejects before mutation.

A successful answerability response appends exactly one event for a **32-event** state with objective `act2.relay-public-answerability-complete`. RSA/ElGamal/institutional mastery, Tidegate settlement/emergency scope, governance, semantic entities, terminal/TTY foundations, campaign DGF1, federation transport, snapshot semantics, capability semantics, and crypto/security implementation remain unchanged.

## Phase 21: Breakwater civic synthesis / public teaching

Phase 21 begins only from the exact **32-event** `act2.relay-public-answerability-complete` state. The Phase-20 Harbor answerability record remains historical authority and is not rewritten. **Mara Keene at the existing Breakwater Forum** receives it only through the inspectable-trail function already authored into her `Breakwater ordinary-review convenor` role. The role's ordinary-review, admission, and resource authority remains unexercised; her Review Bench affiliation is not exercised as admission, rehearing, reconsideration, adjudication, or implementation authority; Phase 15 remains the sole review-admission event.

The single new transition is `ActTwoCivicSynthesisRecorded`. It carries and revalidates the exact retained Phase-6/7/8/9/10/11/12/13/14/15/16/17/18/19/20 tuple, every prior local artifact and mutually exclusive duty/load/allocation/accountability/docket/publication/watch/readership/annotation/public-discourse/public-reasoning/public-answerability flag, Sable Quine, Rafi Soren, and Imani Cross as historical actors, Mara as the bounded synthesis actor, and the canonical Phase-5 learning receipt. `replay_with_learning` reconstructs and validates the entire retained chain before the cloned next state can mutate. Phase 20 remains exactly 32 events before the Phase-21 event.

Phase 21 consumes **zero capacity** and changes **zero faction trust**. Review Bench, Meshwright, Charter League, Harbor Mutual, Phase-11 Harbor coordination, Tidegate relief/loading, the Phase-15 docket, Phase-16 publication, Phase-17 watch, Phase-18 annotation, Phase-19 reasoning, and Phase-20 answerability state remain exactly unchanged. The only Phase-21 mutation is the typed civic-synthesis operation/artifact, one mutually exclusive `review_answerability_synthesized` / `dissent_context_taught` flag, and `public_civic_synthesis_visible`.

| Exact Phase-20 Harbor answerability artifact | Phase-21 operation | Breakwater civic teaching/synthesis consequence |
|---|---|---|
| `artifact.harbor-service-review-answerability-reply` | `synthesize review` | `artifact.breakwater-service-review-civic-synthesis`; explains that the already-admitted review remains answerable to reasons and publicly contestable without rehearing, readmission, or implementation |
| `artifact.harbor-service-accountability-civic-memory` | `synthesize dissent` | `artifact.breakwater-service-accountability-civic-context`; keeps service-load dissent receivable/challengeable without fulfillment, provider entitlement, or policy direction |
| `artifact.harbor-reroute-mitigation-review-answerability-reply` | `synthesize review` | `artifact.breakwater-reroute-mitigation-review-civic-synthesis`; preserves refusal/reroute as non-fulfillment while explaining the existing review's public answerability |
| `artifact.harbor-unresolved-accountability-civic-memory` | `synthesize dissent` | `artifact.breakwater-unresolved-accountability-civic-context`; teaches unresolved-load context without review, allocation, service, labor, entitlement, or administrative authority |
| `artifact.harbor-nonservice-staging-review-answerability-reply` | `synthesize review` | `artifact.breakwater-nonservice-staging-review-civic-synthesis`; typed rule retained although its valid predecessor chain remains unreachable without Review Bench capacity |
| `artifact.harbor-nonservice-accountability-civic-memory` | `synthesize dissent` | `artifact.breakwater-nonservice-accountability-civic-context`; preserves explicit no-service/no-labor/no-provider/no-contract/no-interoperability boundaries |
| `artifact.harbor-durable-closure-accountability-civic-memory` | `synthesize dissent` | `artifact.breakwater-durable-closure-accountability-civic-context`; keeps durable closure inactive while teaching why the dissent remains a challengeable public record |

All seven typed Phase-20 artifacts have exactly one Phase-21 interpretation. Six remain reachable under the valid campaign projection; `artifact.harbor-nonservice-staging-review-answerability-reply` remains typed but unreachable because its valid predecessor chain lacks Review Bench capacity. Phase 21 does not manufacture that impossible history. Review-answerability history cannot become a second review, adjudication, implementation, or administrative order; dissent civic-memory history cannot become review, appeal, entitlement, fulfillment, allocation/funding, service, labor/provider/contract/interoperability authority, or emergency power.

"Public teaching" is campaign-local civic discourse only. The Phase-21 transition creates no `LearningEvent`, mastery XP/confidence, knowledge receipt, cryptographic proof, DGF1 kind, federation transport semantic, or snapshot semantic. Application is atomic and requires the exact 32-event Phase-20 boundary, exact Phase-6–20 tuple/artifacts/flags, canonical learning authority, retained Sable/Rafi/Imani historical identities, Mara's typed Breakwater role, bounded actor size, exact sequence/site, and the one operation available for the exact Phase-20 artifact. Skips, tuple substitutions, unavailable operations, stale/missing learning authority, off-site or malformed actors, duplicate/out-of-order events, emergency resurrection, implicit service/fulfillment/labor/provider/contract/interoperability reactivation, synthetic review/appeal, second review admission, adjudication/implementation, administrative-order synthesis, learning/mastery reward synthesis, or cryptographic-proof synthesis reject before mutation.

A successful civic synthesis appends exactly one event for a **33-event** state with objective `act2.relay-civic-synthesis-complete`. RSA/ElGamal/institutional mastery, all prior campaign capacities and faction standings, Tidegate settlement/emergency scope, governance, semantic entities, terminal/TTY foundations, campaign DGF1, federation transport, snapshot semantics, capability semantics, and crypto/security implementation remain unchanged.

## Campaign commands through Phase 21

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
hearing reviewed|recovery
relay fulfill|recover
counterparty rely|decline
harbor coordinate|reroute
interop route|record
labor staff|record
public allocate|record
docket admit|record
notice review|index
watch review|index
annotate review|index
acknowledge review|dissent
answerability review|dissent
synthesize review|dissent
compact night-loop-pass|mutual-appeal-compact
compact accept|refuse <compact-id>
branch harbor|charter
factions
quest institutional
answer <reasoning> [confidence=N]
```

These coexist with existing movement, mastery, public-key quests, semantic entities, governance, builder, and federation behavior. No existing public command was removed.

## Replay and failure semantics

Phases 1–4 preserve the original campaign event meanings through `ActTwoEntered` and `ActTwoReviewCommitted`. Phase 5 appends the provenance-bearing `ActTwoKnowledgeReceiptRecorded`; Phases 6–21 append exactly one typed event each through `ActTwoCivicSynthesisRecorded`. Histories through the Phase-4 boundary still replay with `CampaignState::replay`; histories containing the Phase-5–21 learning receipt require `CampaignState::replay_with_learning`, which reconstructs the exact campaign/faction/contract/argument/Tidegate/Breakwater/institutional/handoff/hearing/implementation/counterparty/Harbor/civic-settlement/labor-settlement/public-resource/civic-docket/public-notice/civic-watch/public-annotation/public-reasoning/public-answerability/civic-synthesis projection while revalidating external learning/mastery provenance. Duplicate sequence numbers, out-of-order events, overlong actors, wrong dialogue answers, off-site interactions, skipped prerequisites, fabricated or mismatched receipts, mismatched Phase-6/7/8/9/10/11/12/13/14/15/16/17/18/19/20 tuples, substituted historical artifacts or flags, unavailable operations/resources, emergency-authority resurrection, hidden fulfillment/service/labor/provider/contract/interoperability reactivation interpretations, accountability-to-review conversion, second review admission, adjudication/implementation synthesis, administrative-order creation, learning/mastery reward synthesis, cryptographic-proof synthesis, and duplicate Phase-9/10/11/12/13/14/15/16/17/18/19/20/21 events all fail before authoritative mutation. Capacity/trust/counter updates occur only on the cloned next state after every precondition passes; Phase 21 changes none of them.

The public `Game` still adds Act-I rewards only after `CampaignState::commit_branch` succeeds, which prevents duplicate reward farming. Tidegate adds no player-resource reward; its visible consequence is the selected faction-capacity cost plus bounded relief/action/exception counters.

The campaign stores the original nonzero Act-I learning cursor only after `Game` proves the RSA/ElGamal/mastery gate using existing `CryptoQuestState` and canonical `MasteryState`. Phase 5 adds the separately typed institutional receipt only after canonical learning/mastery replay proves its provenance. Neither receipt duplicates learning-state authority, and Phase 5 still allocates no campaign DGF1 tag or campaign snapshot field.

## Remaining architecture/content gaps after Phase 21

Relay-17 now has an institutional-design → handoff → public-accountability → ordinary implementation → independent-counterparty-reliance → Harbor downstream-obligation → Tidegate civic-settlement → Tidegate shift-loading → Breakwater public-resource/accountability → Registry civic-docket → Public Key Lab civic-publication → Harbor civic-watch/public-bulletin → Charter Freehouse cross-tendency public-annotation → Tidegate public-reasoning acknowledgment/dissent-register → Harbor public-answerability/civic-memory → Breakwater civic-synthesis/public-teaching chain. Every Phase-20 answerability artifact has exactly one bounded Phase-21 interpretation: review replies yield civic synthesis while Phase 15 stays the sole review authority; dissent civic-memory records yield public context/teaching without synthesizing adjudication, implementation, review, appeal, fulfillment, service, labor, provider, contract, interoperability, funding, emergency, administrative, learning/mastery, or cryptographic authority. Durable closure remains inactive and record-only.

The local Relay-17 consequence program is now intentionally complete at this boundary: the chain has progressed from decision authority through implementation/accountability/public reasoning/answerability into non-decisional public synthesis without needing another acknowledgment synonym or hidden authority escalation. A future local campaign phase should begin only from a genuinely new campaign objective with independently justified mechanics rather than extending this consequence chain mechanically.

Campaign federation/snapshot authority remains deliberately deferred and separately owned. Phase 21 changes no federation source, wire semantics, campaign DGF1 kind, capability semantic, or snapshot projection. Any future campaign-federation work must coordinate separately with `dialectic-grid-federation` and justify an explicit versioned campaign semantic kind/projection rather than silently reusing spare transport capacity.
