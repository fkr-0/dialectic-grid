use dialectic_grid::campaign::{
    campaign_location, CampaignContractId, CampaignEvent, CampaignEventKind, CampaignLocationId,
    CampaignObjectiveId, CampaignState, EvidenceId, FactionId, InferenceVerdict,
    VoluntaryContractDecision, VoluntaryContractState, PUBLIC_KEY_LAB_COORD,
};
use dialectic_grid::campaign_content::{
    actor_definition, branch_definition, ActOneBranchId, ActOneContractId, ArcUnlock,
    DialogueChoiceId, NamedActorId,
};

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

fn open_counter_contracts(state: &mut CampaignState) {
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
}

#[test]
fn second_segment_preserves_phase1_boundary_and_wrong_argument_is_retryable() {
    let mut state = phase1_complete();
    assert_eq!(state.events().len(), 5);
    assert_eq!(
        state.current_objective(),
        CampaignObjectiveId::FirstContestComplete
    );

    let mira = actor_definition(NamedActorId::MiraVoss);
    state
        .meet_actor(
            NamedActorId::MiraVoss,
            "local-player",
            mira.location.coord(),
        )
        .unwrap();
    assert_eq!(state.events().len(), 6);
    assert_eq!(
        state.current_objective(),
        CampaignObjectiveId::ChallengeRegistryScope
    );

    let before_wrong = state.clone();
    let error = state
        .resolve_registry_dialogue(
            "local-player",
            mira.location.coord(),
            DialogueChoiceId::DenyRecordAuthenticity,
        )
        .unwrap_err();
    assert!(error.to_string().contains("does not preserve"));
    assert_eq!(
        state, before_wrong,
        "wrong branch reasoning must not mutate"
    );

    state
        .resolve_registry_dialogue(
            "local-player",
            mira.location.coord(),
            DialogueChoiceId::SeparateCredentialFromEligibility,
        )
        .unwrap();
    assert_eq!(state.events().len(), 7);
    assert_eq!(
        state.current_objective(),
        CampaignObjectiveId::CompleteKnowledgeCircuit
    );
}

#[test]
fn charter_refusal_branch_is_durable_multidimensional_and_replayable() {
    let mut state = phase1_complete();
    open_counter_contracts(&mut state);
    assert_eq!(
        state.current_objective(),
        CampaignObjectiveId::DecideCounterContract
    );

    let branch = branch_definition(ActOneBranchId::CharterCounterCompact);
    let compact_coord = branch.location.coord();
    assert!(state
        .inspect_voluntary_contract(
            "local-player",
            compact_coord,
            ActOneContractId::NightLoopPass,
        )
        .unwrap());
    state
        .decide_voluntary_contract(
            "local-player",
            compact_coord,
            ActOneContractId::NightLoopPass,
            VoluntaryContractDecision::Refuse,
        )
        .unwrap();
    assert_eq!(
        state.voluntary_contract_state(ActOneContractId::NightLoopPass),
        VoluntaryContractState::Refused
    );
    assert_eq!(state.current_objective(), CampaignObjectiveId::CommitBranch);

    let reward = state
        .commit_branch(
            "local-player",
            compact_coord,
            ActOneBranchId::CharterCounterCompact,
        )
        .unwrap();
    assert_eq!(reward.cipher_parts, 2);
    assert_eq!(state.branch(), Some(ActOneBranchId::CharterCounterCompact));
    assert_eq!(state.unlock(), Some(ArcUnlock::VoluntaryServiceExchange));
    assert_eq!(
        state.current_objective(),
        CampaignObjectiveId::ActOneComplete
    );

    let harbor = state.faction(FactionId::HarborMutual);
    let charter = state.faction(FactionId::CharterLeague);
    let review = state.faction(FactionId::ReviewBench);
    let mesh = state.faction(FactionId::Meshwrights);
    assert_eq!(harbor.trust_basis_points, 1_200);
    assert_eq!(charter.trust_basis_points, 1_500);
    assert!(charter.coalition_member);
    assert_eq!(review.trust_basis_points, 250);
    assert_eq!(mesh.trust_basis_points, 500);
    assert_eq!(mesh.capacity, 2);

    let replayed = CampaignState::replay(state.events()).unwrap();
    assert_eq!(replayed, state);
    assert_eq!(state.events().len(), 11);
}

#[test]
fn harbor_acceptance_branch_has_a_distinct_consequence_package() {
    let mut state = phase1_complete();
    open_counter_contracts(&mut state);
    let branch = branch_definition(ActOneBranchId::HarborPublicLedger);
    let coord = branch.location.coord();
    state
        .inspect_voluntary_contract("local-player", coord, ActOneContractId::MutualAppealCompact)
        .unwrap();
    state
        .decide_voluntary_contract(
            "local-player",
            coord,
            ActOneContractId::MutualAppealCompact,
            VoluntaryContractDecision::Accept,
        )
        .unwrap();
    let reward = state
        .commit_branch("local-player", coord, ActOneBranchId::HarborPublicLedger)
        .unwrap();
    assert_eq!(reward.trust_marks, 1);
    assert_eq!(state.unlock(), Some(ArcUnlock::PublicAppealDesk));
    assert_eq!(
        state.faction(FactionId::HarborMutual).trust_basis_points,
        2_400
    );
    assert_eq!(state.faction(FactionId::HarborMutual).capacity, 2);
    assert_eq!(state.faction(FactionId::Meshwrights).capacity, 1);
    assert!(!state.faction(FactionId::CharterLeague).coalition_member);
}

#[test]
fn malformed_phase2_events_fail_closed_and_branch_cannot_skip_compact() {
    let mut state = phase1_complete();
    let original = state.clone();
    let mira = actor_definition(NamedActorId::MiraVoss);
    let out_of_order = CampaignEvent {
        event_sequence: 7,
        actor: "local-player".into(),
        actor_coord: mira.location.coord(),
        kind: CampaignEventKind::ActorMet {
            actor: NamedActorId::MiraVoss,
        },
    };
    assert!(state.apply_event(&out_of_order).is_err());
    assert_eq!(state, original);

    let malformed_actor = CampaignEvent {
        event_sequence: 6,
        actor: "x".repeat(dialectic_grid::campaign::MAX_CAMPAIGN_ACTOR_BYTES + 1),
        actor_coord: mira.location.coord(),
        kind: CampaignEventKind::ActorMet {
            actor: NamedActorId::MiraVoss,
        },
    };
    assert!(state.apply_event(&malformed_actor).is_err());
    assert_eq!(
        state, original,
        "malformed Phase-2 actor must mutate nothing"
    );

    let valid_actor_met = CampaignEvent {
        event_sequence: 6,
        actor: "local-player".into(),
        actor_coord: mira.location.coord(),
        kind: CampaignEventKind::ActorMet {
            actor: NamedActorId::MiraVoss,
        },
    };
    state.apply_event(&valid_actor_met).unwrap();
    let after_valid = state.clone();
    assert!(state.apply_event(&valid_actor_met).is_err());
    assert_eq!(
        state, after_valid,
        "duplicate Phase-2 event must fail closed atomically"
    );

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
    let before_branch = state.clone();
    let charter = branch_definition(ActOneBranchId::CharterCounterCompact);
    assert!(state
        .commit_branch(
            "local-player",
            charter.location.coord(),
            ActOneBranchId::CharterCounterCompact,
        )
        .is_err());
    assert_eq!(state, before_branch);
}
