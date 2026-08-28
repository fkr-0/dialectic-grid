use std::collections::{BTreeSet, VecDeque};

use dialectic_grid::campaign::{
    campaign_location, CampaignContractId, CampaignEvent, CampaignEventKind, CampaignLocationId,
    CampaignObjectiveId, CampaignState, EvidenceId, FactionId, InferenceVerdict,
    VoluntaryContractDecision, PUBLIC_KEY_LAB_COORD,
};
use dialectic_grid::campaign_content::{
    actor_definition, branch_definition, phase_three_resolution, validate_phase_three_content,
    ActOneBranchId, DialogueChoiceId, NamedActorId, PhaseThreeBargainChoiceId,
    PhaseThreeCapacityCost, PhaseThreeResolutionId, PhaseThreeScopeChoiceId, PostActOneActorId,
    PHASE_THREE_BARGAIN_DIALOGUE, PHASE_THREE_EVIDENCE, PHASE_THREE_SCOPE_DIALOGUE,
    POST_ACT_ONE_ACTORS, TIDEGATE_SWITCHYARD,
};
use dialectic_grid::world::{Coord, World};

fn phase1_complete() -> CampaignState {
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

fn act_one_complete(branch: ActOneBranchId) -> CampaignState {
    let mut state = phase1_complete();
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
    let coord = definition.location.coord();
    state
        .inspect_voluntary_contract("local-player", coord, definition.contract)
        .unwrap();
    let decision = match branch {
        ActOneBranchId::HarborPublicLedger => VoluntaryContractDecision::Accept,
        ActOneBranchId::CharterCounterCompact => VoluntaryContractDecision::Refuse,
    };
    state
        .decide_voluntary_contract("local-player", coord, definition.contract, decision)
        .unwrap();
    state.commit_branch("local-player", coord, branch).unwrap();
    assert_eq!(state.events().len(), 11);
    assert_eq!(
        state.current_objective(),
        CampaignObjectiveId::ActOneComplete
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
fn tidegate_content_is_reachable_structured_bounded_and_not_philosopher_cosplay() {
    validate_phase_three_content().expect("canonical Phase-3 content validates");

    let world = World::starter();
    assert!(world.is_passable(TIDEGATE_SWITCHYARD.coord));
    for branch in [
        ActOneBranchId::HarborPublicLedger,
        ActOneBranchId::CharterCounterCompact,
    ] {
        assert!(route_exists(
            &world,
            branch_definition(branch).location.coord(),
            TIDEGATE_SWITCHYARD.coord,
        ));
    }

    assert_eq!(POST_ACT_ONE_ACTORS.len(), 3);
    for actor in POST_ACT_ONE_ACTORS {
        assert!(!actor.motivation.is_empty());
        assert!(!actor.disagreement.is_empty());
        for philosopher in ["Schmitt", "Rand", "Marx", "Sartre", "Camus"] {
            assert!(!actor.name.contains(philosopher));
        }
    }

    assert!(PHASE_THREE_SCOPE_DIALOGUE.premises.len() >= 2);
    assert!(PHASE_THREE_SCOPE_DIALOGUE.evidence.len() >= 2);
    assert!(PHASE_THREE_BARGAIN_DIALOGUE.premises.len() >= 2);
    assert!(PHASE_THREE_BARGAIN_DIALOGUE.evidence.len() >= 2);
    assert_eq!(
        PHASE_THREE_BARGAIN_DIALOGUE
            .choices
            .iter()
            .filter(|choice| choice.resolution.is_some())
            .count(),
        2,
    );

    assert!(PHASE_THREE_EVIDENCE[0]
        .does_not_establish
        .contains("legitimate"));
    assert!(PHASE_THREE_EVIDENCE[1]
        .supports
        .contains("worker-controlled capacity"));
    assert!(PHASE_THREE_EVIDENCE[2]
        .does_not_establish
        .contains("consent"));

    let reserve = phase_three_resolution(PhaseThreeResolutionId::MutualCapacityReserve);
    let waiver = phase_three_resolution(PhaseThreeResolutionId::SunsetInteroperableWaiver);
    assert_ne!(reserve.capacity_cost, waiver.capacity_cost);
    assert_ne!(reserve.relief_capacity, waiver.relief_capacity);
    assert_eq!(reserve.collective_action_window, 2);
    assert_eq!(reserve.temporary_exception_ticks, 0);
    assert_eq!(waiver.collective_action_window, 0);
    assert_eq!(waiver.temporary_exception_ticks, 2);
    assert_eq!(
        reserve.capacity_cost,
        PhaseThreeCapacityCost::ActOneCoalition(1)
    );
    assert_eq!(waiver.capacity_cost, PhaseThreeCapacityCost::Meshwrights(1));
}

#[test]
fn wrong_answers_retry_without_mutation_and_two_defensible_settlements_pay_different_costs() {
    let mut state = act_one_complete(ActOneBranchId::HarborPublicLedger);
    state
        .enter_post_act_one(
            PostActOneActorId::RafiSoren,
            "local-player",
            TIDEGATE_SWITCHYARD.coord,
        )
        .unwrap();
    assert_eq!(state.events().len(), 12);
    assert_eq!(
        state.current_objective(),
        CampaignObjectiveId::ChallengeEmergencyScope
    );

    let before_wrong_scope = state.clone();
    let error = state
        .resolve_phase_three_scope(
            "local-player",
            TIDEGATE_SWITCHYARD.coord,
            PhaseThreeScopeChoiceId::RejectAuthenticityBecauseUnjust,
        )
        .unwrap_err();
    assert!(error.to_string().contains("record authenticity"));
    assert_eq!(state, before_wrong_scope);

    state
        .resolve_phase_three_scope(
            "local-player",
            TIDEGATE_SWITCHYARD.coord,
            PhaseThreeScopeChoiceId::BoundScopeSunsetAppeal,
        )
        .unwrap();
    assert_eq!(state.events().len(), 13);
    assert_eq!(
        state.current_objective(),
        CampaignObjectiveId::ResolveTidegateBargain
    );

    let before_wrong_bargain = state.clone();
    let error = state
        .resolve_phase_three_bargain(
            "local-player",
            TIDEGATE_SWITCHYARD.coord,
            PhaseThreeBargainChoiceId::PermanentEmergencyControl,
        )
        .unwrap_err();
    assert!(error
        .to_string()
        .contains("not a bounded Tidegate settlement"));
    assert_eq!(state, before_wrong_bargain);

    let mut reserve = state.clone();
    let mut waiver = state;
    reserve
        .resolve_phase_three_bargain(
            "local-player",
            TIDEGATE_SWITCHYARD.coord,
            PhaseThreeBargainChoiceId::MutualReserve,
        )
        .unwrap();
    waiver
        .resolve_phase_three_bargain(
            "local-player",
            TIDEGATE_SWITCHYARD.coord,
            PhaseThreeBargainChoiceId::SunsetWaiver,
        )
        .unwrap();

    assert_eq!(
        reserve.phase_three_resolution(),
        Some(PhaseThreeResolutionId::MutualCapacityReserve)
    );
    assert_eq!(reserve.faction(FactionId::HarborMutual).capacity, 1);
    assert_eq!(reserve.faction(FactionId::Meshwrights).capacity, 1);
    assert_eq!(reserve.phase_three_relief_capacity(), 2);
    assert_eq!(reserve.phase_three_collective_action_window(), 2);
    assert_eq!(reserve.phase_three_exception_ticks(), 0);

    assert_eq!(
        waiver.phase_three_resolution(),
        Some(PhaseThreeResolutionId::SunsetInteroperableWaiver)
    );
    assert_eq!(waiver.faction(FactionId::HarborMutual).capacity, 2);
    assert_eq!(waiver.faction(FactionId::Meshwrights).capacity, 0);
    assert_eq!(waiver.phase_three_relief_capacity(), 1);
    assert_eq!(waiver.phase_three_collective_action_window(), 0);
    assert_eq!(waiver.phase_three_exception_ticks(), 2);

    assert_eq!(reserve.events().len(), 14);
    assert_eq!(waiver.events().len(), 14);
    assert_eq!(CampaignState::replay(reserve.events()).unwrap(), reserve);
    assert_eq!(CampaignState::replay(waiver.events()).unwrap(), waiver);
}

#[test]
fn phase_three_events_reject_out_of_order_malformed_duplicate_and_skipped_resolution_atomically() {
    let mut state = act_one_complete(ActOneBranchId::CharterCounterCompact);
    let original = state.clone();
    let next_sequence = state.last_event_sequence() + 1;

    let out_of_order = CampaignEvent {
        event_sequence: next_sequence + 1,
        actor: "local-player".into(),
        actor_coord: TIDEGATE_SWITCHYARD.coord,
        kind: CampaignEventKind::PostActOneEntered {
            actor: PostActOneActorId::RafiSoren,
        },
    };
    assert!(state.apply_event(&out_of_order).is_err());
    assert_eq!(state, original);

    let malformed_actor = CampaignEvent {
        event_sequence: next_sequence,
        actor: "x".repeat(dialectic_grid::campaign::MAX_CAMPAIGN_ACTOR_BYTES + 1),
        actor_coord: TIDEGATE_SWITCHYARD.coord,
        kind: CampaignEventKind::PostActOneEntered {
            actor: PostActOneActorId::RafiSoren,
        },
    };
    assert!(state.apply_event(&malformed_actor).is_err());
    assert_eq!(state, original);

    let valid_entry = CampaignEvent {
        event_sequence: next_sequence,
        actor: "local-player".into(),
        actor_coord: TIDEGATE_SWITCHYARD.coord,
        kind: CampaignEventKind::PostActOneEntered {
            actor: PostActOneActorId::RafiSoren,
        },
    };
    state.apply_event(&valid_entry).unwrap();
    let after_entry = state.clone();
    assert!(state.apply_event(&valid_entry).is_err());
    assert_eq!(state, after_entry);

    let skipped_scope = CampaignEvent {
        event_sequence: state.last_event_sequence() + 1,
        actor: "local-player".into(),
        actor_coord: TIDEGATE_SWITCHYARD.coord,
        kind: CampaignEventKind::PostActOneResolutionCommitted {
            resolution: PhaseThreeResolutionId::SunsetInteroperableWaiver,
        },
    };
    assert!(state.apply_event(&skipped_scope).is_err());
    assert_eq!(state, after_entry);
}
