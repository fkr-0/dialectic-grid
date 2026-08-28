use dialectic_grid::campaign::{
    campaign_location, CampaignContractId, CampaignError, CampaignEvent, CampaignEventKind,
    CampaignLocationId, CampaignObjectiveId, CampaignState, EvidenceId, FactionId,
    InferenceVerdict, VoluntaryContractDecision, MAX_CAMPAIGN_ACTOR_BYTES, PUBLIC_KEY_LAB_COORD,
};
use dialectic_grid::campaign_content::{
    actor_definition, branch_definition, ActOneBranchId, ActTwoActorId, ActTwoHandoffDispositionId,
    ActTwoHandoffMechanismId, ActTwoInstitutionalChoiceId, ActTwoReviewChoiceId,
    ActTwoServiceContinuityId, DialogueChoiceId, NamedActorId, PhaseThreeBargainChoiceId,
    PhaseThreeScopeChoiceId, PostActOneActorId, BREAKWATER_FORUM, TIDEGATE_SWITCHYARD,
};
use dialectic_grid::command::{parse, Command};
use dialectic_grid::world::Coord;
use dialectic_grid::{Game, QuestId};

fn breakwater_complete() -> CampaignState {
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
        .record_knowledge_gate("local-player", jun.location.coord(), 10)
        .unwrap();
    let branch = branch_definition(ActOneBranchId::HarborPublicLedger);
    state
        .inspect_voluntary_contract("local-player", branch.location.coord(), branch.contract)
        .unwrap();
    state
        .decide_voluntary_contract(
            "local-player",
            branch.location.coord(),
            branch.contract,
            VoluntaryContractDecision::Accept,
        )
        .unwrap();
    state
        .commit_branch(
            "local-player",
            branch.location.coord(),
            ActOneBranchId::HarborPublicLedger,
        )
        .unwrap();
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
        .enter_act_two(
            ActTwoActorId::MaraKeene,
            "local-player",
            BREAKWATER_FORUM.coord,
        )
        .unwrap();
    state
        .commit_act_two_review(
            "local-player",
            BREAKWATER_FORUM.coord,
            ActTwoReviewChoiceId::PublicAuditSunset,
        )
        .unwrap();
    state
}

fn phase5_complete() -> Game {
    let mut game = Game::starter();
    game.player.pos = PUBLIC_KEY_LAB_COORD;
    for command in [
        "quest rsa",
        "answer 55 40 27 confidence=90",
        "answer public encrypt private decrypt sign verify confidence=90",
        "answer textbook RSA random padding OAEP confidence=90",
        "answer graffiti coding signature fingerprint trust hybrid confidence=90",
        "quest elgamal",
        "answer 8 confidence=90",
        "answer 10 14 confidence=90",
        "answer fresh ephemeral random reuse confidence=90",
        "answer authenticate identity ephemeral forward secrecy hybrid confidence=90",
        "quest synthesis",
        "answer signature fingerprint key distribution trust confidence=90",
        "answer authenticate identity exchange encryption confidence=90",
        "answer ephemeral session forward secrecy long-term confidence=90",
        "answer asymmetric symmetric bulk authenticated trust key distribution confidence=90",
    ] {
        game.execute(parse(command).unwrap());
    }
    game.campaign = breakwater_complete();
    for command in [
        "quest institutional",
        "answer authenticated provenance identity legitimacy entitlement confidence=85",
        "answer signed assent consent voluntary material refusal confidence=90",
        "answer emergency necessity temporary authority sunset confidence=92",
        "answer situated agency responsibility solidarity confidence=95",
    ] {
        game.execute(parse(command).unwrap());
    }
    assert!(game
        .player
        .crypto_quests
        .progress(QuestId::InstitutionalReasoning)
        .completed());
    assert_eq!(game.campaign.events().len(), 17);
    game
}

fn phase6_complete(choice: ActTwoInstitutionalChoiceId) -> Game {
    let mut game = phase5_complete();
    game.player.pos = actor_definition(NamedActorId::MiraVoss).location.coord();
    let command = match choice {
        ActTwoInstitutionalChoiceId::ReviewableEligibilityFirewall => "institution registry appeal",
        ActTwoInstitutionalChoiceId::ReciprocalCredentialExit => "institution registry exit",
    };
    game.execute(parse(command).unwrap());
    assert_eq!(game.campaign.events().len(), 18);
    assert_eq!(
        game.campaign.current_objective(),
        CampaignObjectiveId::InstitutionalBranchComplete
    );
    assert_eq!(game.campaign.act_two_institutional_choice(), Some(choice));
    game
}

#[test]
fn one_shared_handoff_case_keeps_both_phase6_designs_and_both_dispositions_viable() {
    let firewall = phase6_complete(ActTwoInstitutionalChoiceId::ReviewableEligibilityFirewall);
    let reciprocal = phase6_complete(ActTwoInstitutionalChoiceId::ReciprocalCredentialExit);

    let mut firewall_continuity = firewall.campaign.clone();
    let mut firewall_boundary = firewall.campaign.clone();
    let mut reciprocal_continuity = reciprocal.campaign.clone();
    let mut reciprocal_boundary = reciprocal.campaign.clone();

    firewall_continuity
        .resolve_act_two_credential_handoff(
            "local-player",
            PUBLIC_KEY_LAB_COORD,
            ActTwoHandoffDispositionId::ContinuityFirst,
            &firewall.learning_events,
        )
        .unwrap();
    firewall_boundary
        .resolve_act_two_credential_handoff(
            "local-player",
            PUBLIC_KEY_LAB_COORD,
            ActTwoHandoffDispositionId::AuthorityBoundaryFirst,
            &firewall.learning_events,
        )
        .unwrap();
    reciprocal_continuity
        .resolve_act_two_credential_handoff(
            "local-player",
            PUBLIC_KEY_LAB_COORD,
            ActTwoHandoffDispositionId::ContinuityFirst,
            &reciprocal.learning_events,
        )
        .unwrap();
    reciprocal_boundary
        .resolve_act_two_credential_handoff(
            "local-player",
            PUBLIC_KEY_LAB_COORD,
            ActTwoHandoffDispositionId::AuthorityBoundaryFirst,
            &reciprocal.learning_events,
        )
        .unwrap();

    for state in [
        &firewall_continuity,
        &firewall_boundary,
        &reciprocal_continuity,
        &reciprocal_boundary,
    ] {
        assert_eq!(state.events().len(), 19);
        assert_eq!(
            state.current_objective(),
            CampaignObjectiveId::CredentialHandoffComplete
        );
    }

    assert_eq!(firewall_continuity.act_two_appeal_scope(), 1);
    assert_eq!(firewall_continuity.act_two_emergency_authority_ticks(), 0);
    assert_eq!(
        firewall_continuity.act_two_handoff_mechanism(),
        Some(ActTwoHandoffMechanismId::EmergencyReviewBridge)
    );
    assert_eq!(
        firewall_continuity.act_two_service_continuity(),
        Some(ActTwoServiceContinuityId::ProvisionalBridge)
    );
    assert!(!firewall_continuity.act_two_provider_exit_exercised());
    assert_eq!(
        firewall_continuity.faction(FactionId::ReviewBench).capacity + 1,
        firewall.campaign.faction(FactionId::ReviewBench).capacity
    );

    assert_eq!(firewall_boundary.act_two_appeal_scope(), 1);
    assert_eq!(firewall_boundary.act_two_emergency_authority_ticks(), 1);
    assert_eq!(
        firewall_boundary.act_two_handoff_mechanism(),
        Some(ActTwoHandoffMechanismId::OrdinaryEligibilityReview)
    );
    assert_eq!(
        firewall_boundary.act_two_service_continuity(),
        Some(ActTwoServiceContinuityId::PausedPendingReview)
    );

    assert_eq!(reciprocal_continuity.act_two_appeal_scope(), 1);
    assert_eq!(reciprocal_continuity.act_two_emergency_authority_ticks(), 0);
    assert_eq!(
        reciprocal_continuity.act_two_handoff_mechanism(),
        Some(ActTwoHandoffMechanismId::ReciprocalPortableTransfer)
    );
    assert_eq!(
        reciprocal_continuity.act_two_service_continuity(),
        Some(ActTwoServiceContinuityId::ReciprocalTransfer)
    );
    assert!(reciprocal_continuity.act_two_provider_exit_exercised());
    assert_eq!(
        reciprocal_continuity
            .faction(FactionId::Meshwrights)
            .capacity
            + 1,
        reciprocal.campaign.faction(FactionId::Meshwrights).capacity
    );

    assert_eq!(reciprocal_boundary.act_two_appeal_scope(), 1);
    assert_eq!(reciprocal_boundary.act_two_emergency_authority_ticks(), 0);
    assert_eq!(
        reciprocal_boundary.act_two_handoff_mechanism(),
        Some(ActTwoHandoffMechanismId::MeaningfulProviderExit)
    );
    assert_eq!(
        reciprocal_boundary.act_two_service_continuity(),
        Some(ActTwoServiceContinuityId::ExitedPendingTerms)
    );
    assert!(reciprocal_boundary.act_two_provider_exit_exercised());
    assert_eq!(
        reciprocal_boundary.faction(FactionId::Meshwrights).capacity,
        reciprocal.campaign.faction(FactionId::Meshwrights).capacity
    );
    assert!(
        reciprocal_boundary
            .faction(FactionId::CharterLeague)
            .trust_basis_points
            > reciprocal
                .campaign
                .faction(FactionId::CharterLeague)
                .trust_basis_points
    );

    assert_ne!(firewall_continuity, firewall_boundary);
    assert_ne!(reciprocal_continuity, reciprocal_boundary);
    assert_eq!(
        CampaignState::replay_with_learning(
            firewall_continuity.events(),
            &firewall.learning_events
        )
        .unwrap(),
        firewall_continuity
    );
    assert_eq!(
        CampaignState::replay_with_learning(
            reciprocal_boundary.events(),
            &reciprocal.learning_events
        )
        .unwrap(),
        reciprocal_boundary
    );
    assert!(matches!(
        CampaignState::replay(firewall_continuity.events()),
        Err(CampaignError::LearningReceipt(_))
    ));

    let mut deterministic_a = firewall.campaign.clone();
    let mut deterministic_b = firewall.campaign.clone();
    for state in [&mut deterministic_a, &mut deterministic_b] {
        state
            .resolve_act_two_credential_handoff(
                "local-player",
                PUBLIC_KEY_LAB_COORD,
                ActTwoHandoffDispositionId::AuthorityBoundaryFirst,
                &firewall.learning_events,
            )
            .unwrap();
    }
    assert_eq!(deterministic_a, deterministic_b);
}

#[test]
fn handoff_rejects_skips_mismatch_unavailable_mechanism_location_actor_sequence_and_learning_atomically(
) {
    let firewall = phase6_complete(ActTwoInstitutionalChoiceId::ReviewableEligibilityFirewall);
    let receipt = firewall.campaign.act_two_knowledge_receipt().unwrap();
    let valid_event = CampaignEvent {
        event_sequence: 19,
        actor: "local-player".into(),
        actor_coord: PUBLIC_KEY_LAB_COORD,
        kind: CampaignEventKind::ActTwoCredentialHandoffResolved {
            institutional_choice: ActTwoInstitutionalChoiceId::ReviewableEligibilityFirewall,
            disposition: ActTwoHandoffDispositionId::ContinuityFirst,
            mechanism: ActTwoHandoffMechanismId::EmergencyReviewBridge,
            receipt,
        },
    };

    let phase5 = phase5_complete();
    let mut skipped = phase5.campaign.clone();
    let skipped_before = skipped.clone();
    let skipped_event = CampaignEvent {
        event_sequence: 18,
        ..valid_event.clone()
    };
    assert!(skipped
        .apply_event_with_learning(&skipped_event, &phase5.learning_events)
        .is_err());
    assert_eq!(skipped, skipped_before);

    let forged = [
        CampaignEvent {
            kind: CampaignEventKind::ActTwoCredentialHandoffResolved {
                institutional_choice: ActTwoInstitutionalChoiceId::ReciprocalCredentialExit,
                disposition: ActTwoHandoffDispositionId::ContinuityFirst,
                mechanism: ActTwoHandoffMechanismId::ReciprocalPortableTransfer,
                receipt,
            },
            ..valid_event.clone()
        },
        CampaignEvent {
            kind: CampaignEventKind::ActTwoCredentialHandoffResolved {
                institutional_choice: ActTwoInstitutionalChoiceId::ReviewableEligibilityFirewall,
                disposition: ActTwoHandoffDispositionId::ContinuityFirst,
                mechanism: ActTwoHandoffMechanismId::OrdinaryEligibilityReview,
                receipt,
            },
            ..valid_event.clone()
        },
        CampaignEvent {
            actor_coord: Coord::new(1, 1),
            ..valid_event.clone()
        },
        CampaignEvent {
            actor: "x".repeat(MAX_CAMPAIGN_ACTOR_BYTES + 1),
            ..valid_event.clone()
        },
        CampaignEvent {
            event_sequence: 20,
            ..valid_event.clone()
        },
    ];
    for event in forged {
        let mut state = firewall.campaign.clone();
        let before = state.clone();
        assert!(state
            .apply_event_with_learning(&event, &firewall.learning_events)
            .is_err());
        assert_eq!(state, before);
    }

    let mut missing_authority = firewall.campaign.clone();
    let before = missing_authority.clone();
    assert!(matches!(
        missing_authority.apply_event(&valid_event),
        Err(CampaignError::LearningReceipt(_))
    ));
    assert_eq!(missing_authority, before);

    let mut stale_authority = firewall.campaign.clone();
    let before = stale_authority.clone();
    assert!(stale_authority
        .apply_event_with_learning(
            &valid_event,
            &firewall.learning_events[..firewall.learning_events.len() - 1]
        )
        .is_err());
    assert_eq!(stale_authority, before);

    let mut committed = firewall.campaign.clone();
    committed
        .apply_event_with_learning(&valid_event, &firewall.learning_events)
        .unwrap();
    let before = committed.clone();
    let duplicate = CampaignEvent {
        event_sequence: 20,
        ..valid_event
    };
    assert!(committed
        .apply_event_with_learning(&duplicate, &firewall.learning_events)
        .is_err());
    assert_eq!(committed, before);
}

#[test]
fn public_jun_case_and_handoff_command_expose_provenance_entitlement_and_branch_mechanism() {
    assert_eq!(
        parse("handoff continuity").unwrap(),
        Command::CampaignActTwoHandoff(ActTwoHandoffDispositionId::ContinuityFirst)
    );
    assert_eq!(
        parse("handoff boundary").unwrap(),
        Command::CampaignActTwoHandoff(ActTwoHandoffDispositionId::AuthorityBoundaryFirst)
    );

    let mut game = phase6_complete(ActTwoInstitutionalChoiceId::ReciprocalCredentialExit);
    game.player.pos = PUBLIC_KEY_LAB_COORD;
    game.execute(parse("talk jun").unwrap());
    assert!(game.status.contains("case.registry-relay-handoff-17"));
    assert!(game.status.contains("authentic"));
    assert!(game.status.contains("provenance"));
    assert!(game.status.contains("entitlement"));
    assert!(game.status.contains("continuity"));
    assert!(game.status.contains("boundary"));
    assert!(game
        .status
        .contains("mechanism.reciprocal-portable-transfer"));
    assert!(game.status.contains("mechanism.meaningful-provider-exit"));

    game.execute(parse("handoff boundary").unwrap());
    assert!(game.status.contains("CREDENTIAL HANDOFF RESOLVED"));
    assert!(game.status.contains("disposition.authority-boundary-first"));
    assert!(game.status.contains("mechanism.meaningful-provider-exit"));
    assert!(game.status.contains("service.exited-pending-terms"));
    assert!(game.status.contains("provider-exit-exercised=true"));
    assert!(game.status.contains("emergency-authority-ticks=0"));
    assert_eq!(game.campaign.events().len(), 19);
}
