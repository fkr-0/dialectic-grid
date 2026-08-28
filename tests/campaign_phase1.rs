use dialectic_grid::campaign::{
    campaign_location, ArgumentId, CampaignContractId, CampaignEvent, CampaignEventKind,
    CampaignLocationId, CampaignObjectiveId, CampaignState, ContractState, EvidenceId,
    EvidenceState, FactionId, InferenceVerdict, MAX_CAMPAIGN_ACTOR_BYTES, PUBLIC_KEY_LAB_COORD,
};
use dialectic_grid::world::{Coord, KnowledgeDomain};
use dialectic_grid::Game;

#[test]
fn phase1_state_machine_is_bounded_semantic_and_replayable() {
    let registry = campaign_location(CampaignLocationId::ContractRegistry).coord;
    let cell = campaign_location(CampaignLocationId::HarborStudyCell).coord;
    let mut state = CampaignState::starter();

    assert_eq!(
        state.current_objective(),
        CampaignObjectiveId::ReachRegistry
    );
    assert_eq!(state.contract_state(), ContractState::Unseen);
    assert_eq!(state.evidence_state(), EvidenceState::Unavailable);

    assert!(state
        .inspect_contract("local-player", registry, CampaignContractId::BasicAccess)
        .unwrap());
    assert_eq!(state.contract_state(), ContractState::Inspected);
    state
        .sign_contract("local-player", registry, CampaignContractId::BasicAccess)
        .unwrap();
    assert_eq!(state.contract_state(), ContractState::SignedUnderConstraint);

    let before_wrong = state.clone();
    let error = state
        .classify_inference(
            "local-player",
            registry,
            ArgumentId::SignatureImpliesConsent,
            InferenceVerdict::Valid,
        )
        .unwrap_err();
    assert!(error.to_string().contains("does not by itself establish"));
    assert_eq!(
        state, before_wrong,
        "wrong logic answer must not mutate authority"
    );

    state
        .classify_inference(
            "local-player",
            registry,
            ArgumentId::SignatureImpliesConsent,
            InferenceVerdict::Invalid,
        )
        .unwrap();
    assert_eq!(state.contract_state(), ContractState::Challenged);
    assert_eq!(state.evidence_state(), EvidenceState::HeldUnverified);

    state
        .verify_evidence(
            "local-player",
            PUBLIC_KEY_LAB_COORD,
            EvidenceId::ExceptionNotice07,
        )
        .unwrap();
    assert_eq!(state.evidence_state(), EvidenceState::Verified);
    state
        .present_evidence("local-player", cell, EvidenceId::ExceptionNotice07)
        .unwrap();
    assert_eq!(
        state.current_objective(),
        CampaignObjectiveId::FirstContestComplete
    );
    assert!(state.civic_cell_open());
    assert_eq!(
        state.faction(FactionId::HarborMutual).trust_basis_points,
        1_500
    );
    assert!(state.faction(FactionId::HarborMutual).coalition_member);
    assert_eq!(
        state.faction(FactionId::CharterLeague).trust_basis_points,
        0
    );
    assert!(!state.faction(FactionId::CharterLeague).coalition_member);

    let replayed = CampaignState::replay(state.events()).unwrap();
    assert_eq!(replayed, state);
    assert_eq!(state.events().len(), 5);
}

#[test]
fn malformed_duplicate_and_out_of_order_campaign_events_fail_closed() {
    let registry = campaign_location(CampaignLocationId::ContractRegistry).coord;
    let first = CampaignEvent {
        event_sequence: 1,
        actor: "local-player".into(),
        actor_coord: registry,
        kind: CampaignEventKind::ContractInspected {
            contract: CampaignContractId::BasicAccess,
        },
    };
    let mut state = CampaignState::starter();
    state.apply_event(&first).unwrap();
    let after_first = state.clone();
    assert!(state.apply_event(&first).is_err());
    assert_eq!(state, after_first);

    let out_of_order = CampaignEvent {
        event_sequence: 3,
        actor: "local-player".into(),
        actor_coord: registry,
        kind: CampaignEventKind::ContractSigned {
            contract: CampaignContractId::BasicAccess,
        },
    };
    assert!(state.apply_event(&out_of_order).is_err());
    assert_eq!(state, after_first);

    let offsite = CampaignEvent {
        event_sequence: 2,
        actor: "local-player".into(),
        actor_coord: Coord::new(40, 3),
        kind: CampaignEventKind::ContractSigned {
            contract: CampaignContractId::BasicAccess,
        },
    };
    assert!(state.apply_event(&offsite).is_err());
    assert_eq!(state, after_first);

    let oversized_actor = CampaignEvent {
        event_sequence: 2,
        actor: "x".repeat(MAX_CAMPAIGN_ACTOR_BYTES + 1),
        actor_coord: registry,
        kind: CampaignEventKind::ContractSigned {
            contract: CampaignContractId::BasicAccess,
        },
    };
    assert!(state.apply_event(&oversized_actor).is_err());
    assert_eq!(state, after_first);
}

#[test]
fn campaign_public_key_site_tracks_the_existing_world_landmark() {
    let game = Game::starter();
    let lab = game
        .world
        .landmarks
        .iter()
        .find(|landmark| landmark.domain == KnowledgeDomain::PublicKeyCrypto)
        .expect("canonical public-key landmark remains present");
    assert_eq!(lab.coord, PUBLIC_KEY_LAB_COORD);
}
