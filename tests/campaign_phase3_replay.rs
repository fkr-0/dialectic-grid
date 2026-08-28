use dialectic_grid::campaign::{
    campaign_location, CampaignContractId, CampaignLocationId, CampaignState, EvidenceId,
    FactionId, InferenceVerdict, VoluntaryContractDecision, PUBLIC_KEY_LAB_COORD,
};
use dialectic_grid::campaign_content::{
    actor_definition, branch_definition, ActOneBranchId, ArcUnlock, DialogueChoiceId, NamedActorId,
    PhaseThreeBargainChoiceId, PhaseThreeResolutionId, PhaseThreeScopeChoiceId, PostActOneActorId,
    TIDEGATE_SWITCHYARD,
};

fn completed_branch(branch: ActOneBranchId) -> CampaignState {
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
    state
        .decide_voluntary_contract(
            "local-player",
            coord,
            definition.contract,
            match branch {
                ActOneBranchId::HarborPublicLedger => VoluntaryContractDecision::Accept,
                ActOneBranchId::CharterCounterCompact => VoluntaryContractDecision::Refuse,
            },
        )
        .unwrap();
    state.commit_branch("local-player", coord, branch).unwrap();
    state
}

fn resolve_tidegate(mut state: CampaignState) -> CampaignState {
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
            PhaseThreeBargainChoiceId::MutualReserve,
        )
        .unwrap();
    state
}

#[test]
fn both_act_one_branch_histories_survive_exact_replay_into_same_new_dispute() {
    let harbor = resolve_tidegate(completed_branch(ActOneBranchId::HarborPublicLedger));
    let charter = resolve_tidegate(completed_branch(ActOneBranchId::CharterCounterCompact));

    assert_eq!(harbor.events().len(), 14);
    assert_eq!(charter.events().len(), 14);
    assert_eq!(CampaignState::replay(harbor.events()).unwrap(), harbor);
    assert_eq!(CampaignState::replay(charter.events()).unwrap(), charter);

    assert_eq!(harbor.branch(), Some(ActOneBranchId::HarborPublicLedger));
    assert_eq!(harbor.unlock(), Some(ArcUnlock::PublicAppealDesk));
    assert_eq!(
        harbor.phase_three_resolution(),
        Some(PhaseThreeResolutionId::MutualCapacityReserve)
    );
    assert_eq!(
        harbor.faction(FactionId::HarborMutual).trust_basis_points,
        2_400
    );
    assert_eq!(harbor.faction(FactionId::HarborMutual).capacity, 1);
    assert_eq!(
        harbor.faction(FactionId::CharterLeague).trust_basis_points,
        0
    );
    assert_eq!(harbor.faction(FactionId::Meshwrights).capacity, 1);

    assert_eq!(
        charter.branch(),
        Some(ActOneBranchId::CharterCounterCompact)
    );
    assert_eq!(charter.unlock(), Some(ArcUnlock::VoluntaryServiceExchange));
    assert_eq!(
        charter.phase_three_resolution(),
        Some(PhaseThreeResolutionId::MutualCapacityReserve)
    );
    assert_eq!(
        charter.faction(FactionId::HarborMutual).trust_basis_points,
        1_200
    );
    assert_eq!(charter.faction(FactionId::HarborMutual).capacity, 0);
    assert_eq!(
        charter.faction(FactionId::CharterLeague).trust_basis_points,
        1_500
    );
    assert_eq!(charter.faction(FactionId::CharterLeague).capacity, 1);
    assert_eq!(charter.faction(FactionId::Meshwrights).capacity, 2);

    assert_ne!(harbor.branch(), charter.branch());
    assert_ne!(harbor.unlock(), charter.unlock());
    assert_ne!(
        harbor.faction(FactionId::HarborMutual),
        charter.faction(FactionId::HarborMutual)
    );
    assert_ne!(
        harbor.faction(FactionId::CharterLeague),
        charter.faction(FactionId::CharterLeague)
    );
}
