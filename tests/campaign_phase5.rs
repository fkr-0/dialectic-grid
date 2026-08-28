use dialectic_grid::campaign::{
    campaign_location, CampaignContractId, CampaignError, CampaignEvent, CampaignEventKind,
    CampaignKnowledgeReceipt, CampaignKnowledgeReceiptId, CampaignLocationId, CampaignObjectiveId,
    CampaignState, EvidenceId, InferenceVerdict, VoluntaryContractDecision, PUBLIC_KEY_LAB_COORD,
};
use dialectic_grid::campaign_content::{
    actor_definition, branch_definition, ActOneBranchId, ActTwoActorId, ActTwoReviewChoiceId,
    DialogueChoiceId, NamedActorId, PhaseThreeBargainChoiceId, PhaseThreeScopeChoiceId,
    PostActOneActorId, BREAKWATER_FORUM, TIDEGATE_SWITCHYARD,
};
use dialectic_grid::command::parse;
use dialectic_grid::{
    Game, MasteryGraph, QuestId, ReviewSchedule, INSTITUTIONAL_REASONED_AUTHORITY,
    PKC_IDENTITY_TRUST, REVIEW_CARD_LIMIT,
};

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
    assert_eq!(state.events().len(), 16);
    assert_eq!(
        state.current_objective(),
        CampaignObjectiveId::BreakwaterReviewComplete
    );
    state
}

fn complete_foundation() -> Game {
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
    assert_eq!(game.learning_events.len(), 12);
    assert_eq!(game.review_schedule.len(), 12);
    assert!(game
        .player
        .crypto_quests
        .progress(QuestId::RsaWorkshop)
        .completed());
    assert!(game
        .player
        .crypto_quests
        .progress(QuestId::ElGamalRelay)
        .completed());
    let graph = MasteryGraph::canonical().unwrap();
    assert!(game.mastery.node_mastered(&graph, PKC_IDENTITY_TRUST));
    game
}

fn complete_phase5() -> Game {
    let mut game = complete_foundation();

    game.execute(parse("quest institutional").unwrap());
    assert!(game.status.contains("STORY LOCK"));
    assert_eq!(game.learning_events.len(), 12);

    game.campaign = breakwater_complete();
    game.player.pos = PUBLIC_KEY_LAB_COORD;
    game.execute(parse("quest institutional").unwrap());
    assert!(game.status.contains("Institutional Reasoning Circuit"));

    game.execute(parse("answer authenticated identity confidence=30").unwrap());
    assert!(game.status.contains("PARTIAL CREDIT"));
    assert_eq!(game.learning_events.last().unwrap().score, 50);
    assert_eq!(
        game.player
            .crypto_quests
            .progress(QuestId::InstitutionalReasoning)
            .stage(),
        0
    );

    for command in [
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
    assert_eq!(game.learning_events.len(), 17);
    assert_eq!(game.review_schedule.len(), REVIEW_CARD_LIMIT);
    let graph = MasteryGraph::canonical().unwrap();
    assert!(game
        .mastery
        .node_mastered(&graph, INSTITUTIONAL_REASONED_AUTHORITY));
    let receipt = game
        .campaign
        .act_two_knowledge_receipt()
        .expect("final canonical learning event records campaign receipt");
    assert_eq!(
        receipt.id,
        CampaignKnowledgeReceiptId::InstitutionalReasoning
    );
    assert_eq!(receipt.learning_event_sequence, 17);
    assert_eq!(receipt.mastery_node, INSTITUTIONAL_REASONED_AUTHORITY);
    assert_eq!(game.campaign.events().len(), 17);
    assert_eq!(
        game.campaign.current_objective(),
        CampaignObjectiveId::LaterActTwoBranchReady
    );
    assert!(game.status.contains("CAMPAIGN RECEIPT"));
    assert!(game.status.contains("later-branch-prerequisite=ready"));
    game
}

#[test]
fn breakwater_unlocks_retryable_institutional_mastery_and_records_one_durable_receipt() {
    let first = complete_phase5();
    let second = complete_phase5();
    assert_eq!(first.learning_events, second.learning_events);
    assert_eq!(first.review_schedule, second.review_schedule);
    assert_eq!(first.mastery, second.mastery);
    assert_eq!(first.campaign, second.campaign);

    let replayed_schedule = ReviewSchedule::replay(&first.learning_events).unwrap();
    assert_eq!(replayed_schedule, first.review_schedule);
    let replayed_campaign =
        CampaignState::replay_with_learning(first.campaign.events(), &first.learning_events)
            .unwrap();
    assert_eq!(replayed_campaign, first.campaign);
    assert!(matches!(
        CampaignState::replay(first.campaign.events()),
        Err(CampaignError::LearningReceipt(_))
    ));

    let summary = first.campaign.summary();
    assert!(summary.contains("act2.later-branch-prerequisite-ready"));
    assert!(summary.contains("receipt.act2-institutional-reasoning"));
    assert!(summary.contains("institution registry appeal|exit"));
}

#[test]
fn receipt_replay_rejects_fabricated_duplicate_skipped_stale_and_mismatched_provenance_atomically()
{
    let completed = complete_phase5();
    let learning = completed.learning_events.clone();
    let valid_receipt = completed.campaign.act_two_knowledge_receipt().unwrap();
    let base = breakwater_complete();

    let cases = [
        CampaignKnowledgeReceipt {
            learning_event_sequence: 999,
            ..valid_receipt
        },
        CampaignKnowledgeReceipt {
            learning_event_sequence: 12,
            ..valid_receipt
        },
        CampaignKnowledgeReceipt {
            mastery_node: PKC_IDENTITY_TRUST,
            ..valid_receipt
        },
    ];
    for receipt in cases {
        let mut state = base.clone();
        let before = state.clone();
        let event = CampaignEvent {
            event_sequence: 17,
            actor: "local-player".into(),
            actor_coord: PUBLIC_KEY_LAB_COORD,
            kind: CampaignEventKind::ActTwoKnowledgeReceiptRecorded { receipt },
        };
        assert!(state.apply_event_with_learning(&event, &learning).is_err());
        assert_eq!(state, before);
    }

    let mut skipped = CampaignState::starter();
    let skipped_before = skipped.clone();
    let skipped_event = CampaignEvent {
        event_sequence: 1,
        actor: "local-player".into(),
        actor_coord: PUBLIC_KEY_LAB_COORD,
        kind: CampaignEventKind::ActTwoKnowledgeReceiptRecorded {
            receipt: valid_receipt,
        },
    };
    assert!(skipped
        .apply_event_with_learning(&skipped_event, &learning)
        .is_err());
    assert_eq!(skipped, skipped_before);

    let mut missing_authority = base.clone();
    let missing_before = missing_authority.clone();
    let valid_event = CampaignEvent {
        event_sequence: 17,
        actor: "local-player".into(),
        actor_coord: PUBLIC_KEY_LAB_COORD,
        kind: CampaignEventKind::ActTwoKnowledgeReceiptRecorded {
            receipt: valid_receipt,
        },
    };
    assert!(matches!(
        missing_authority.apply_event(&valid_event),
        Err(CampaignError::LearningReceipt(_))
    ));
    assert_eq!(missing_authority, missing_before);

    let mut duplicate = completed.campaign.clone();
    let duplicate_before = duplicate.clone();
    let duplicate_event = CampaignEvent {
        event_sequence: 18,
        actor: "local-player".into(),
        actor_coord: PUBLIC_KEY_LAB_COORD,
        kind: CampaignEventKind::ActTwoKnowledgeReceiptRecorded {
            receipt: valid_receipt,
        },
    };
    assert!(duplicate
        .apply_event_with_learning(&duplicate_event, &learning)
        .is_err());
    assert_eq!(duplicate, duplicate_before);
}
