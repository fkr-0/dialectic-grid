use std::collections::BTreeSet;

use dialectic_grid::campaign::{
    campaign_location, CampaignContractId, CampaignError, CampaignEvent, CampaignEventKind,
    CampaignLocationId, CampaignObjectiveId, CampaignState, EvidenceId, InferenceVerdict,
    VoluntaryContractDecision, MAX_CAMPAIGN_ACTOR_BYTES, PUBLIC_KEY_LAB_COORD,
};
use dialectic_grid::campaign_content::{
    act_two_counterparty_decision, act_two_implementation_decision, actor_definition,
    branch_definition, ActOneBranchId, ActTwoActorId, ActTwoAftermathServiceId,
    ActTwoCounterpartyResponseId, ActTwoHandoffDispositionId, ActTwoHandoffMechanismId,
    ActTwoHearingRemedyId, ActTwoImplementationArtifactId, ActTwoImplementationOperationId,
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

fn phase9_complete(
    choice: ActTwoInstitutionalChoiceId,
    disposition: ActTwoHandoffDispositionId,
    remedy: ActTwoHearingRemedyId,
    operation: ActTwoImplementationOperationId,
) -> Game {
    let mut game = phase8_complete(choice, disposition, remedy);
    let aftermath = game.campaign.act_two_aftermath_service().unwrap();
    let decision = act_two_implementation_decision(aftermath, operation).unwrap();
    game.player.pos = decision.location.coord();
    game.execute(Command::CampaignActTwoImplementation(operation));
    assert_eq!(game.campaign.events().len(), 21);
    assert_eq!(
        game.campaign.current_objective(),
        CampaignObjectiveId::RelayImplementationComplete
    );
    assert_eq!(
        game.campaign.act_two_implementation_artifact(),
        Some(decision.artifact)
    );
    assert_eq!(game.campaign.act_two_emergency_authority_ticks(), 0);
    game
}

fn counterparty_event(
    state: &CampaignState,
    response: ActTwoCounterpartyResponseId,
) -> CampaignEvent {
    CampaignEvent {
        event_sequence: state.events().len() as u64 + 1,
        actor: "local-player".into(),
        actor_coord: actor_definition(NamedActorId::SableQuine).location.coord(),
        kind: CampaignEventKind::ActTwoCounterpartyRelianceResolved {
            institutional_choice: state.act_two_institutional_choice().unwrap(),
            handoff_disposition: state.act_two_handoff_disposition().unwrap(),
            handoff_mechanism: state.act_two_handoff_mechanism().unwrap(),
            historical_service_state: state.act_two_service_continuity().unwrap(),
            hearing_remedy: state.act_two_hearing_remedy().unwrap(),
            aftermath_service_state: state.act_two_aftermath_service().unwrap(),
            recovery_state: state.act_two_recovery_state().unwrap(),
            implementation_operation: state.act_two_implementation_operation().unwrap(),
            implementation_artifact: state.act_two_implementation_artifact().unwrap(),
            response,
            receipt: state.act_two_knowledge_receipt().unwrap(),
        },
    }
}

#[test]
fn every_phase9_artifact_has_exact_bounded_counterparty_reliance_and_replays() {
    let cases = [
        (
            ActTwoInstitutionalChoiceId::ReviewableEligibilityFirewall,
            ActTwoHandoffDispositionId::ContinuityFirst,
            ActTwoHearingRemedyId::ReviewedContinuity,
            ActTwoImplementationOperationId::FulfillService,
            ActTwoImplementationArtifactId::OrdinaryServiceUseReceipt,
            true,
        ),
        (
            ActTwoInstitutionalChoiceId::ReviewableEligibilityFirewall,
            ActTwoHandoffDispositionId::AuthorityBoundaryFirst,
            ActTwoHearingRemedyId::RecoveryAndClose,
            ActTwoImplementationOperationId::RecoverOrExport,
            ActTwoImplementationArtifactId::RecoveryReentryFiling,
            false,
        ),
        (
            ActTwoInstitutionalChoiceId::ReciprocalCredentialExit,
            ActTwoHandoffDispositionId::ContinuityFirst,
            ActTwoHearingRemedyId::ReviewedContinuity,
            ActTwoImplementationOperationId::FulfillService,
            ActTwoImplementationArtifactId::ReciprocalServiceUseReceipt,
            true,
        ),
        (
            ActTwoInstitutionalChoiceId::ReciprocalCredentialExit,
            ActTwoHandoffDispositionId::ContinuityFirst,
            ActTwoHearingRemedyId::ReviewedContinuity,
            ActTwoImplementationOperationId::RecoverOrExport,
            ActTwoImplementationArtifactId::PortableExitRecord,
            false,
        ),
        (
            ActTwoInstitutionalChoiceId::ReciprocalCredentialExit,
            ActTwoHandoffDispositionId::AuthorityBoundaryFirst,
            ActTwoHearingRemedyId::ReviewedContinuity,
            ActTwoImplementationOperationId::FulfillService,
            ActTwoImplementationArtifactId::FreshTermsServiceUseReceipt,
            true,
        ),
        (
            ActTwoInstitutionalChoiceId::ReviewableEligibilityFirewall,
            ActTwoHandoffDispositionId::ContinuityFirst,
            ActTwoHearingRemedyId::RecoveryAndClose,
            ActTwoImplementationOperationId::RecoverOrExport,
            ActTwoImplementationArtifactId::ClosureRecoveryExport,
            false,
        ),
        (
            ActTwoInstitutionalChoiceId::ReciprocalCredentialExit,
            ActTwoHandoffDispositionId::AuthorityBoundaryFirst,
            ActTwoHearingRemedyId::RecoveryAndClose,
            ActTwoImplementationOperationId::RecoverOrExport,
            ActTwoImplementationArtifactId::DurableClosureRecord,
            false,
        ),
    ];
    let mut seen = BTreeSet::new();

    for (choice, disposition, remedy, operation, expected_artifact, decline_available) in cases {
        let game = phase9_complete(choice, disposition, remedy, operation);
        let phase9 = game.campaign.clone();
        assert_eq!(phase9.events().len(), 21);
        assert_eq!(
            phase9.act_two_implementation_artifact(),
            Some(expected_artifact)
        );
        assert!(seen.insert(expected_artifact));
        let historical_provider_exit = phase9.act_two_provider_exit_exercised();
        let phase9_aftermath = phase9.act_two_aftermath_service();
        let phase9_recovery = phase9.act_two_recovery_state();
        let phase9_operation = phase9.act_two_implementation_operation();
        let sable = actor_definition(NamedActorId::SableQuine).location.coord();

        for response in ActTwoCounterpartyResponseId::ALL {
            let expected_available =
                response == ActTwoCounterpartyResponseId::RelyWithinScope || decline_available;
            let definition = act_two_counterparty_decision(expected_artifact, response);
            assert_eq!(definition.is_some(), expected_available);
            let mut state = phase9.clone();
            let before = state.clone();

            if let Some(definition) = definition {
                let before_charter = before
                    .faction(dialectic_grid::campaign::FactionId::CharterLeague)
                    .trust_basis_points;
                let before_capacity = before.act_two_counterparty_capacity();
                state
                    .resolve_act_two_counterparty_reliance(
                        "local-player",
                        sable,
                        response,
                        &game.learning_events,
                    )
                    .unwrap();

                assert_eq!(state.events().len(), 22);
                assert_eq!(
                    state.current_objective(),
                    CampaignObjectiveId::RelayCounterpartyRelianceComplete
                );
                assert_eq!(
                    state.act_two_implementation_artifact(),
                    Some(expected_artifact)
                );
                assert_eq!(state.act_two_implementation_operation(), phase9_operation);
                assert_eq!(state.act_two_aftermath_service(), phase9_aftermath);
                assert_eq!(state.act_two_recovery_state(), phase9_recovery);
                assert_eq!(
                    state.act_two_provider_exit_exercised(),
                    historical_provider_exit
                );
                assert_eq!(state.act_two_counterparty_response(), Some(response));
                assert_eq!(
                    state.act_two_counterparty_artifact(),
                    Some(definition.acknowledgment_artifact)
                );
                assert_eq!(
                    state.act_two_counterparty_capacity(),
                    before_capacity - definition.counterparty_capacity_cost
                );
                assert!(
                    state
                        .faction(dialectic_grid::campaign::FactionId::CharterLeague)
                        .trust_basis_points
                        > before_charter
                );
                assert_eq!(
                    state.act_two_counterparty_refusal_or_exit_observed(),
                    definition.refusal_or_exit_observed
                );
                assert_eq!(state.act_two_emergency_authority_ticks(), 0);
                assert_eq!(
                    CampaignState::replay_with_learning(state.events(), &game.learning_events)
                        .unwrap(),
                    state
                );
                assert!(matches!(
                    CampaignState::replay(state.events()),
                    Err(CampaignError::LearningReceipt(_))
                ));

                match expected_artifact {
                    ActTwoImplementationArtifactId::RecoveryReentryFiling => {
                        assert_eq!(
                            state.act_two_aftermath_service(),
                            Some(ActTwoAftermathServiceId::PausedWithRecovery)
                        );
                        assert!(!definition.activates_downstream_service);
                    }
                    ActTwoImplementationArtifactId::PortableExitRecord => {
                        assert!(state.act_two_counterparty_refusal_or_exit_observed());
                        assert!(!definition.activates_downstream_service);
                    }
                    ActTwoImplementationArtifactId::FreshTermsServiceUseReceipt => {
                        assert_eq!(
                            state.act_two_aftermath_service(),
                            Some(ActTwoAftermathServiceId::ReenteredFreshTerms)
                        );
                    }
                    ActTwoImplementationArtifactId::ClosureRecoveryExport => {
                        assert_eq!(
                            state.act_two_aftermath_service(),
                            Some(ActTwoAftermathServiceId::ClosedWithRecovery)
                        );
                        assert!(!definition.activates_downstream_service);
                    }
                    ActTwoImplementationArtifactId::DurableClosureRecord => {
                        assert_eq!(
                            state.act_two_aftermath_service(),
                            Some(ActTwoAftermathServiceId::DurableClosure)
                        );
                        assert_eq!(
                            state.act_two_recovery_state(),
                            Some(ActTwoRecoveryStateId::DurableClosure)
                        );
                        assert!(!definition.activates_downstream_service);
                    }
                    _ => {}
                }
            } else {
                assert!(state
                    .resolve_act_two_counterparty_reliance(
                        "local-player",
                        sable,
                        response,
                        &game.learning_events,
                    )
                    .is_err());
                assert_eq!(state, before);
            }
        }
    }

    assert_eq!(seen.len(), 7);
    assert_eq!(
        parse("counterparty rely").unwrap(),
        Command::CampaignActTwoCounterpartyReliance(ActTwoCounterpartyResponseId::RelyWithinScope)
    );
    assert_eq!(
        parse("counterparty decline").unwrap(),
        Command::CampaignActTwoCounterpartyReliance(
            ActTwoCounterpartyResponseId::DeclineNewService
        )
    );
    assert!(parse("counterparty emergency").is_err());
}

#[test]
fn counterparty_reliance_rejects_skips_tuple_artifact_route_actor_sequence_and_learning_atomically()
{
    let game = phase9_complete(
        ActTwoInstitutionalChoiceId::ReciprocalCredentialExit,
        ActTwoHandoffDispositionId::AuthorityBoundaryFirst,
        ActTwoHearingRemedyId::RecoveryAndClose,
        ActTwoImplementationOperationId::RecoverOrExport,
    );
    let valid_event = counterparty_event(
        &game.campaign,
        ActTwoCounterpartyResponseId::RelyWithinScope,
    );
    let receipt = game.campaign.act_two_knowledge_receipt().unwrap();
    let choice = game.campaign.act_two_institutional_choice().unwrap();
    let disposition = game.campaign.act_two_handoff_disposition().unwrap();
    let mechanism = game.campaign.act_two_handoff_mechanism().unwrap();
    let historical = game.campaign.act_two_service_continuity().unwrap();
    let remedy = game.campaign.act_two_hearing_remedy().unwrap();
    let aftermath = game.campaign.act_two_aftermath_service().unwrap();
    let recovery = game.campaign.act_two_recovery_state().unwrap();
    let operation = game.campaign.act_two_implementation_operation().unwrap();
    let artifact = game.campaign.act_two_implementation_artifact().unwrap();
    assert_eq!(
        artifact,
        ActTwoImplementationArtifactId::DurableClosureRecord
    );

    let phase8 = phase8_complete(
        ActTwoInstitutionalChoiceId::ReciprocalCredentialExit,
        ActTwoHandoffDispositionId::AuthorityBoundaryFirst,
        ActTwoHearingRemedyId::RecoveryAndClose,
    );
    let mut skipped = phase8.campaign.clone();
    let skipped_before = skipped.clone();
    let skipped_event = CampaignEvent {
        event_sequence: 21,
        ..valid_event.clone()
    };
    assert!(skipped
        .apply_event_with_learning(&skipped_event, &phase8.learning_events)
        .is_err());
    assert_eq!(skipped, skipped_before);

    let kind = |institutional_choice,
                handoff_disposition,
                handoff_mechanism,
                historical_service_state,
                hearing_remedy,
                aftermath_service_state,
                recovery_state,
                implementation_operation,
                implementation_artifact,
                response,
                receipt| {
        CampaignEventKind::ActTwoCounterpartyRelianceResolved {
            institutional_choice,
            handoff_disposition,
            handoff_mechanism,
            historical_service_state,
            hearing_remedy,
            aftermath_service_state,
            recovery_state,
            implementation_operation,
            implementation_artifact,
            response,
            receipt,
        }
    };
    let alternate_mechanism = if mechanism == ActTwoHandoffMechanismId::OrdinaryEligibilityReview {
        ActTwoHandoffMechanismId::EmergencyReviewBridge
    } else {
        ActTwoHandoffMechanismId::OrdinaryEligibilityReview
    };
    let forged_kinds = [
        kind(
            ActTwoInstitutionalChoiceId::ReviewableEligibilityFirewall,
            disposition,
            mechanism,
            historical,
            remedy,
            aftermath,
            recovery,
            operation,
            artifact,
            ActTwoCounterpartyResponseId::RelyWithinScope,
            receipt,
        ),
        kind(
            choice,
            ActTwoHandoffDispositionId::ContinuityFirst,
            mechanism,
            historical,
            remedy,
            aftermath,
            recovery,
            operation,
            artifact,
            ActTwoCounterpartyResponseId::RelyWithinScope,
            receipt,
        ),
        kind(
            choice,
            disposition,
            alternate_mechanism,
            historical,
            remedy,
            aftermath,
            recovery,
            operation,
            artifact,
            ActTwoCounterpartyResponseId::RelyWithinScope,
            receipt,
        ),
        kind(
            choice,
            disposition,
            mechanism,
            ActTwoServiceContinuityId::PausedPendingReview,
            remedy,
            aftermath,
            recovery,
            operation,
            artifact,
            ActTwoCounterpartyResponseId::RelyWithinScope,
            receipt,
        ),
        kind(
            choice,
            disposition,
            mechanism,
            historical,
            ActTwoHearingRemedyId::ReviewedContinuity,
            aftermath,
            recovery,
            operation,
            artifact,
            ActTwoCounterpartyResponseId::RelyWithinScope,
            receipt,
        ),
        kind(
            choice,
            disposition,
            mechanism,
            historical,
            remedy,
            ActTwoAftermathServiceId::ReviewedContinuity,
            recovery,
            operation,
            artifact,
            ActTwoCounterpartyResponseId::RelyWithinScope,
            receipt,
        ),
        kind(
            choice,
            disposition,
            mechanism,
            historical,
            remedy,
            aftermath,
            ActTwoRecoveryStateId::OrdinaryReviewComplete,
            operation,
            artifact,
            ActTwoCounterpartyResponseId::RelyWithinScope,
            receipt,
        ),
        kind(
            choice,
            disposition,
            mechanism,
            historical,
            remedy,
            aftermath,
            recovery,
            ActTwoImplementationOperationId::FulfillService,
            artifact,
            ActTwoCounterpartyResponseId::RelyWithinScope,
            receipt,
        ),
        kind(
            choice,
            disposition,
            mechanism,
            historical,
            remedy,
            aftermath,
            recovery,
            operation,
            ActTwoImplementationArtifactId::OrdinaryServiceUseReceipt,
            ActTwoCounterpartyResponseId::RelyWithinScope,
            receipt,
        ),
        kind(
            choice,
            disposition,
            mechanism,
            historical,
            remedy,
            aftermath,
            recovery,
            operation,
            artifact,
            ActTwoCounterpartyResponseId::DeclineNewService,
            receipt,
        ),
    ];
    for forged_kind in forged_kinds {
        let event = CampaignEvent {
            kind: forged_kind,
            ..valid_event.clone()
        };
        let mut state = game.campaign.clone();
        let before = state.clone();
        assert!(state
            .apply_event_with_learning(&event, &game.learning_events)
            .is_err());
        assert_eq!(state, before);
    }

    for event in [
        CampaignEvent {
            actor_coord: Coord::new(1, 1),
            ..valid_event.clone()
        },
        CampaignEvent {
            actor: "x".repeat(MAX_CAMPAIGN_ACTOR_BYTES + 1),
            ..valid_event.clone()
        },
        CampaignEvent {
            event_sequence: 23,
            ..valid_event.clone()
        },
    ] {
        let mut state = game.campaign.clone();
        let before = state.clone();
        assert!(state
            .apply_event_with_learning(&event, &game.learning_events)
            .is_err());
        assert_eq!(state, before);
    }

    let forged_receipt = dialectic_grid::campaign::CampaignKnowledgeReceipt {
        learning_event_sequence: receipt.learning_event_sequence - 1,
        ..receipt
    };
    let wrong_receipt_event = CampaignEvent {
        kind: kind(
            choice,
            disposition,
            mechanism,
            historical,
            remedy,
            aftermath,
            recovery,
            operation,
            artifact,
            ActTwoCounterpartyResponseId::RelyWithinScope,
            forged_receipt,
        ),
        ..valid_event.clone()
    };
    let mut wrong_receipt = game.campaign.clone();
    let before = wrong_receipt.clone();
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
            &game.learning_events[..game.learning_events.len() - 1],
        )
        .is_err());
    assert_eq!(stale_authority, before);

    let mut committed = game.campaign.clone();
    committed
        .apply_event_with_learning(&valid_event, &game.learning_events)
        .unwrap();
    assert_eq!(committed.events().len(), 22);
    assert_eq!(
        committed.current_objective(),
        CampaignObjectiveId::RelayCounterpartyRelianceComplete
    );
    assert_eq!(
        committed.act_two_aftermath_service(),
        Some(ActTwoAftermathServiceId::DurableClosure)
    );
    assert_eq!(
        committed.act_two_recovery_state(),
        Some(ActTwoRecoveryStateId::DurableClosure)
    );
    assert_eq!(committed.act_two_emergency_authority_ticks(), 0);

    for sequence in [22, 24] {
        let before = committed.clone();
        let event = CampaignEvent {
            event_sequence: sequence,
            ..valid_event.clone()
        };
        assert!(committed
            .apply_event_with_learning(&event, &game.learning_events)
            .is_err());
        assert_eq!(committed, before);
    }
}
