use dialectic_grid::campaign::{
    campaign_location, CampaignContractId, CampaignError, CampaignEvent, CampaignEventKind,
    CampaignKnowledgeReceipt, CampaignLocationId, CampaignObjectiveId, CampaignState, EvidenceId,
    FactionId, InferenceVerdict, VoluntaryContractDecision, MAX_CAMPAIGN_ACTOR_BYTES,
    PUBLIC_KEY_LAB_COORD,
};
use dialectic_grid::campaign_content::{
    actor_definition, branch_definition, ActOneBranchId, ActTwoActorId,
    ActTwoInstitutionalChoiceId, ActTwoReviewChoiceId, DialogueChoiceId, NamedActorId,
    PhaseThreeBargainChoiceId, PhaseThreeScopeChoiceId, PostActOneActorId, BREAKWATER_FORUM,
    TIDEGATE_SWITCHYARD,
};
use dialectic_grid::command::parse;
use dialectic_grid::world::Coord;
use dialectic_grid::{Game, QuestId, INSTITUTIONAL_REASONED_AUTHORITY, PKC_IDENTITY_TRUST};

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
    assert_eq!(
        game.campaign.current_objective(),
        CampaignObjectiveId::LaterActTwoBranchReady
    );
    assert_eq!(game.campaign.events().len(), 17);
    game
}

#[test]
fn exact_phase5_receipt_gates_two_defensible_registry_outcomes_with_distinct_consequences() {
    let phase5 = phase5_complete();
    let registry = actor_definition(NamedActorId::MiraVoss).location.coord();
    let receipt = phase5.campaign.act_two_knowledge_receipt().unwrap();
    assert_eq!(receipt.mastery_node, INSTITUTIONAL_REASONED_AUTHORITY);

    let mut appeal = phase5.campaign.clone();
    let mut exit = phase5.campaign.clone();
    appeal
        .commit_act_two_institutional_decision(
            "local-player",
            registry,
            ActTwoInstitutionalChoiceId::ReviewableEligibilityFirewall,
            &phase5.learning_events,
        )
        .unwrap();
    exit.commit_act_two_institutional_decision(
        "local-player",
        registry,
        ActTwoInstitutionalChoiceId::ReciprocalCredentialExit,
        &phase5.learning_events,
    )
    .unwrap();

    assert_eq!(appeal.events().len(), 18);
    assert_eq!(exit.events().len(), 18);
    assert_eq!(
        appeal.current_objective(),
        CampaignObjectiveId::InstitutionalBranchComplete
    );
    assert_eq!(
        exit.current_objective(),
        CampaignObjectiveId::InstitutionalBranchComplete
    );
    assert_eq!(
        appeal.act_two_institutional_choice(),
        Some(ActTwoInstitutionalChoiceId::ReviewableEligibilityFirewall)
    );
    assert_eq!(appeal.act_two_appeal_scope(), 2);
    assert!(appeal.act_two_voluntary_exit_guarantee());
    assert_eq!(appeal.act_two_emergency_authority_ticks(), 1);
    assert_eq!(
        appeal.faction(FactionId::ReviewBench).capacity,
        phase5.campaign.faction(FactionId::ReviewBench).capacity + 1
    );
    assert!(
        appeal.faction(FactionId::ReviewBench).trust_basis_points
            > phase5
                .campaign
                .faction(FactionId::ReviewBench)
                .trust_basis_points
    );

    assert_eq!(
        exit.act_two_institutional_choice(),
        Some(ActTwoInstitutionalChoiceId::ReciprocalCredentialExit)
    );
    assert_eq!(exit.act_two_appeal_scope(), 1);
    assert!(exit.act_two_voluntary_exit_guarantee());
    assert_eq!(exit.act_two_emergency_authority_ticks(), 0);
    assert_eq!(
        exit.faction(FactionId::Meshwrights).capacity,
        phase5.campaign.faction(FactionId::Meshwrights).capacity + 1
    );
    assert!(
        exit.faction(FactionId::CharterLeague).trust_basis_points
            > phase5
                .campaign
                .faction(FactionId::CharterLeague)
                .trust_basis_points
    );

    assert_ne!(appeal, exit);
    assert_eq!(
        CampaignState::replay_with_learning(appeal.events(), &phase5.learning_events).unwrap(),
        appeal
    );
    assert_eq!(
        CampaignState::replay_with_learning(exit.events(), &phase5.learning_events).unwrap(),
        exit
    );
    assert!(matches!(
        CampaignState::replay(appeal.events()),
        Err(CampaignError::LearningReceipt(_))
    ));
}

#[test]
fn branch_rejects_missing_fabricated_stale_mismatched_and_wrong_location_provenance_atomically() {
    let completed = phase5_complete();
    let registry = actor_definition(NamedActorId::MiraVoss).location.coord();
    let valid = completed.campaign.act_two_knowledge_receipt().unwrap();

    let mut missing = breakwater_complete();
    let missing_before = missing.clone();
    assert!(missing
        .commit_act_two_institutional_decision(
            "local-player",
            registry,
            ActTwoInstitutionalChoiceId::ReviewableEligibilityFirewall,
            &completed.learning_events,
        )
        .is_err());
    assert_eq!(missing, missing_before);

    for receipt in [
        CampaignKnowledgeReceipt {
            learning_event_sequence: 999,
            ..valid
        },
        CampaignKnowledgeReceipt {
            learning_event_sequence: 12,
            ..valid
        },
        CampaignKnowledgeReceipt {
            mastery_node: PKC_IDENTITY_TRUST,
            ..valid
        },
    ] {
        let mut state = completed.campaign.clone();
        let before = state.clone();
        let event = CampaignEvent {
            event_sequence: 18,
            actor: "local-player".into(),
            actor_coord: registry,
            kind: CampaignEventKind::ActTwoInstitutionalDecisionCommitted {
                choice: ActTwoInstitutionalChoiceId::ReviewableEligibilityFirewall,
                receipt,
            },
        };
        assert!(state
            .apply_event_with_learning(&event, &completed.learning_events)
            .is_err());
        assert_eq!(state, before);
    }

    let mut wrong_location = completed.campaign.clone();
    let wrong_before = wrong_location.clone();
    let event = CampaignEvent {
        event_sequence: 18,
        actor: "local-player".into(),
        actor_coord: Coord::new(1, 1),
        kind: CampaignEventKind::ActTwoInstitutionalDecisionCommitted {
            choice: ActTwoInstitutionalChoiceId::ReciprocalCredentialExit,
            receipt: valid,
        },
    };
    assert!(wrong_location
        .apply_event_with_learning(&event, &completed.learning_events)
        .is_err());
    assert_eq!(wrong_location, wrong_before);

    let valid_event = CampaignEvent {
        event_sequence: 18,
        actor: "local-player".into(),
        actor_coord: registry,
        kind: CampaignEventKind::ActTwoInstitutionalDecisionCommitted {
            choice: ActTwoInstitutionalChoiceId::ReviewableEligibilityFirewall,
            receipt: valid,
        },
    };
    let mut missing_authority = completed.campaign.clone();
    let missing_authority_before = missing_authority.clone();
    assert!(matches!(
        missing_authority.apply_event(&valid_event),
        Err(CampaignError::LearningReceipt(_))
    ));
    assert_eq!(missing_authority, missing_authority_before);

    let mut truncated_authority = completed.campaign.clone();
    let truncated_before = truncated_authority.clone();
    assert!(truncated_authority
        .apply_event_with_learning(&valid_event, &completed.learning_events[..12])
        .is_err());
    assert_eq!(truncated_authority, truncated_before);
}

#[test]
fn branch_event_rejects_duplicate_skipped_out_of_order_and_oversized_actor_before_mutation() {
    let completed = phase5_complete();
    let registry = actor_definition(NamedActorId::MiraVoss).location.coord();
    let receipt = completed.campaign.act_two_knowledge_receipt().unwrap();

    for (sequence, actor) in [
        (19, "local-player".to_string()),
        (18, "x".repeat(MAX_CAMPAIGN_ACTOR_BYTES + 1)),
    ] {
        let mut state = completed.campaign.clone();
        let before = state.clone();
        let event = CampaignEvent {
            event_sequence: sequence,
            actor,
            actor_coord: registry,
            kind: CampaignEventKind::ActTwoInstitutionalDecisionCommitted {
                choice: ActTwoInstitutionalChoiceId::ReviewableEligibilityFirewall,
                receipt,
            },
        };
        assert!(state
            .apply_event_with_learning(&event, &completed.learning_events)
            .is_err());
        assert_eq!(state, before);
    }

    let mut committed = completed.campaign.clone();
    committed
        .commit_act_two_institutional_decision(
            "local-player",
            registry,
            ActTwoInstitutionalChoiceId::ReviewableEligibilityFirewall,
            &completed.learning_events,
        )
        .unwrap();
    let before_duplicate = committed.clone();
    let duplicate = CampaignEvent {
        event_sequence: 19,
        actor: "local-player".into(),
        actor_coord: registry,
        kind: CampaignEventKind::ActTwoInstitutionalDecisionCommitted {
            choice: ActTwoInstitutionalChoiceId::ReviewableEligibilityFirewall,
            receipt,
        },
    };
    assert!(committed
        .apply_event_with_learning(&duplicate, &completed.learning_events)
        .is_err());
    assert_eq!(committed, before_duplicate);

    let mut skipped = breakwater_complete();
    let skipped_before = skipped.clone();
    let event = CampaignEvent {
        event_sequence: 17,
        actor: "local-player".into(),
        actor_coord: registry,
        kind: CampaignEventKind::ActTwoInstitutionalDecisionCommitted {
            choice: ActTwoInstitutionalChoiceId::ReciprocalCredentialExit,
            receipt,
        },
    };
    assert!(skipped
        .apply_event_with_learning(&event, &completed.learning_events)
        .is_err());
    assert_eq!(skipped, skipped_before);
}

#[test]
fn registry_segment_is_terminal_visible_and_parser_uses_stable_choice_ids() {
    let mut game = phase5_complete();
    let registry = actor_definition(NamedActorId::MiraVoss).location.coord();
    game.player.pos = registry;
    game.execute(parse("talk mira").unwrap());
    assert!(game.status.contains("INSTITUTIONAL DESIGN"));
    assert!(game.status.contains("authenticated"));
    assert!(game.status.contains("entitlement"));
    assert!(game.status.contains("refusal"));
    assert!(game.status.contains("emergency"));
    assert!(game.status.contains("responsibility"));

    game.execute(parse("institution registry appeal").unwrap());
    assert!(game.status.contains("INSTITUTIONAL BRANCH COMMITTED"));
    assert!(game
        .status
        .contains("choice.reviewable-eligibility-firewall"));
    assert!(game.status.contains("receipt.act2-institutional-reasoning"));
    assert!(game.status.contains("appeal-scope=2"));
    assert!(game.status.contains("exit-guarantee=true"));
    assert!(game.status.contains("emergency-authority-ticks=1"));
}
