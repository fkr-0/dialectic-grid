use dialectic_grid::campaign::{
    campaign_location, CampaignContractId, CampaignError, CampaignEvent, CampaignEventKind,
    CampaignLocationId, CampaignObjectiveId, CampaignState, EvidenceId, InferenceVerdict,
    VoluntaryContractDecision, MAX_CAMPAIGN_ACTOR_BYTES, PUBLIC_KEY_LAB_COORD,
};
use dialectic_grid::campaign_content::{
    act_two_handoff_decision, act_two_hearing_decision, act_two_institutional_choice,
    actor_definition, branch_definition, ActOneBranchId, ActTwoActorId, ActTwoAftermathServiceId,
    ActTwoHandoffDispositionId, ActTwoHandoffMechanismId, ActTwoHearingRemedyId,
    ActTwoInstitutionalChoiceId, ActTwoRecoveryStateId, ActTwoReviewChoiceId,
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
    game.execute(
        parse(match choice {
            ActTwoInstitutionalChoiceId::ReviewableEligibilityFirewall => {
                "institution registry appeal"
            }
            ActTwoInstitutionalChoiceId::ReciprocalCredentialExit => "institution registry exit",
        })
        .unwrap(),
    );
    assert_eq!(game.campaign.events().len(), 18);
    game
}

fn phase7_complete(
    choice: ActTwoInstitutionalChoiceId,
    disposition: ActTwoHandoffDispositionId,
) -> Game {
    let mut game = phase6_complete(choice);
    game.player.pos = PUBLIC_KEY_LAB_COORD;
    game.execute(
        parse(match disposition {
            ActTwoHandoffDispositionId::ContinuityFirst => "handoff continuity",
            ActTwoHandoffDispositionId::AuthorityBoundaryFirst => "handoff boundary",
        })
        .unwrap(),
    );
    assert_eq!(game.campaign.events().len(), 19);
    assert_eq!(
        game.campaign.current_objective(),
        CampaignObjectiveId::CredentialHandoffComplete
    );
    game
}

#[test]
fn all_four_phase7_outcomes_keep_both_shared_hearing_remedies_viable_and_exactly_replayable() {
    let cases = [
        (
            ActTwoInstitutionalChoiceId::ReviewableEligibilityFirewall,
            ActTwoHandoffDispositionId::ContinuityFirst,
            ActTwoServiceContinuityId::ProvisionalBridge,
        ),
        (
            ActTwoInstitutionalChoiceId::ReviewableEligibilityFirewall,
            ActTwoHandoffDispositionId::AuthorityBoundaryFirst,
            ActTwoServiceContinuityId::PausedPendingReview,
        ),
        (
            ActTwoInstitutionalChoiceId::ReciprocalCredentialExit,
            ActTwoHandoffDispositionId::ContinuityFirst,
            ActTwoServiceContinuityId::ReciprocalTransfer,
        ),
        (
            ActTwoInstitutionalChoiceId::ReciprocalCredentialExit,
            ActTwoHandoffDispositionId::AuthorityBoundaryFirst,
            ActTwoServiceContinuityId::ExitedPendingTerms,
        ),
    ];

    for (choice, disposition, prior_service) in cases {
        let game = phase7_complete(choice, disposition);
        let receipt = game.campaign.act_two_knowledge_receipt();
        let handoff = act_two_handoff_decision(choice, disposition);
        assert_eq!(handoff.service_state, prior_service);

        for remedy in ActTwoHearingRemedyId::ALL {
            let mut state = game.campaign.clone();
            let before = state.clone();
            let decision = act_two_hearing_decision(prior_service, remedy);
            let institution = act_two_institutional_choice(choice)
                .institutional_tendency
                .campaign_faction();
            let before_capacity = before.faction(institution).capacity;
            let before_primary_trust = before
                .faction(
                    act_two_institutional_choice(choice)
                        .primary_tendency
                        .campaign_faction(),
                )
                .trust_basis_points;
            let before_institutional_trust = before.faction(institution).trust_basis_points;

            state
                .resolve_act_two_accountability_hearing(
                    "local-player",
                    BREAKWATER_FORUM.coord,
                    remedy,
                    &game.learning_events,
                )
                .unwrap();

            assert_eq!(state.events().len(), 20);
            assert_eq!(
                state.current_objective(),
                CampaignObjectiveId::RelayAccountabilityComplete
            );
            assert_eq!(state.act_two_knowledge_receipt(), receipt);
            assert_eq!(state.act_two_institutional_choice(), Some(choice));
            assert_eq!(state.act_two_handoff_disposition(), Some(disposition));
            assert_eq!(state.act_two_handoff_mechanism(), Some(handoff.mechanism));
            assert_eq!(state.act_two_service_continuity(), Some(prior_service));
            assert_eq!(state.act_two_hearing_remedy(), Some(remedy));
            assert_eq!(
                state.act_two_aftermath_service(),
                Some(decision.aftermath_service_state)
            );
            assert_eq!(
                state.act_two_recovery_state(),
                Some(decision.recovery_state)
            );
            assert_eq!(
                state.act_two_appeal_scope(),
                before.act_two_appeal_scope() - decision.appeal_scope_cost
            );
            let expected_emergency = if decision.retire_unused_emergency_authority {
                0
            } else {
                before.act_two_emergency_authority_ticks() - decision.emergency_authority_cost
            };
            assert_eq!(
                state.act_two_emergency_authority_ticks(),
                expected_emergency
            );
            assert_eq!(
                state.faction(institution).capacity,
                before_capacity - decision.institutional_capacity_cost
            );
            assert!(
                state
                    .faction(
                        act_two_institutional_choice(choice)
                            .primary_tendency
                            .campaign_faction()
                    )
                    .trust_basis_points
                    > before_primary_trust
            );
            assert!(state.faction(institution).trust_basis_points > before_institutional_trust);
            if choice == ActTwoInstitutionalChoiceId::ReciprocalCredentialExit
                || prior_service == ActTwoServiceContinuityId::ProvisionalBridge
            {
                assert_eq!(state.act_two_emergency_authority_ticks(), 0);
            }
            assert_eq!(
                CampaignState::replay_with_learning(state.events(), &game.learning_events).unwrap(),
                state
            );
            assert!(matches!(
                CampaignState::replay(state.events()),
                Err(CampaignError::LearningReceipt(_))
            ));
        }
    }

    let mut firewall_pause = phase7_complete(
        ActTwoInstitutionalChoiceId::ReviewableEligibilityFirewall,
        ActTwoHandoffDispositionId::AuthorityBoundaryFirst,
    );
    firewall_pause.player.pos = BREAKWATER_FORUM.coord;
    firewall_pause.execute(parse("hearing recovery").unwrap());
    assert_eq!(
        firewall_pause.campaign.act_two_aftermath_service(),
        Some(ActTwoAftermathServiceId::PausedWithRecovery)
    );
    assert_eq!(
        firewall_pause.campaign.act_two_recovery_state(),
        Some(ActTwoRecoveryStateId::RecoveryWindowOpen)
    );
    assert_eq!(
        firewall_pause.campaign.act_two_emergency_authority_ticks(),
        0
    );

    let mut reciprocal_transfer = phase7_complete(
        ActTwoInstitutionalChoiceId::ReciprocalCredentialExit,
        ActTwoHandoffDispositionId::ContinuityFirst,
    );
    reciprocal_transfer.player.pos = BREAKWATER_FORUM.coord;
    reciprocal_transfer.execute(parse("hearing reviewed").unwrap());
    assert_eq!(
        reciprocal_transfer.campaign.act_two_aftermath_service(),
        Some(ActTwoAftermathServiceId::AuthorizedReciprocalService)
    );
    assert_eq!(
        reciprocal_transfer.campaign.act_two_recovery_state(),
        Some(ActTwoRecoveryStateId::FreshTermsVerified)
    );
    assert_eq!(
        reciprocal_transfer
            .campaign
            .act_two_emergency_authority_ticks(),
        0
    );

    let mut reciprocal_exit = phase7_complete(
        ActTwoInstitutionalChoiceId::ReciprocalCredentialExit,
        ActTwoHandoffDispositionId::AuthorityBoundaryFirst,
    );
    reciprocal_exit.player.pos = BREAKWATER_FORUM.coord;
    reciprocal_exit.execute(parse("hearing recovery").unwrap());
    assert_eq!(
        reciprocal_exit.campaign.act_two_aftermath_service(),
        Some(ActTwoAftermathServiceId::DurableClosure)
    );
    assert_eq!(
        reciprocal_exit.campaign.act_two_recovery_state(),
        Some(ActTwoRecoveryStateId::DurableClosure)
    );
    assert_eq!(
        reciprocal_exit.campaign.act_two_emergency_authority_ticks(),
        0
    );
}

#[test]
fn hearing_rejects_skips_tuple_mismatch_location_actor_sequence_and_learning_atomically() {
    let game = phase7_complete(
        ActTwoInstitutionalChoiceId::ReviewableEligibilityFirewall,
        ActTwoHandoffDispositionId::AuthorityBoundaryFirst,
    );
    let receipt = game.campaign.act_two_knowledge_receipt().unwrap();
    let valid_event = CampaignEvent {
        event_sequence: 20,
        actor: "local-player".into(),
        actor_coord: BREAKWATER_FORUM.coord,
        kind: CampaignEventKind::ActTwoAccountabilityHearingResolved {
            institutional_choice: ActTwoInstitutionalChoiceId::ReviewableEligibilityFirewall,
            handoff_disposition: ActTwoHandoffDispositionId::AuthorityBoundaryFirst,
            handoff_mechanism: ActTwoHandoffMechanismId::OrdinaryEligibilityReview,
            prior_service_state: ActTwoServiceContinuityId::PausedPendingReview,
            remedy: ActTwoHearingRemedyId::ReviewedContinuity,
            receipt,
        },
    };

    let phase6 = phase6_complete(ActTwoInstitutionalChoiceId::ReviewableEligibilityFirewall);
    let mut skipped = phase6.campaign.clone();
    let skipped_before = skipped.clone();
    let skipped_event = CampaignEvent {
        event_sequence: 19,
        ..valid_event.clone()
    };
    assert!(skipped
        .apply_event_with_learning(&skipped_event, &phase6.learning_events)
        .is_err());
    assert_eq!(skipped, skipped_before);

    let forged = [
        CampaignEvent {
            kind: CampaignEventKind::ActTwoAccountabilityHearingResolved {
                institutional_choice: ActTwoInstitutionalChoiceId::ReciprocalCredentialExit,
                handoff_disposition: ActTwoHandoffDispositionId::AuthorityBoundaryFirst,
                handoff_mechanism: ActTwoHandoffMechanismId::OrdinaryEligibilityReview,
                prior_service_state: ActTwoServiceContinuityId::PausedPendingReview,
                remedy: ActTwoHearingRemedyId::ReviewedContinuity,
                receipt,
            },
            ..valid_event.clone()
        },
        CampaignEvent {
            kind: CampaignEventKind::ActTwoAccountabilityHearingResolved {
                institutional_choice: ActTwoInstitutionalChoiceId::ReviewableEligibilityFirewall,
                handoff_disposition: ActTwoHandoffDispositionId::ContinuityFirst,
                handoff_mechanism: ActTwoHandoffMechanismId::OrdinaryEligibilityReview,
                prior_service_state: ActTwoServiceContinuityId::PausedPendingReview,
                remedy: ActTwoHearingRemedyId::ReviewedContinuity,
                receipt,
            },
            ..valid_event.clone()
        },
        CampaignEvent {
            kind: CampaignEventKind::ActTwoAccountabilityHearingResolved {
                institutional_choice: ActTwoInstitutionalChoiceId::ReviewableEligibilityFirewall,
                handoff_disposition: ActTwoHandoffDispositionId::AuthorityBoundaryFirst,
                handoff_mechanism: ActTwoHandoffMechanismId::EmergencyReviewBridge,
                prior_service_state: ActTwoServiceContinuityId::PausedPendingReview,
                remedy: ActTwoHearingRemedyId::ReviewedContinuity,
                receipt,
            },
            ..valid_event.clone()
        },
        CampaignEvent {
            kind: CampaignEventKind::ActTwoAccountabilityHearingResolved {
                institutional_choice: ActTwoInstitutionalChoiceId::ReviewableEligibilityFirewall,
                handoff_disposition: ActTwoHandoffDispositionId::AuthorityBoundaryFirst,
                handoff_mechanism: ActTwoHandoffMechanismId::OrdinaryEligibilityReview,
                prior_service_state: ActTwoServiceContinuityId::ProvisionalBridge,
                remedy: ActTwoHearingRemedyId::ReviewedContinuity,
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
            event_sequence: 21,
            ..valid_event.clone()
        },
    ];
    for event in forged {
        let mut state = game.campaign.clone();
        let before = state.clone();
        assert!(state
            .apply_event_with_learning(&event, &game.learning_events)
            .is_err());
        assert_eq!(state, before);
    }

    let mut wrong_receipt = game.campaign.clone();
    let before = wrong_receipt.clone();
    let forged_receipt = dialectic_grid::campaign::CampaignKnowledgeReceipt {
        learning_event_sequence: receipt.learning_event_sequence - 1,
        ..receipt
    };
    let wrong_receipt_event = CampaignEvent {
        kind: CampaignEventKind::ActTwoAccountabilityHearingResolved {
            institutional_choice: ActTwoInstitutionalChoiceId::ReviewableEligibilityFirewall,
            handoff_disposition: ActTwoHandoffDispositionId::AuthorityBoundaryFirst,
            handoff_mechanism: ActTwoHandoffMechanismId::OrdinaryEligibilityReview,
            prior_service_state: ActTwoServiceContinuityId::PausedPendingReview,
            remedy: ActTwoHearingRemedyId::ReviewedContinuity,
            receipt: forged_receipt,
        },
        ..valid_event.clone()
    };
    assert!(wrong_receipt
        .apply_event_with_learning(&wrong_receipt_event, &game.learning_events)
        .is_err());
    assert_eq!(wrong_receipt, before);

    let mut missing_authority = game.campaign.clone();
    let before = missing_authority.clone();
    assert!(matches!(
        missing_authority.apply_event(&valid_event),
        Err(CampaignError::LearningReceipt(_))
    ));
    assert_eq!(missing_authority, before);

    let mut stale_authority = game.campaign.clone();
    let before = stale_authority.clone();
    assert!(stale_authority
        .apply_event_with_learning(
            &valid_event,
            &game.learning_events[..game.learning_events.len() - 1]
        )
        .is_err());
    assert_eq!(stale_authority, before);

    let mut committed = game.campaign.clone();
    committed
        .apply_event_with_learning(&valid_event, &game.learning_events)
        .unwrap();
    let before = committed.clone();
    let duplicate = CampaignEvent {
        event_sequence: 21,
        ..valid_event
    };
    assert!(committed
        .apply_event_with_learning(&duplicate, &game.learning_events)
        .is_err());
    assert_eq!(committed, before);
}

#[test]
fn public_breakwater_hearing_exposes_both_remedies_and_matures_the_actual_handoff() {
    assert_eq!(
        parse("hearing reviewed").unwrap(),
        Command::CampaignActTwoHearing(ActTwoHearingRemedyId::ReviewedContinuity)
    );
    assert_eq!(
        parse("hearing recovery").unwrap(),
        Command::CampaignActTwoHearing(ActTwoHearingRemedyId::RecoveryAndClose)
    );
    assert!(parse("hearing permanent").is_err());

    let mut game = phase7_complete(
        ActTwoInstitutionalChoiceId::ReciprocalCredentialExit,
        ActTwoHandoffDispositionId::ContinuityFirst,
    );
    game.player.pos = BREAKWATER_FORUM.coord;
    game.execute(parse("talk mara").unwrap());
    assert!(game.status.contains("hearing.relay-17-accountability"));
    assert!(game.status.contains("service.reciprocal-transfer"));
    assert!(game.status.contains("meaningfully accepted"));
    assert!(
        game.status.contains("remedy.reviewed-continuity") || game.status.contains("reviewed=")
    );
    assert!(game.status.contains("recovery="));

    game.execute(parse("hearing reviewed").unwrap());
    assert!(game.status.contains("ACCOUNTABILITY HEARING RESOLVED"));
    assert!(game.status.contains("remedy.reviewed-continuity"));
    assert!(game.status.contains("service.authorized-reciprocal"));
    assert!(game.status.contains("recovery.fresh-terms-verified"));
    assert!(game.status.contains("emergency-authority-ticks=0"));
    assert_eq!(game.campaign.events().len(), 20);
    assert_eq!(
        game.campaign.current_objective(),
        CampaignObjectiveId::RelayAccountabilityComplete
    );
}
