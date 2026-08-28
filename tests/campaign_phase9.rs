use dialectic_grid::campaign::{
    campaign_location, CampaignContractId, CampaignError, CampaignEvent, CampaignEventKind,
    CampaignLocationId, CampaignObjectiveId, CampaignState, EvidenceId, InferenceVerdict,
    VoluntaryContractDecision, MAX_CAMPAIGN_ACTOR_BYTES, PUBLIC_KEY_LAB_COORD,
};
use dialectic_grid::campaign_content::{
    act_two_handoff_decision, act_two_hearing_decision, act_two_implementation_decision,
    act_two_institutional_choice, actor_definition, branch_definition, ActOneBranchId,
    ActTwoActorId, ActTwoAftermathServiceId, ActTwoHandoffDispositionId, ActTwoHandoffMechanismId,
    ActTwoHearingRemedyId, ActTwoImplementationOperationId, ActTwoInstitutionalChoiceId,
    ActTwoRecoveryStateId, ActTwoReviewChoiceId, ActTwoServiceContinuityId, DialogueChoiceId,
    NamedActorId, PhaseThreeBargainChoiceId, PhaseThreeScopeChoiceId, PostActOneActorId,
    BREAKWATER_FORUM, TIDEGATE_SWITCHYARD,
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

fn phase8_complete(
    choice: ActTwoInstitutionalChoiceId,
    disposition: ActTwoHandoffDispositionId,
    remedy: ActTwoHearingRemedyId,
) -> Game {
    let mut game = phase7_complete(choice, disposition);
    game.player.pos = BREAKWATER_FORUM.coord;
    game.execute(
        parse(match remedy {
            ActTwoHearingRemedyId::ReviewedContinuity => "hearing reviewed",
            ActTwoHearingRemedyId::RecoveryAndClose => "hearing recovery",
        })
        .unwrap(),
    );
    assert_eq!(game.campaign.events().len(), 20);
    assert_eq!(
        game.campaign.current_objective(),
        CampaignObjectiveId::RelayAccountabilityComplete
    );
    game
}

#[test]
fn every_phase8_aftermath_drives_only_its_material_operations_and_replays_exactly() {
    let cases = [
        (
            ActTwoInstitutionalChoiceId::ReviewableEligibilityFirewall,
            ActTwoHandoffDispositionId::ContinuityFirst,
            ActTwoHearingRemedyId::ReviewedContinuity,
            ActTwoAftermathServiceId::ReviewedContinuity,
            ActTwoRecoveryStateId::OrdinaryReviewComplete,
            true,
            false,
        ),
        (
            ActTwoInstitutionalChoiceId::ReviewableEligibilityFirewall,
            ActTwoHandoffDispositionId::ContinuityFirst,
            ActTwoHearingRemedyId::RecoveryAndClose,
            ActTwoAftermathServiceId::ClosedWithRecovery,
            ActTwoRecoveryStateId::RecoveryWindowOpen,
            false,
            true,
        ),
        (
            ActTwoInstitutionalChoiceId::ReviewableEligibilityFirewall,
            ActTwoHandoffDispositionId::AuthorityBoundaryFirst,
            ActTwoHearingRemedyId::ReviewedContinuity,
            ActTwoAftermathServiceId::ReviewedContinuity,
            ActTwoRecoveryStateId::OrdinaryReviewComplete,
            true,
            false,
        ),
        (
            ActTwoInstitutionalChoiceId::ReviewableEligibilityFirewall,
            ActTwoHandoffDispositionId::AuthorityBoundaryFirst,
            ActTwoHearingRemedyId::RecoveryAndClose,
            ActTwoAftermathServiceId::PausedWithRecovery,
            ActTwoRecoveryStateId::RecoveryWindowOpen,
            false,
            true,
        ),
        (
            ActTwoInstitutionalChoiceId::ReciprocalCredentialExit,
            ActTwoHandoffDispositionId::ContinuityFirst,
            ActTwoHearingRemedyId::ReviewedContinuity,
            ActTwoAftermathServiceId::AuthorizedReciprocalService,
            ActTwoRecoveryStateId::FreshTermsVerified,
            true,
            true,
        ),
        (
            ActTwoInstitutionalChoiceId::ReciprocalCredentialExit,
            ActTwoHandoffDispositionId::ContinuityFirst,
            ActTwoHearingRemedyId::RecoveryAndClose,
            ActTwoAftermathServiceId::ClosedWithRecovery,
            ActTwoRecoveryStateId::RecoveryWindowOpen,
            false,
            true,
        ),
        (
            ActTwoInstitutionalChoiceId::ReciprocalCredentialExit,
            ActTwoHandoffDispositionId::AuthorityBoundaryFirst,
            ActTwoHearingRemedyId::ReviewedContinuity,
            ActTwoAftermathServiceId::ReenteredFreshTerms,
            ActTwoRecoveryStateId::ReentryComplete,
            true,
            false,
        ),
        (
            ActTwoInstitutionalChoiceId::ReciprocalCredentialExit,
            ActTwoHandoffDispositionId::AuthorityBoundaryFirst,
            ActTwoHearingRemedyId::RecoveryAndClose,
            ActTwoAftermathServiceId::DurableClosure,
            ActTwoRecoveryStateId::DurableClosure,
            false,
            true,
        ),
    ];

    for (choice, disposition, remedy, aftermath, recovery, fulfill, recover) in cases {
        let game = phase8_complete(choice, disposition, remedy);
        let phase8 = game.campaign.clone();
        let handoff = act_two_handoff_decision(choice, disposition);
        let hearing = act_two_hearing_decision(handoff.service_state, remedy);
        assert_eq!(phase8.act_two_aftermath_service(), Some(aftermath));
        assert_eq!(phase8.act_two_recovery_state(), Some(recovery));
        assert_eq!(hearing.aftermath_service_state, aftermath);
        assert_eq!(hearing.recovery_state, recovery);
        assert_eq!(phase8.events().len(), 20);
        assert_eq!(phase8.act_two_emergency_authority_ticks(), 0);

        for operation in ActTwoImplementationOperationId::ALL {
            let available = match operation {
                ActTwoImplementationOperationId::FulfillService => fulfill,
                ActTwoImplementationOperationId::RecoverOrExport => recover,
            };
            let decision = act_two_implementation_decision(aftermath, operation);
            assert_eq!(decision.is_some(), available);
            let mut state = phase8.clone();
            let before = state.clone();

            if let Some(decision) = decision {
                let institutional = act_two_institutional_choice(choice)
                    .institutional_tendency
                    .campaign_faction();
                let primary = act_two_institutional_choice(choice)
                    .primary_tendency
                    .campaign_faction();
                let before_capacity = before.faction(institutional).capacity;
                let before_primary_trust = before.faction(primary).trust_basis_points;
                let before_institutional_trust = before.faction(institutional).trust_basis_points;

                state
                    .complete_act_two_implementation_day(
                        "local-player",
                        decision.location.coord(),
                        operation,
                        &game.learning_events,
                    )
                    .unwrap();

                assert_eq!(state.events().len(), 21);
                assert_eq!(
                    state.current_objective(),
                    CampaignObjectiveId::RelayImplementationComplete
                );
                assert_eq!(
                    state.act_two_knowledge_receipt(),
                    before.act_two_knowledge_receipt()
                );
                assert_eq!(state.act_two_institutional_choice(), Some(choice));
                assert_eq!(state.act_two_handoff_disposition(), Some(disposition));
                assert_eq!(state.act_two_handoff_mechanism(), Some(handoff.mechanism));
                assert_eq!(
                    state.act_two_service_continuity(),
                    Some(handoff.service_state)
                );
                assert_eq!(state.act_two_hearing_remedy(), Some(remedy));
                assert_eq!(state.act_two_aftermath_service(), Some(aftermath));
                assert_eq!(state.act_two_recovery_state(), Some(recovery));
                assert_eq!(state.act_two_implementation_operation(), Some(operation));
                assert_eq!(
                    state.act_two_implementation_artifact(),
                    Some(decision.artifact)
                );
                assert_eq!(state.act_two_emergency_authority_ticks(), 0);
                assert_eq!(
                    state.act_two_appeal_scope(),
                    before.act_two_appeal_scope() - decision.appeal_scope_cost
                );
                assert_eq!(
                    state.faction(institutional).capacity,
                    before_capacity - decision.institutional_capacity_cost
                );
                assert!(state.faction(primary).trust_basis_points > before_primary_trust);
                assert!(
                    state.faction(institutional).trust_basis_points > before_institutional_trust
                );
                assert_eq!(
                    state.act_two_provider_exit_exercised(),
                    before.act_two_provider_exit_exercised()
                );
                assert_eq!(
                    CampaignState::replay_with_learning(state.events(), &game.learning_events)
                        .unwrap(),
                    state
                );
                assert!(matches!(
                    CampaignState::replay(state.events()),
                    Err(CampaignError::LearningReceipt(_))
                ));
            } else {
                let coord = match operation {
                    ActTwoImplementationOperationId::FulfillService => {
                        campaign_location(CampaignLocationId::HarborStudyCell).coord
                    }
                    ActTwoImplementationOperationId::RecoverOrExport => {
                        actor_definition(NamedActorId::MiraVoss).location.coord()
                    }
                };
                assert!(state
                    .complete_act_two_implementation_day(
                        "local-player",
                        coord,
                        operation,
                        &game.learning_events,
                    )
                    .is_err());
                assert_eq!(state, before);
            }
        }
    }
}

#[test]
fn implementation_rejects_skips_tuple_mismatch_unavailable_route_actor_sequence_and_learning_atomically(
) {
    let game = phase8_complete(
        ActTwoInstitutionalChoiceId::ReviewableEligibilityFirewall,
        ActTwoHandoffDispositionId::AuthorityBoundaryFirst,
        ActTwoHearingRemedyId::RecoveryAndClose,
    );
    let receipt = game.campaign.act_two_knowledge_receipt().unwrap();
    let valid_event = CampaignEvent {
        event_sequence: 21,
        actor: "local-player".into(),
        actor_coord: actor_definition(NamedActorId::MiraVoss).location.coord(),
        kind: CampaignEventKind::ActTwoImplementationDayCompleted {
            institutional_choice: ActTwoInstitutionalChoiceId::ReviewableEligibilityFirewall,
            handoff_disposition: ActTwoHandoffDispositionId::AuthorityBoundaryFirst,
            handoff_mechanism: ActTwoHandoffMechanismId::OrdinaryEligibilityReview,
            historical_service_state: ActTwoServiceContinuityId::PausedPendingReview,
            hearing_remedy: ActTwoHearingRemedyId::RecoveryAndClose,
            aftermath_service_state: ActTwoAftermathServiceId::PausedWithRecovery,
            recovery_state: ActTwoRecoveryStateId::RecoveryWindowOpen,
            operation: ActTwoImplementationOperationId::RecoverOrExport,
            receipt,
        },
    };

    let phase7 = phase7_complete(
        ActTwoInstitutionalChoiceId::ReviewableEligibilityFirewall,
        ActTwoHandoffDispositionId::AuthorityBoundaryFirst,
    );
    let mut skipped = phase7.campaign.clone();
    let skipped_before = skipped.clone();
    let skipped_event = CampaignEvent {
        event_sequence: 20,
        ..valid_event.clone()
    };
    assert!(skipped
        .apply_event_with_learning(&skipped_event, &phase7.learning_events)
        .is_err());
    assert_eq!(skipped, skipped_before);

    let forged = [
        CampaignEvent {
            kind: CampaignEventKind::ActTwoImplementationDayCompleted {
                institutional_choice: ActTwoInstitutionalChoiceId::ReciprocalCredentialExit,
                handoff_disposition: ActTwoHandoffDispositionId::AuthorityBoundaryFirst,
                handoff_mechanism: ActTwoHandoffMechanismId::OrdinaryEligibilityReview,
                historical_service_state: ActTwoServiceContinuityId::PausedPendingReview,
                hearing_remedy: ActTwoHearingRemedyId::RecoveryAndClose,
                aftermath_service_state: ActTwoAftermathServiceId::PausedWithRecovery,
                recovery_state: ActTwoRecoveryStateId::RecoveryWindowOpen,
                operation: ActTwoImplementationOperationId::RecoverOrExport,
                receipt,
            },
            ..valid_event.clone()
        },
        CampaignEvent {
            kind: CampaignEventKind::ActTwoImplementationDayCompleted {
                institutional_choice: ActTwoInstitutionalChoiceId::ReviewableEligibilityFirewall,
                handoff_disposition: ActTwoHandoffDispositionId::ContinuityFirst,
                handoff_mechanism: ActTwoHandoffMechanismId::OrdinaryEligibilityReview,
                historical_service_state: ActTwoServiceContinuityId::PausedPendingReview,
                hearing_remedy: ActTwoHearingRemedyId::RecoveryAndClose,
                aftermath_service_state: ActTwoAftermathServiceId::PausedWithRecovery,
                recovery_state: ActTwoRecoveryStateId::RecoveryWindowOpen,
                operation: ActTwoImplementationOperationId::RecoverOrExport,
                receipt,
            },
            ..valid_event.clone()
        },
        CampaignEvent {
            kind: CampaignEventKind::ActTwoImplementationDayCompleted {
                institutional_choice: ActTwoInstitutionalChoiceId::ReviewableEligibilityFirewall,
                handoff_disposition: ActTwoHandoffDispositionId::AuthorityBoundaryFirst,
                handoff_mechanism: ActTwoHandoffMechanismId::EmergencyReviewBridge,
                historical_service_state: ActTwoServiceContinuityId::PausedPendingReview,
                hearing_remedy: ActTwoHearingRemedyId::RecoveryAndClose,
                aftermath_service_state: ActTwoAftermathServiceId::PausedWithRecovery,
                recovery_state: ActTwoRecoveryStateId::RecoveryWindowOpen,
                operation: ActTwoImplementationOperationId::RecoverOrExport,
                receipt,
            },
            ..valid_event.clone()
        },
        CampaignEvent {
            kind: CampaignEventKind::ActTwoImplementationDayCompleted {
                institutional_choice: ActTwoInstitutionalChoiceId::ReviewableEligibilityFirewall,
                handoff_disposition: ActTwoHandoffDispositionId::AuthorityBoundaryFirst,
                handoff_mechanism: ActTwoHandoffMechanismId::OrdinaryEligibilityReview,
                historical_service_state: ActTwoServiceContinuityId::ProvisionalBridge,
                hearing_remedy: ActTwoHearingRemedyId::RecoveryAndClose,
                aftermath_service_state: ActTwoAftermathServiceId::PausedWithRecovery,
                recovery_state: ActTwoRecoveryStateId::RecoveryWindowOpen,
                operation: ActTwoImplementationOperationId::RecoverOrExport,
                receipt,
            },
            ..valid_event.clone()
        },
        CampaignEvent {
            kind: CampaignEventKind::ActTwoImplementationDayCompleted {
                institutional_choice: ActTwoInstitutionalChoiceId::ReviewableEligibilityFirewall,
                handoff_disposition: ActTwoHandoffDispositionId::AuthorityBoundaryFirst,
                handoff_mechanism: ActTwoHandoffMechanismId::OrdinaryEligibilityReview,
                historical_service_state: ActTwoServiceContinuityId::PausedPendingReview,
                hearing_remedy: ActTwoHearingRemedyId::ReviewedContinuity,
                aftermath_service_state: ActTwoAftermathServiceId::PausedWithRecovery,
                recovery_state: ActTwoRecoveryStateId::RecoveryWindowOpen,
                operation: ActTwoImplementationOperationId::RecoverOrExport,
                receipt,
            },
            ..valid_event.clone()
        },
        CampaignEvent {
            kind: CampaignEventKind::ActTwoImplementationDayCompleted {
                institutional_choice: ActTwoInstitutionalChoiceId::ReviewableEligibilityFirewall,
                handoff_disposition: ActTwoHandoffDispositionId::AuthorityBoundaryFirst,
                handoff_mechanism: ActTwoHandoffMechanismId::OrdinaryEligibilityReview,
                historical_service_state: ActTwoServiceContinuityId::PausedPendingReview,
                hearing_remedy: ActTwoHearingRemedyId::RecoveryAndClose,
                aftermath_service_state: ActTwoAftermathServiceId::ReviewedContinuity,
                recovery_state: ActTwoRecoveryStateId::RecoveryWindowOpen,
                operation: ActTwoImplementationOperationId::RecoverOrExport,
                receipt,
            },
            ..valid_event.clone()
        },
        CampaignEvent {
            kind: CampaignEventKind::ActTwoImplementationDayCompleted {
                institutional_choice: ActTwoInstitutionalChoiceId::ReviewableEligibilityFirewall,
                handoff_disposition: ActTwoHandoffDispositionId::AuthorityBoundaryFirst,
                handoff_mechanism: ActTwoHandoffMechanismId::OrdinaryEligibilityReview,
                historical_service_state: ActTwoServiceContinuityId::PausedPendingReview,
                hearing_remedy: ActTwoHearingRemedyId::RecoveryAndClose,
                aftermath_service_state: ActTwoAftermathServiceId::PausedWithRecovery,
                recovery_state: ActTwoRecoveryStateId::OrdinaryReviewComplete,
                operation: ActTwoImplementationOperationId::RecoverOrExport,
                receipt,
            },
            ..valid_event.clone()
        },
        CampaignEvent {
            kind: CampaignEventKind::ActTwoImplementationDayCompleted {
                institutional_choice: ActTwoInstitutionalChoiceId::ReviewableEligibilityFirewall,
                handoff_disposition: ActTwoHandoffDispositionId::AuthorityBoundaryFirst,
                handoff_mechanism: ActTwoHandoffMechanismId::OrdinaryEligibilityReview,
                historical_service_state: ActTwoServiceContinuityId::PausedPendingReview,
                hearing_remedy: ActTwoHearingRemedyId::RecoveryAndClose,
                aftermath_service_state: ActTwoAftermathServiceId::PausedWithRecovery,
                recovery_state: ActTwoRecoveryStateId::RecoveryWindowOpen,
                operation: ActTwoImplementationOperationId::FulfillService,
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
            event_sequence: 22,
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
        kind: CampaignEventKind::ActTwoImplementationDayCompleted {
            institutional_choice: ActTwoInstitutionalChoiceId::ReviewableEligibilityFirewall,
            handoff_disposition: ActTwoHandoffDispositionId::AuthorityBoundaryFirst,
            handoff_mechanism: ActTwoHandoffMechanismId::OrdinaryEligibilityReview,
            historical_service_state: ActTwoServiceContinuityId::PausedPendingReview,
            hearing_remedy: ActTwoHearingRemedyId::RecoveryAndClose,
            aftermath_service_state: ActTwoAftermathServiceId::PausedWithRecovery,
            recovery_state: ActTwoRecoveryStateId::RecoveryWindowOpen,
            operation: ActTwoImplementationOperationId::RecoverOrExport,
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
        event_sequence: 22,
        ..valid_event
    };
    assert!(committed
        .apply_event_with_learning(&duplicate, &game.learning_events)
        .is_err());
    assert_eq!(committed, before);
}

#[test]
fn public_routes_show_material_operation_and_durable_closure_cannot_reactivate_service() {
    assert_eq!(
        parse("relay fulfill").unwrap(),
        Command::CampaignActTwoImplementation(ActTwoImplementationOperationId::FulfillService)
    );
    assert_eq!(
        parse("relay recover").unwrap(),
        Command::CampaignActTwoImplementation(ActTwoImplementationOperationId::RecoverOrExport)
    );
    assert!(parse("relay emergency").is_err());

    let mut reviewed = phase8_complete(
        ActTwoInstitutionalChoiceId::ReviewableEligibilityFirewall,
        ActTwoHandoffDispositionId::ContinuityFirst,
        ActTwoHearingRemedyId::ReviewedContinuity,
    );
    reviewed.player.pos = campaign_location(CampaignLocationId::HarborStudyCell).coord;
    reviewed.execute(parse("talk imani").unwrap());
    assert!(reviewed.status.contains("case.relay-17-implementation-day"));
    assert!(reviewed.status.contains("operation.fulfill-service"));
    assert!(reviewed.status.contains("Harbor Study Cell"));
    reviewed.execute(parse("relay fulfill").unwrap());
    assert!(reviewed.status.contains("RELAY-17 IMPLEMENTATION COMPLETE"));
    assert!(reviewed
        .status
        .contains("artifact.relay-17-service-use-receipt"));
    assert!(reviewed.status.contains("emergency-authority-ticks=0"));
    assert_eq!(reviewed.campaign.events().len(), 21);

    let mut durable = phase8_complete(
        ActTwoInstitutionalChoiceId::ReciprocalCredentialExit,
        ActTwoHandoffDispositionId::AuthorityBoundaryFirst,
        ActTwoHearingRemedyId::RecoveryAndClose,
    );
    durable.player.pos = campaign_location(CampaignLocationId::HarborStudyCell).coord;
    let before = durable.campaign.clone();
    durable.execute(parse("relay fulfill").unwrap());
    assert!(durable.status.contains("IMPLEMENTATION FAIL"));
    assert!(durable.status.contains("unavailable"));
    assert_eq!(durable.campaign, before);
    assert_eq!(
        durable.campaign.act_two_aftermath_service(),
        Some(ActTwoAftermathServiceId::DurableClosure)
    );
    assert_eq!(durable.campaign.act_two_emergency_authority_ticks(), 0);

    durable.player.pos = actor_definition(NamedActorId::MiraVoss).location.coord();
    durable.execute(parse("talk mira").unwrap());
    assert!(durable.status.contains("operation.recover-export"));
    durable.execute(parse("relay recover").unwrap());
    assert!(durable
        .status
        .contains("artifact.relay-17-final-closure-record"));
    assert!(durable.status.contains("leaving service inactive"));
    assert_eq!(
        durable.campaign.act_two_aftermath_service(),
        Some(ActTwoAftermathServiceId::DurableClosure)
    );
    assert_eq!(
        durable.campaign.current_objective(),
        CampaignObjectiveId::RelayImplementationComplete
    );
}
