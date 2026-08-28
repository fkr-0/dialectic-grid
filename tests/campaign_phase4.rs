use std::collections::{BTreeSet, VecDeque};

use dialectic_grid::campaign::{
    campaign_location, CampaignContractId, CampaignEvent, CampaignEventKind, CampaignLocationId,
    CampaignObjectiveId, CampaignState, EvidenceId, FactionId, InferenceVerdict,
    VoluntaryContractDecision, VoluntaryContractState, MAX_CAMPAIGN_EVENTS, PUBLIC_KEY_LAB_COORD,
};
use dialectic_grid::campaign_content::{
    act_two_actor_definition, actor_definition, branch_definition, validate_act_two_content,
    ActOneBranchId, ActTwoActorId, ActTwoAlignmentId, ActTwoReviewChoiceId, DialogueChoiceId,
    NamedActorId, PhaseThreeBargainChoiceId, PhaseThreeResolutionId, PhaseThreeScopeChoiceId,
    PostActOneActorId, ACT_TWO_ACTORS, ACT_TWO_REVIEW_CHOICES, BREAKWATER_FORUM,
    TIDEGATE_SWITCHYARD,
};
use dialectic_grid::command::parse;
use dialectic_grid::federation::{MAX_ACTOR_BYTES, MAX_HISTORY_EVENTS};
use dialectic_grid::world::{Coord, World};
use dialectic_grid::Game;

const _: () = assert!(MAX_CAMPAIGN_EVENTS <= MAX_HISTORY_EVENTS);
const _: () = assert!(dialectic_grid::MAX_CAMPAIGN_ACTOR_BYTES == MAX_ACTOR_BYTES);

fn phase_one_complete() -> CampaignState {
    let registry = campaign_location(CampaignLocationId::ContractRegistry).coord;
    let harbor = campaign_location(CampaignLocationId::HarborStudyCell).coord;
    let mut state = CampaignState::starter();
    state
        .inspect_contract("local-player", registry, CampaignContractId::BasicAccess)
        .unwrap();
    state
        .sign_contract("local-player", registry, CampaignContractId::BasicAccess)
        .unwrap();
    state
        .classify_inference(
            "local-player",
            registry,
            dialectic_grid::ArgumentId::SignatureImpliesConsent,
            InferenceVerdict::Invalid,
        )
        .unwrap();
    state
        .verify_evidence(
            "local-player",
            PUBLIC_KEY_LAB_COORD,
            EvidenceId::ExceptionNotice07,
        )
        .unwrap();
    state
        .present_evidence("local-player", harbor, EvidenceId::ExceptionNotice07)
        .unwrap();
    state
}

fn act_one_complete(branch: ActOneBranchId, decision: VoluntaryContractDecision) -> CampaignState {
    let mut state = phase_one_complete();
    let mira = actor_definition(NamedActorId::MiraVoss);
    state
        .meet_actor(
            NamedActorId::MiraVoss,
            "local-player",
            mira.location.coord(),
        )
        .unwrap();
    state
        .resolve_registry_dialogue(
            "local-player",
            mira.location.coord(),
            DialogueChoiceId::SeparateCredentialFromEligibility,
        )
        .unwrap();
    let jun = actor_definition(NamedActorId::JunPark);
    state
        .record_knowledge_gate("local-player", jun.location.coord(), 11)
        .unwrap();
    let definition = branch_definition(branch);
    state
        .inspect_voluntary_contract(
            "local-player",
            definition.location.coord(),
            definition.contract,
        )
        .unwrap();
    state
        .decide_voluntary_contract(
            "local-player",
            definition.location.coord(),
            definition.contract,
            decision,
        )
        .unwrap();
    state
        .commit_branch("local-player", definition.location.coord(), branch)
        .unwrap();
    state
}

fn tidegate_complete(
    branch: ActOneBranchId,
    decision: VoluntaryContractDecision,
    resolution: PhaseThreeResolutionId,
) -> CampaignState {
    let mut state = act_one_complete(branch, decision);
    state
        .enter_post_act_one(
            PostActOneActorId::RafiSoren,
            "local-player",
            TIDEGATE_SWITCHYARD.coord,
        )
        .unwrap();
    state
        .resolve_phase_three_scope(
            "local-player",
            TIDEGATE_SWITCHYARD.coord,
            PhaseThreeScopeChoiceId::BoundScopeSunsetAppeal,
        )
        .unwrap();
    state
        .resolve_phase_three_bargain(
            "local-player",
            TIDEGATE_SWITCHYARD.coord,
            match resolution {
                PhaseThreeResolutionId::MutualCapacityReserve => {
                    PhaseThreeBargainChoiceId::MutualReserve
                }
                PhaseThreeResolutionId::SunsetInteroperableWaiver => {
                    PhaseThreeBargainChoiceId::SunsetWaiver
                }
            },
        )
        .unwrap();
    assert_eq!(state.events().len(), 14);
    assert_eq!(
        state.current_objective(),
        CampaignObjectiveId::TidegateDisputeComplete
    );
    state
}

fn route_exists(world: &World, start: Coord, goal: Coord) -> bool {
    if !world.is_passable(start) || !world.is_passable(goal) {
        return false;
    }
    let mut queue = VecDeque::from([start]);
    let mut seen = BTreeSet::from([start]);
    while let Some(coord) = queue.pop_front() {
        if coord == goal {
            return true;
        }
        for next in [
            coord.offset(0, -1),
            coord.offset(-1, 0),
            coord.offset(1, 0),
            coord.offset(0, 1),
        ] {
            if world.is_passable(next) && seen.insert(next) {
                queue.push_back(next);
            }
        }
    }
    false
}

#[test]
fn breakwater_content_is_reachable_bounded_and_uses_a_new_non_philosopher_actor() {
    validate_act_two_content().expect("canonical Act-II Breakwater content validates");
    let world = World::starter();
    assert!(world.is_passable(BREAKWATER_FORUM.coord));
    assert!(route_exists(
        &world,
        TIDEGATE_SWITCHYARD.coord,
        BREAKWATER_FORUM.coord,
    ));
    assert_eq!(ACT_TWO_ACTORS.len(), 1);
    assert_eq!(ACT_TWO_REVIEW_CHOICES.len(), 2);
    let mara = act_two_actor_definition(ActTwoActorId::MaraKeene);
    assert_eq!(mara.name, "Mara Keene");
    assert!(!mara.motivation.is_empty());
    assert!(!mara.disagreement.is_empty());
    for philosopher in ["Schmitt", "Rand", "Marx", "Sartre", "Camus"] {
        assert!(!mara.name.contains(philosopher));
    }

    // Compile-time assertions above keep campaign replay below the Phase-1
    // federation journal bound and share the 64-byte actor ceiling. Campaign
    // still has no DGF1 kind tag; this is readiness evidence, not a hidden wire extension.
}

#[test]
fn breakwater_records_all_branch_settlement_combinations_and_ticks_only_the_chosen_mechanism() {
    let mut reactions = BTreeSet::new();
    for (branch, decision, expected_alignment) in [
        (
            ActOneBranchId::HarborPublicLedger,
            VoluntaryContractDecision::Accept,
            ActTwoAlignmentId::HarborLed,
        ),
        (
            ActOneBranchId::CharterCounterCompact,
            VoluntaryContractDecision::Refuse,
            ActTwoAlignmentId::CharterLed,
        ),
    ] {
        for resolution in [
            PhaseThreeResolutionId::MutualCapacityReserve,
            PhaseThreeResolutionId::SunsetInteroperableWaiver,
        ] {
            let mut state = tidegate_complete(branch, decision, resolution);
            assert_eq!(
                state.branch_contract_state(),
                Some(match decision {
                    VoluntaryContractDecision::Accept => VoluntaryContractState::Accepted,
                    VoluntaryContractDecision::Refuse => VoluntaryContractState::Refused,
                })
            );
            state
                .enter_act_two(
                    ActTwoActorId::MaraKeene,
                    "local-player",
                    BREAKWATER_FORUM.coord,
                )
                .unwrap();
            assert_eq!(state.events().len(), 15);
            assert_eq!(state.act_two_alignment(), Some(expected_alignment));
            assert_eq!(
                state.current_objective(),
                CampaignObjectiveId::ResolveBreakwaterReview
            );
            match resolution {
                PhaseThreeResolutionId::MutualCapacityReserve => {
                    assert_eq!(state.phase_three_collective_action_window(), 1);
                    assert_eq!(state.phase_three_exception_ticks(), 0);
                }
                PhaseThreeResolutionId::SunsetInteroperableWaiver => {
                    assert_eq!(state.phase_three_collective_action_window(), 0);
                    assert_eq!(state.phase_three_exception_ticks(), 1);
                }
            }
            let consequence = state.breakwater_consequence_summary();
            assert!(consequence.contains("registry-scope=credential-authenticity-not-eligibility"));
            assert!(consequence.contains(branch.key()));
            assert!(consequence.contains(expected_alignment.key()));
            assert!(consequence.contains(resolution.key()));
            reactions.insert(state.breakwater_actor_reaction());
            assert_eq!(CampaignState::replay(state.events()).unwrap(), state);
        }
    }
    assert_eq!(
        reactions.len(),
        4,
        "each alignment × settlement needs its own authored reaction"
    );
}

#[test]
fn review_mandates_reward_alignment_without_collapsing_faction_dimensions_and_replay_exactly() {
    let mut harbor = tidegate_complete(
        ActOneBranchId::HarborPublicLedger,
        VoluntaryContractDecision::Accept,
        PhaseThreeResolutionId::MutualCapacityReserve,
    );
    harbor
        .enter_act_two(
            ActTwoActorId::MaraKeene,
            "local-player",
            BREAKWATER_FORUM.coord,
        )
        .unwrap();
    harbor
        .commit_act_two_review(
            "local-player",
            BREAKWATER_FORUM.coord,
            ActTwoReviewChoiceId::PublicAuditSunset,
        )
        .unwrap();
    assert_eq!(harbor.events().len(), 16);
    assert_eq!(
        harbor.current_objective(),
        CampaignObjectiveId::BreakwaterReviewComplete
    );
    assert_eq!(
        harbor.faction(FactionId::HarborMutual).trust_basis_points,
        2_600
    );
    assert_eq!(
        harbor.faction(FactionId::ReviewBench).trust_basis_points,
        700
    );
    assert_eq!(
        harbor.faction(FactionId::CharterLeague).trust_basis_points,
        0
    );
    assert_eq!(CampaignState::replay(harbor.events()).unwrap(), harbor);

    let mut charter = tidegate_complete(
        ActOneBranchId::CharterCounterCompact,
        VoluntaryContractDecision::Refuse,
        PhaseThreeResolutionId::SunsetInteroperableWaiver,
    );
    charter
        .enter_act_two(
            ActTwoActorId::MaraKeene,
            "local-player",
            BREAKWATER_FORUM.coord,
        )
        .unwrap();
    charter
        .commit_act_two_review(
            "local-player",
            BREAKWATER_FORUM.coord,
            ActTwoReviewChoiceId::ReciprocalExitGuarantee,
        )
        .unwrap();
    assert_eq!(charter.events().len(), 16);
    assert_eq!(
        charter.faction(FactionId::CharterLeague).trust_basis_points,
        1_700
    );
    assert_eq!(
        charter.faction(FactionId::Meshwrights).trust_basis_points,
        800
    );
    assert_eq!(
        charter.faction(FactionId::HarborMutual).trust_basis_points,
        1_200
    );
    assert_eq!(CampaignState::replay(charter.events()).unwrap(), charter);

    assert_ne!(harbor.act_two_alignment(), charter.act_two_alignment());
    assert_ne!(harbor.act_two_review(), charter.act_two_review());
    assert_ne!(
        harbor.faction(FactionId::ReviewBench),
        charter.faction(FactionId::ReviewBench)
    );
}

#[test]
fn breakwater_events_reject_skip_wrong_location_duplicate_and_oversized_actor_atomically() {
    let mut state = tidegate_complete(
        ActOneBranchId::HarborPublicLedger,
        VoluntaryContractDecision::Accept,
        PhaseThreeResolutionId::MutualCapacityReserve,
    );
    let before = state.clone();
    let next_sequence = state.last_event_sequence() + 1;

    let skipped_entry = CampaignEvent {
        event_sequence: next_sequence,
        actor: "local-player".into(),
        actor_coord: BREAKWATER_FORUM.coord,
        kind: CampaignEventKind::ActTwoReviewCommitted {
            choice: ActTwoReviewChoiceId::PublicAuditSunset,
        },
    };
    assert!(state.apply_event(&skipped_entry).is_err());
    assert_eq!(state, before);

    let wrong_location = CampaignEvent {
        event_sequence: next_sequence,
        actor: "local-player".into(),
        actor_coord: Coord::new(1, 1),
        kind: CampaignEventKind::ActTwoEntered {
            actor: ActTwoActorId::MaraKeene,
        },
    };
    assert!(state.apply_event(&wrong_location).is_err());
    assert_eq!(state, before);

    let oversized_actor = CampaignEvent {
        event_sequence: next_sequence,
        actor: "x".repeat(dialectic_grid::MAX_CAMPAIGN_ACTOR_BYTES + 1),
        actor_coord: BREAKWATER_FORUM.coord,
        kind: CampaignEventKind::ActTwoEntered {
            actor: ActTwoActorId::MaraKeene,
        },
    };
    assert!(state.apply_event(&oversized_actor).is_err());
    assert_eq!(state, before);

    let valid_entry = CampaignEvent {
        event_sequence: next_sequence,
        actor: "local-player".into(),
        actor_coord: BREAKWATER_FORUM.coord,
        kind: CampaignEventKind::ActTwoEntered {
            actor: ActTwoActorId::MaraKeene,
        },
    };
    state.apply_event(&valid_entry).unwrap();
    let after_entry = state.clone();
    assert!(state.apply_event(&valid_entry).is_err());
    assert_eq!(state, after_entry);

    let wrong_review_location = CampaignEvent {
        event_sequence: state.last_event_sequence() + 1,
        actor: "local-player".into(),
        actor_coord: Coord::new(1, 1),
        kind: CampaignEventKind::ActTwoReviewCommitted {
            choice: ActTwoReviewChoiceId::ReciprocalExitGuarantee,
        },
    };
    assert!(state.apply_event(&wrong_review_location).is_err());
    assert_eq!(state, after_entry);
}

#[test]
fn public_game_commands_surface_compact_alignment_and_tidegate_consequences() {
    let mut game = Game::starter();
    game.campaign = tidegate_complete(
        ActOneBranchId::CharterCounterCompact,
        VoluntaryContractDecision::Refuse,
        PhaseThreeResolutionId::SunsetInteroperableWaiver,
    );
    game.player.pos = BREAKWATER_FORUM.coord;

    assert!(!game.execute(parse("talk mara").unwrap()));
    for expected in [
        "MARA KEENE:",
        "alignment.charter-led",
        "branch.charter-counter-compact",
        "branch-compact=refused-without-civic-penalty",
        "resolution.sunset-interoperable-waiver",
        "exception-ticks=1",
        "whether a successful exception will really sunset",
        "ORDINARY REVIEW",
    ] {
        assert!(
            game.status.contains(expected),
            "missing {expected:?}: {}",
            game.status
        );
    }

    assert!(!game.execute(parse("mandate breakwater exit").unwrap()));
    assert!(game.status.contains("BREAKWATER REVIEW COMMITTED"));
    assert!(game.status.contains("choice.reciprocal-exit-guarantee"));
    assert_eq!(
        game.campaign.current_objective(),
        CampaignObjectiveId::BreakwaterReviewComplete
    );
    assert_eq!(
        CampaignState::replay(game.campaign.events()).unwrap(),
        game.campaign
    );
}
