use std::collections::BTreeSet;

use dialectic_grid::campaign::{
    campaign_location, CampaignContractId, CampaignError, CampaignEvent, CampaignEventKind,
    CampaignLocationId, CampaignObjectiveId, CampaignState, EvidenceId, InferenceVerdict,
    VoluntaryContractDecision, MAX_CAMPAIGN_ACTOR_BYTES, PUBLIC_KEY_LAB_COORD,
};
use dialectic_grid::campaign_content::{
    act_two_counterparty_decision, act_two_downstream_decision, act_two_implementation_decision,
    actor_definition, branch_definition, ActOneBranchId, ActTwoActorId, ActTwoAftermathServiceId,
    ActTwoCounterpartyArtifactId, ActTwoCounterpartyResponseId, ActTwoDownstreamOperationId,
    ActTwoHandoffDispositionId, ActTwoHandoffMechanismId, ActTwoHearingRemedyId,
    ActTwoImplementationArtifactId, ActTwoImplementationOperationId, ActTwoInstitutionalChoiceId,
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

fn phase10_complete(
    choice: ActTwoInstitutionalChoiceId,
    disposition: ActTwoHandoffDispositionId,
    remedy: ActTwoHearingRemedyId,
    implementation_operation: ActTwoImplementationOperationId,
    response: ActTwoCounterpartyResponseId,
) -> Game {
    let mut game = phase9_complete(choice, disposition, remedy, implementation_operation);
    game.player.pos = actor_definition(NamedActorId::SableQuine).location.coord();
    game.execute(Command::CampaignActTwoCounterpartyReliance(response));
    assert_eq!(game.campaign.events().len(), 22);
    assert_eq!(
        game.campaign.current_objective(),
        CampaignObjectiveId::RelayCounterpartyRelianceComplete
    );
    assert!(game.campaign.act_two_counterparty_artifact().is_some());
    assert_eq!(game.campaign.act_two_emergency_authority_ticks(), 0);
    game
}

fn downstream_event(
    state: &CampaignState,
    operation: ActTwoDownstreamOperationId,
) -> CampaignEvent {
    CampaignEvent {
        event_sequence: state.events().len() as u64 + 1,
        actor: "local-player".into(),
        actor_coord: actor_definition(NamedActorId::ImaniCross).location.coord(),
        kind: CampaignEventKind::ActTwoDownstreamObligationCompleted {
            institutional_choice: state.act_two_institutional_choice().unwrap(),
            handoff_disposition: state.act_two_handoff_disposition().unwrap(),
            handoff_mechanism: state.act_two_handoff_mechanism().unwrap(),
            historical_service_state: state.act_two_service_continuity().unwrap(),
            hearing_remedy: state.act_two_hearing_remedy().unwrap(),
            aftermath_service_state: state.act_two_aftermath_service().unwrap(),
            recovery_state: state.act_two_recovery_state().unwrap(),
            implementation_operation: state.act_two_implementation_operation().unwrap(),
            implementation_artifact: state.act_two_implementation_artifact().unwrap(),
            counterparty_response: state.act_two_counterparty_response().unwrap(),
            counterparty_artifact: state.act_two_counterparty_artifact().unwrap(),
            operation,
            receipt: state.act_two_knowledge_receipt().unwrap(),
        },
    }
}

#[test]
fn every_phase10_local_artifact_has_exact_bounded_harbor_obligation_and_replays() {
    let cases = [
        (
            ActTwoInstitutionalChoiceId::ReviewableEligibilityFirewall,
            ActTwoHandoffDispositionId::ContinuityFirst,
            ActTwoHearingRemedyId::ReviewedContinuity,
            ActTwoImplementationOperationId::FulfillService,
        ),
        (
            ActTwoInstitutionalChoiceId::ReviewableEligibilityFirewall,
            ActTwoHandoffDispositionId::AuthorityBoundaryFirst,
            ActTwoHearingRemedyId::RecoveryAndClose,
            ActTwoImplementationOperationId::RecoverOrExport,
        ),
        (
            ActTwoInstitutionalChoiceId::ReciprocalCredentialExit,
            ActTwoHandoffDispositionId::ContinuityFirst,
            ActTwoHearingRemedyId::ReviewedContinuity,
            ActTwoImplementationOperationId::FulfillService,
        ),
        (
            ActTwoInstitutionalChoiceId::ReciprocalCredentialExit,
            ActTwoHandoffDispositionId::ContinuityFirst,
            ActTwoHearingRemedyId::ReviewedContinuity,
            ActTwoImplementationOperationId::RecoverOrExport,
        ),
        (
            ActTwoInstitutionalChoiceId::ReciprocalCredentialExit,
            ActTwoHandoffDispositionId::AuthorityBoundaryFirst,
            ActTwoHearingRemedyId::ReviewedContinuity,
            ActTwoImplementationOperationId::FulfillService,
        ),
        (
            ActTwoInstitutionalChoiceId::ReviewableEligibilityFirewall,
            ActTwoHandoffDispositionId::ContinuityFirst,
            ActTwoHearingRemedyId::RecoveryAndClose,
            ActTwoImplementationOperationId::RecoverOrExport,
        ),
        (
            ActTwoInstitutionalChoiceId::ReciprocalCredentialExit,
            ActTwoHandoffDispositionId::AuthorityBoundaryFirst,
            ActTwoHearingRemedyId::RecoveryAndClose,
            ActTwoImplementationOperationId::RecoverOrExport,
        ),
    ];
    let mut seen = BTreeSet::new();

    for (choice, disposition, remedy, implementation_operation) in cases {
        let phase9 = phase9_complete(choice, disposition, remedy, implementation_operation);
        let implementation_artifact = phase9.campaign.act_two_implementation_artifact().unwrap();
        for response in ActTwoCounterpartyResponseId::ALL {
            let Some(counterparty_definition) =
                act_two_counterparty_decision(implementation_artifact, response)
            else {
                continue;
            };
            let game = phase10_complete(
                choice,
                disposition,
                remedy,
                implementation_operation,
                response,
            );
            let phase10 = game.campaign.clone();
            let local_artifact = phase10.act_two_counterparty_artifact().unwrap();
            assert_eq!(
                local_artifact,
                counterparty_definition.acknowledgment_artifact
            );
            seen.insert(local_artifact);

            let historical_provider_exit = phase10.act_two_provider_exit_exercised();
            let historical_counterparty_capacity = phase10.act_two_counterparty_capacity();
            let historical_counterparty_refusal =
                phase10.act_two_counterparty_refusal_or_exit_observed();
            let phase10_aftermath = phase10.act_two_aftermath_service();
            let phase10_recovery = phase10.act_two_recovery_state();
            let phase10_operation = phase10.act_two_implementation_operation();
            let phase10_implementation_artifact = phase10.act_two_implementation_artifact();
            let imani = actor_definition(NamedActorId::ImaniCross).location.coord();

            for operation in ActTwoDownstreamOperationId::ALL {
                let definition = act_two_downstream_decision(local_artifact, operation);
                let mut state = phase10.clone();
                let before = state.clone();

                if let Some(definition) = definition {
                    let before_harbor = before
                        .faction(dialectic_grid::campaign::FactionId::HarborMutual)
                        .trust_basis_points;
                    let before_capacity = before.act_two_harbor_coordination_capacity();
                    state
                        .complete_act_two_downstream_obligation(
                            "local-player",
                            imani,
                            operation,
                            &game.learning_events,
                        )
                        .unwrap();

                    assert_eq!(state.events().len(), 23);
                    assert_eq!(
                        state.current_objective(),
                        CampaignObjectiveId::RelayDownstreamObligationComplete
                    );
                    assert_eq!(state.act_two_counterparty_response(), Some(response));
                    assert_eq!(state.act_two_counterparty_artifact(), Some(local_artifact));
                    assert_eq!(
                        state.act_two_counterparty_capacity(),
                        historical_counterparty_capacity
                    );
                    assert_eq!(
                        state.act_two_counterparty_refusal_or_exit_observed(),
                        historical_counterparty_refusal
                    );
                    assert_eq!(state.act_two_implementation_operation(), phase10_operation);
                    assert_eq!(
                        state.act_two_implementation_artifact(),
                        phase10_implementation_artifact
                    );
                    assert_eq!(state.act_two_aftermath_service(), phase10_aftermath);
                    assert_eq!(state.act_two_recovery_state(), phase10_recovery);
                    assert_eq!(
                        state.act_two_provider_exit_exercised(),
                        historical_provider_exit
                    );
                    assert_eq!(state.act_two_downstream_operation(), Some(operation));
                    assert_eq!(
                        state.act_two_downstream_artifact(),
                        Some(definition.local_artifact)
                    );
                    assert_eq!(
                        state.act_two_harbor_coordination_capacity(),
                        before_capacity - definition.harbor_capacity_cost
                    );
                    assert!(
                        state
                            .faction(dialectic_grid::campaign::FactionId::HarborMutual)
                            .trust_basis_points
                            > before_harbor
                    );
                    assert_eq!(
                        state.act_two_downstream_refusal_or_reroute_observed(),
                        definition.refusal_or_reroute_observed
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

                    match local_artifact {
                        ActTwoCounterpartyArtifactId::OrdinaryServiceRefusalRecord
                        | ActTwoCounterpartyArtifactId::ReciprocalServiceRefusalRecord
                        | ActTwoCounterpartyArtifactId::FreshTermsServiceRefusalRecord => {
                            assert_eq!(response, ActTwoCounterpartyResponseId::DeclineNewService);
                            assert!(!definition.activates_scoped_service);
                            assert!(state.act_two_counterparty_refusal_or_exit_observed());
                            assert!(state.act_two_downstream_refusal_or_reroute_observed());
                        }
                        ActTwoCounterpartyArtifactId::RecoveryFilingAcknowledgment => {
                            assert_eq!(
                                state.act_two_aftermath_service(),
                                Some(ActTwoAftermathServiceId::PausedWithRecovery)
                            );
                            assert!(!definition.activates_scoped_service);
                        }
                        ActTwoCounterpartyArtifactId::PortableExitAcknowledgment => {
                            assert!(state.act_two_provider_exit_exercised());
                            assert!(!definition.activates_scoped_service);
                        }
                        ActTwoCounterpartyArtifactId::RecoveryExportAcknowledgment => {
                            assert_eq!(
                                state.act_two_aftermath_service(),
                                Some(ActTwoAftermathServiceId::ClosedWithRecovery)
                            );
                            assert!(!definition.activates_scoped_service);
                        }
                        ActTwoCounterpartyArtifactId::ClosureAcknowledgment => {
                            assert_eq!(
                                state.act_two_aftermath_service(),
                                Some(ActTwoAftermathServiceId::DurableClosure)
                            );
                            assert_eq!(
                                state.act_two_recovery_state(),
                                Some(ActTwoRecoveryStateId::DurableClosure)
                            );
                            assert!(!definition.activates_scoped_service);
                        }
                        _ => {}
                    }
                } else {
                    assert!(state
                        .complete_act_two_downstream_obligation(
                            "local-player",
                            imani,
                            operation,
                            &game.learning_events,
                        )
                        .is_err());
                    assert_eq!(state, before);
                }
            }
        }
    }

    assert_eq!(seen.len(), 10);
    assert_eq!(
        parse("harbor coordinate").unwrap(),
        Command::CampaignActTwoDownstreamObligation(ActTwoDownstreamOperationId::CoordinateHandoff)
    );
    assert_eq!(
        parse("harbor reroute").unwrap(),
        Command::CampaignActTwoDownstreamObligation(ActTwoDownstreamOperationId::RerouteOrRecord)
    );
    assert!(parse("harbor emergency").is_err());
}

#[test]
fn harbor_downstream_rejects_skips_tuple_artifact_operation_route_actor_sequence_and_learning_atomically(
) {
    let game = phase10_complete(
        ActTwoInstitutionalChoiceId::ReciprocalCredentialExit,
        ActTwoHandoffDispositionId::AuthorityBoundaryFirst,
        ActTwoHearingRemedyId::RecoveryAndClose,
        ActTwoImplementationOperationId::RecoverOrExport,
        ActTwoCounterpartyResponseId::RelyWithinScope,
    );
    assert_eq!(
        game.campaign.act_two_counterparty_artifact(),
        Some(ActTwoCounterpartyArtifactId::ClosureAcknowledgment)
    );
    let valid_event = downstream_event(
        &game.campaign,
        ActTwoDownstreamOperationId::CoordinateHandoff,
    );
    let receipt = game.campaign.act_two_knowledge_receipt().unwrap();
    let choice = game.campaign.act_two_institutional_choice().unwrap();
    let disposition = game.campaign.act_two_handoff_disposition().unwrap();
    let mechanism = game.campaign.act_two_handoff_mechanism().unwrap();
    let historical = game.campaign.act_two_service_continuity().unwrap();
    let remedy = game.campaign.act_two_hearing_remedy().unwrap();
    let aftermath = game.campaign.act_two_aftermath_service().unwrap();
    let recovery = game.campaign.act_two_recovery_state().unwrap();
    let implementation_operation = game.campaign.act_two_implementation_operation().unwrap();
    let implementation_artifact = game.campaign.act_two_implementation_artifact().unwrap();
    let counterparty_response = game.campaign.act_two_counterparty_response().unwrap();
    let counterparty_artifact = game.campaign.act_two_counterparty_artifact().unwrap();

    let phase9 = phase9_complete(
        ActTwoInstitutionalChoiceId::ReciprocalCredentialExit,
        ActTwoHandoffDispositionId::AuthorityBoundaryFirst,
        ActTwoHearingRemedyId::RecoveryAndClose,
        ActTwoImplementationOperationId::RecoverOrExport,
    );
    let mut skipped = phase9.campaign.clone();
    let skipped_before = skipped.clone();
    let skipped_event = CampaignEvent {
        event_sequence: 22,
        ..valid_event.clone()
    };
    assert!(skipped
        .apply_event_with_learning(&skipped_event, &phase9.learning_events)
        .is_err());
    assert_eq!(skipped, skipped_before);

    let kind = |institutional_choice,
                handoff_disposition,
                handoff_mechanism,
                historical_service_state,
                hearing_remedy,
                aftermath_service_state,
                recovery_state,
                phase9_operation,
                phase9_artifact,
                phase10_response,
                phase10_artifact,
                operation,
                receipt| {
        CampaignEventKind::ActTwoDownstreamObligationCompleted {
            institutional_choice,
            handoff_disposition,
            handoff_mechanism,
            historical_service_state,
            hearing_remedy,
            aftermath_service_state,
            recovery_state,
            implementation_operation: phase9_operation,
            implementation_artifact: phase9_artifact,
            counterparty_response: phase10_response,
            counterparty_artifact: phase10_artifact,
            operation,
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
            implementation_operation,
            implementation_artifact,
            counterparty_response,
            counterparty_artifact,
            ActTwoDownstreamOperationId::CoordinateHandoff,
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
            implementation_operation,
            implementation_artifact,
            counterparty_response,
            counterparty_artifact,
            ActTwoDownstreamOperationId::CoordinateHandoff,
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
            implementation_operation,
            implementation_artifact,
            counterparty_response,
            counterparty_artifact,
            ActTwoDownstreamOperationId::CoordinateHandoff,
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
            implementation_operation,
            implementation_artifact,
            counterparty_response,
            counterparty_artifact,
            ActTwoDownstreamOperationId::CoordinateHandoff,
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
            implementation_operation,
            implementation_artifact,
            counterparty_response,
            counterparty_artifact,
            ActTwoDownstreamOperationId::CoordinateHandoff,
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
            implementation_operation,
            implementation_artifact,
            counterparty_response,
            counterparty_artifact,
            ActTwoDownstreamOperationId::CoordinateHandoff,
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
            implementation_operation,
            implementation_artifact,
            counterparty_response,
            counterparty_artifact,
            ActTwoDownstreamOperationId::CoordinateHandoff,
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
            implementation_artifact,
            counterparty_response,
            counterparty_artifact,
            ActTwoDownstreamOperationId::CoordinateHandoff,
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
            implementation_operation,
            ActTwoImplementationArtifactId::OrdinaryServiceUseReceipt,
            counterparty_response,
            counterparty_artifact,
            ActTwoDownstreamOperationId::CoordinateHandoff,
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
            implementation_operation,
            implementation_artifact,
            ActTwoCounterpartyResponseId::DeclineNewService,
            counterparty_artifact,
            ActTwoDownstreamOperationId::CoordinateHandoff,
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
            implementation_operation,
            implementation_artifact,
            counterparty_response,
            ActTwoCounterpartyArtifactId::OrdinaryServiceHandoff,
            ActTwoDownstreamOperationId::CoordinateHandoff,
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

    let mut unavailable = game.campaign.clone();
    let before = unavailable.clone();
    assert!(unavailable
        .complete_act_two_downstream_obligation(
            "local-player",
            actor_definition(NamedActorId::ImaniCross).location.coord(),
            ActTwoDownstreamOperationId::RerouteOrRecord,
            &game.learning_events,
        )
        .is_err());
    assert_eq!(unavailable, before);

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
            event_sequence: 22,
            ..valid_event.clone()
        },
        CampaignEvent {
            event_sequence: 24,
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
            implementation_operation,
            implementation_artifact,
            counterparty_response,
            counterparty_artifact,
            ActTwoDownstreamOperationId::CoordinateHandoff,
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
    assert_eq!(committed.events().len(), 23);
    assert_eq!(
        committed.current_objective(),
        CampaignObjectiveId::RelayDownstreamObligationComplete
    );
    assert_eq!(
        committed.act_two_counterparty_artifact(),
        Some(ActTwoCounterpartyArtifactId::ClosureAcknowledgment)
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

    for sequence in [23, 25] {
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
