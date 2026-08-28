use std::collections::BTreeSet;

use dialectic_grid::campaign::{
    campaign_location, CampaignContractId, CampaignError, CampaignEvent, CampaignEventKind,
    CampaignLocationId, CampaignObjectiveId, CampaignState, EvidenceId, InferenceVerdict,
    VoluntaryContractDecision, MAX_CAMPAIGN_ACTOR_BYTES, PUBLIC_KEY_LAB_COORD,
};
use dialectic_grid::campaign_content::{
    act_two_civic_consequence_decision, act_two_counterparty_decision, act_two_downstream_decision,
    act_two_implementation_decision, actor_definition, branch_definition, ActOneBranchId,
    ActTwoActorId, ActTwoAftermathServiceId, ActTwoCivicConsequenceOperationId,
    ActTwoCounterpartyArtifactId, ActTwoCounterpartyResponseId, ActTwoDownstreamArtifactId,
    ActTwoDownstreamOperationId, ActTwoHandoffDispositionId, ActTwoHandoffMechanismId,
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

fn phase11_complete(
    choice: ActTwoInstitutionalChoiceId,
    disposition: ActTwoHandoffDispositionId,
    remedy: ActTwoHearingRemedyId,
    implementation_operation: ActTwoImplementationOperationId,
    response: ActTwoCounterpartyResponseId,
    downstream_operation: ActTwoDownstreamOperationId,
) -> Game {
    let mut game = phase10_complete(
        choice,
        disposition,
        remedy,
        implementation_operation,
        response,
    );
    game.player.pos = actor_definition(NamedActorId::ImaniCross).location.coord();
    game.execute(Command::CampaignActTwoDownstreamObligation(
        downstream_operation,
    ));
    assert_eq!(game.campaign.events().len(), 23);
    assert_eq!(
        game.campaign.current_objective(),
        CampaignObjectiveId::RelayDownstreamObligationComplete
    );
    assert!(game.campaign.act_two_downstream_artifact().is_some());
    assert_eq!(game.campaign.act_two_emergency_authority_ticks(), 0);
    game
}

fn civic_event(
    state: &CampaignState,
    operation: ActTwoCivicConsequenceOperationId,
) -> CampaignEvent {
    CampaignEvent {
        event_sequence: state.events().len() as u64 + 1,
        actor: "local-player".into(),
        actor_coord: TIDEGATE_SWITCHYARD.coord,
        kind: CampaignEventKind::ActTwoCivicSettlementCompleted {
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
            downstream_operation: state.act_two_downstream_operation().unwrap(),
            downstream_artifact: state.act_two_downstream_artifact().unwrap(),
            operation,
            receipt: state.act_two_knowledge_receipt().unwrap(),
        },
    }
}

#[test]
fn every_phase11_local_artifact_has_bounded_tidegate_consequence_and_replays() {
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
            if act_two_counterparty_decision(implementation_artifact, response).is_none() {
                continue;
            }
            let phase10 = phase10_complete(
                choice,
                disposition,
                remedy,
                implementation_operation,
                response,
            );
            let counterparty_artifact = phase10.campaign.act_two_counterparty_artifact().unwrap();
            for downstream_operation in ActTwoDownstreamOperationId::ALL {
                let Some(downstream_definition) =
                    act_two_downstream_decision(counterparty_artifact, downstream_operation)
                else {
                    continue;
                };
                let game = phase11_complete(
                    choice,
                    disposition,
                    remedy,
                    implementation_operation,
                    response,
                    downstream_operation,
                );
                let phase11 = game.campaign.clone();
                let downstream_artifact = phase11.act_two_downstream_artifact().unwrap();
                assert_eq!(downstream_artifact, downstream_definition.local_artifact);
                seen.insert(downstream_artifact);

                let historical_phase10_response = phase11.act_two_counterparty_response();
                let historical_phase10_artifact = phase11.act_two_counterparty_artifact();
                let historical_phase11_operation = phase11.act_two_downstream_operation();
                let historical_phase11_artifact = phase11.act_two_downstream_artifact();
                let historical_aftermath = phase11.act_two_aftermath_service();
                let historical_recovery = phase11.act_two_recovery_state();
                let historical_provider_exit = phase11.act_two_provider_exit_exercised();

                for operation in ActTwoCivicConsequenceOperationId::ALL {
                    let definition =
                        act_two_civic_consequence_decision(downstream_artifact, operation);
                    let mut state = phase11.clone();
                    let before = state.clone();
                    if let Some(definition) = definition {
                        let before_mesh =
                            before.faction(dialectic_grid::campaign::FactionId::Meshwrights);
                        if before_mesh.capacity < definition.meshwright_capacity_cost {
                            assert!(state
                                .complete_act_two_civic_consequence(
                                    "local-player",
                                    TIDEGATE_SWITCHYARD.coord,
                                    operation,
                                    &game.learning_events,
                                )
                                .is_err());
                            assert_eq!(state, before);
                            continue;
                        }
                        state
                            .complete_act_two_civic_consequence(
                                "local-player",
                                TIDEGATE_SWITCHYARD.coord,
                                operation,
                                &game.learning_events,
                            )
                            .unwrap();
                        assert_eq!(state.events().len(), 24);
                        assert_eq!(
                            state.current_objective(),
                            CampaignObjectiveId::RelayCivicSettlementComplete
                        );
                        assert_eq!(
                            state.act_two_counterparty_response(),
                            historical_phase10_response
                        );
                        assert_eq!(
                            state.act_two_counterparty_artifact(),
                            historical_phase10_artifact
                        );
                        assert_eq!(
                            state.act_two_downstream_operation(),
                            historical_phase11_operation
                        );
                        assert_eq!(
                            state.act_two_downstream_artifact(),
                            historical_phase11_artifact
                        );
                        assert_eq!(state.act_two_aftermath_service(), historical_aftermath);
                        assert_eq!(state.act_two_recovery_state(), historical_recovery);
                        assert_eq!(
                            state.act_two_provider_exit_exercised(),
                            historical_provider_exit
                        );
                        assert_eq!(state.act_two_civic_consequence_operation(), Some(operation));
                        assert_eq!(
                            state.act_two_civic_consequence_artifact(),
                            Some(definition.local_artifact)
                        );
                        let after_mesh =
                            state.faction(dialectic_grid::campaign::FactionId::Meshwrights);
                        assert_eq!(
                            after_mesh.capacity,
                            before_mesh.capacity - definition.meshwright_capacity_cost
                        );
                        assert!(after_mesh.trust_basis_points > before_mesh.trust_basis_points);
                        assert_eq!(
                            state.act_two_civic_nonfulfillment_or_nonservice_observed(),
                            definition.nonfulfillment_or_nonservice_observed
                        );
                        assert_eq!(state.act_two_emergency_authority_ticks(), 0);
                        assert_eq!(
                            CampaignState::replay_with_learning(
                                state.events(),
                                &game.learning_events
                            )
                            .unwrap(),
                            state
                        );
                        assert!(matches!(
                            CampaignState::replay(state.events()),
                            Err(CampaignError::LearningReceipt(_))
                        ));

                        if matches!(
                            downstream_artifact,
                            ActTwoDownstreamArtifactId::OrdinaryServiceReroute
                                | ActTwoDownstreamArtifactId::OrdinaryRefusalReroute
                                | ActTwoDownstreamArtifactId::ReciprocalServiceReroute
                                | ActTwoDownstreamArtifactId::ReciprocalRefusalReroute
                                | ActTwoDownstreamArtifactId::FreshTermsServiceReroute
                                | ActTwoDownstreamArtifactId::FreshTermsRefusalReroute
                                | ActTwoDownstreamArtifactId::RecoveryFilingHandoff
                                | ActTwoDownstreamArtifactId::PortableExitHandoff
                                | ActTwoDownstreamArtifactId::RecoveryExportHandoff
                                | ActTwoDownstreamArtifactId::ClosureRecordHandoff
                        ) {
                            assert!(!definition.treats_source_as_fulfilled_service);
                            assert!(state.act_two_civic_nonfulfillment_or_nonservice_observed());
                        }
                    } else {
                        assert_eq!(
                            downstream_artifact,
                            ActTwoDownstreamArtifactId::ClosureRecordHandoff
                        );
                        assert_eq!(
                            operation,
                            ActTwoCivicConsequenceOperationId::RouteThroughInterop
                        );
                        assert!(state
                            .complete_act_two_civic_consequence(
                                "local-player",
                                TIDEGATE_SWITCHYARD.coord,
                                operation,
                                &game.learning_events,
                            )
                            .is_err());
                        assert_eq!(state, before);
                    }
                }
            }
        }
    }

    assert_eq!(seen.len(), 13);
    assert_eq!(
        parse("interop route").unwrap(),
        Command::CampaignActTwoCivicConsequence(
            ActTwoCivicConsequenceOperationId::RouteThroughInterop
        )
    );
    assert_eq!(
        parse("interop record").unwrap(),
        Command::CampaignActTwoCivicConsequence(ActTwoCivicConsequenceOperationId::RecordOutcome)
    );
    assert!(parse("interop emergency").is_err());
}

#[test]
fn tidegate_civic_settlement_rejects_skips_tuple_artifacts_route_actor_sequence_and_learning_atomically(
) {
    let game = phase11_complete(
        ActTwoInstitutionalChoiceId::ReciprocalCredentialExit,
        ActTwoHandoffDispositionId::AuthorityBoundaryFirst,
        ActTwoHearingRemedyId::RecoveryAndClose,
        ActTwoImplementationOperationId::RecoverOrExport,
        ActTwoCounterpartyResponseId::RelyWithinScope,
        ActTwoDownstreamOperationId::CoordinateHandoff,
    );
    assert_eq!(
        game.campaign.act_two_downstream_artifact(),
        Some(ActTwoDownstreamArtifactId::ClosureRecordHandoff)
    );
    let valid_event = civic_event(
        &game.campaign,
        ActTwoCivicConsequenceOperationId::RecordOutcome,
    );
    let receipt = game.campaign.act_two_knowledge_receipt().unwrap();

    let phase10 = phase10_complete(
        ActTwoInstitutionalChoiceId::ReciprocalCredentialExit,
        ActTwoHandoffDispositionId::AuthorityBoundaryFirst,
        ActTwoHearingRemedyId::RecoveryAndClose,
        ActTwoImplementationOperationId::RecoverOrExport,
        ActTwoCounterpartyResponseId::RelyWithinScope,
    );
    let mut skipped = phase10.campaign.clone();
    let before = skipped.clone();
    let skipped_event = CampaignEvent {
        event_sequence: 23,
        ..valid_event.clone()
    };
    assert!(skipped
        .apply_event_with_learning(&skipped_event, &phase10.learning_events)
        .is_err());
    assert_eq!(skipped, before);

    let mut forged_events = Vec::new();
    if let CampaignEventKind::ActTwoCivicSettlementCompleted {
        institutional_choice,
        handoff_disposition,
        handoff_mechanism,
        historical_service_state,
        hearing_remedy,
        aftermath_service_state,
        recovery_state,
        implementation_operation,
        implementation_artifact,
        counterparty_response,
        counterparty_artifact,
        downstream_operation,
        downstream_artifact,
        operation,
        receipt,
    } = valid_event.kind
    {
        let base = |institutional_choice,
                    handoff_disposition,
                    handoff_mechanism,
                    historical_service_state,
                    hearing_remedy,
                    aftermath_service_state,
                    recovery_state,
                    implementation_operation,
                    implementation_artifact,
                    counterparty_response,
                    counterparty_artifact,
                    downstream_operation,
                    downstream_artifact,
                    operation,
                    receipt| CampaignEventKind::ActTwoCivicSettlementCompleted {
            institutional_choice,
            handoff_disposition,
            handoff_mechanism,
            historical_service_state,
            hearing_remedy,
            aftermath_service_state,
            recovery_state,
            implementation_operation,
            implementation_artifact,
            counterparty_response,
            counterparty_artifact,
            downstream_operation,
            downstream_artifact,
            operation,
            receipt,
        };
        forged_events = vec![
            base(
                ActTwoInstitutionalChoiceId::ReviewableEligibilityFirewall,
                handoff_disposition,
                handoff_mechanism,
                historical_service_state,
                hearing_remedy,
                aftermath_service_state,
                recovery_state,
                implementation_operation,
                implementation_artifact,
                counterparty_response,
                counterparty_artifact,
                downstream_operation,
                downstream_artifact,
                operation,
                receipt,
            ),
            base(
                institutional_choice,
                ActTwoHandoffDispositionId::ContinuityFirst,
                handoff_mechanism,
                historical_service_state,
                hearing_remedy,
                aftermath_service_state,
                recovery_state,
                implementation_operation,
                implementation_artifact,
                counterparty_response,
                counterparty_artifact,
                downstream_operation,
                downstream_artifact,
                operation,
                receipt,
            ),
            base(
                institutional_choice,
                handoff_disposition,
                ActTwoHandoffMechanismId::OrdinaryEligibilityReview,
                historical_service_state,
                hearing_remedy,
                aftermath_service_state,
                recovery_state,
                implementation_operation,
                implementation_artifact,
                counterparty_response,
                counterparty_artifact,
                downstream_operation,
                downstream_artifact,
                operation,
                receipt,
            ),
            base(
                institutional_choice,
                handoff_disposition,
                handoff_mechanism,
                ActTwoServiceContinuityId::PausedPendingReview,
                hearing_remedy,
                aftermath_service_state,
                recovery_state,
                implementation_operation,
                implementation_artifact,
                counterparty_response,
                counterparty_artifact,
                downstream_operation,
                downstream_artifact,
                operation,
                receipt,
            ),
            base(
                institutional_choice,
                handoff_disposition,
                handoff_mechanism,
                historical_service_state,
                ActTwoHearingRemedyId::ReviewedContinuity,
                aftermath_service_state,
                recovery_state,
                implementation_operation,
                implementation_artifact,
                counterparty_response,
                counterparty_artifact,
                downstream_operation,
                downstream_artifact,
                operation,
                receipt,
            ),
            base(
                institutional_choice,
                handoff_disposition,
                handoff_mechanism,
                historical_service_state,
                hearing_remedy,
                ActTwoAftermathServiceId::ReviewedContinuity,
                recovery_state,
                implementation_operation,
                implementation_artifact,
                counterparty_response,
                counterparty_artifact,
                downstream_operation,
                downstream_artifact,
                operation,
                receipt,
            ),
            base(
                institutional_choice,
                handoff_disposition,
                handoff_mechanism,
                historical_service_state,
                hearing_remedy,
                aftermath_service_state,
                ActTwoRecoveryStateId::OrdinaryReviewComplete,
                implementation_operation,
                implementation_artifact,
                counterparty_response,
                counterparty_artifact,
                downstream_operation,
                downstream_artifact,
                operation,
                receipt,
            ),
            base(
                institutional_choice,
                handoff_disposition,
                handoff_mechanism,
                historical_service_state,
                hearing_remedy,
                aftermath_service_state,
                recovery_state,
                ActTwoImplementationOperationId::FulfillService,
                implementation_artifact,
                counterparty_response,
                counterparty_artifact,
                downstream_operation,
                downstream_artifact,
                operation,
                receipt,
            ),
            base(
                institutional_choice,
                handoff_disposition,
                handoff_mechanism,
                historical_service_state,
                hearing_remedy,
                aftermath_service_state,
                recovery_state,
                implementation_operation,
                ActTwoImplementationArtifactId::OrdinaryServiceUseReceipt,
                counterparty_response,
                counterparty_artifact,
                downstream_operation,
                downstream_artifact,
                operation,
                receipt,
            ),
            base(
                institutional_choice,
                handoff_disposition,
                handoff_mechanism,
                historical_service_state,
                hearing_remedy,
                aftermath_service_state,
                recovery_state,
                implementation_operation,
                implementation_artifact,
                ActTwoCounterpartyResponseId::DeclineNewService,
                counterparty_artifact,
                downstream_operation,
                downstream_artifact,
                operation,
                receipt,
            ),
            base(
                institutional_choice,
                handoff_disposition,
                handoff_mechanism,
                historical_service_state,
                hearing_remedy,
                aftermath_service_state,
                recovery_state,
                implementation_operation,
                implementation_artifact,
                counterparty_response,
                ActTwoCounterpartyArtifactId::OrdinaryServiceHandoff,
                downstream_operation,
                downstream_artifact,
                operation,
                receipt,
            ),
            base(
                institutional_choice,
                handoff_disposition,
                handoff_mechanism,
                historical_service_state,
                hearing_remedy,
                aftermath_service_state,
                recovery_state,
                implementation_operation,
                implementation_artifact,
                counterparty_response,
                counterparty_artifact,
                ActTwoDownstreamOperationId::RerouteOrRecord,
                downstream_artifact,
                operation,
                receipt,
            ),
            base(
                institutional_choice,
                handoff_disposition,
                handoff_mechanism,
                historical_service_state,
                hearing_remedy,
                aftermath_service_state,
                recovery_state,
                implementation_operation,
                implementation_artifact,
                counterparty_response,
                counterparty_artifact,
                downstream_operation,
                ActTwoDownstreamArtifactId::OrdinaryServiceSettlement,
                operation,
                receipt,
            ),
        ];
    }
    for kind in forged_events {
        let mut state = game.campaign.clone();
        let before = state.clone();
        let event = CampaignEvent {
            kind,
            ..valid_event.clone()
        };
        assert!(state
            .apply_event_with_learning(&event, &game.learning_events)
            .is_err());
        assert_eq!(state, before);
    }

    let mut unavailable = game.campaign.clone();
    let before = unavailable.clone();
    assert!(unavailable
        .complete_act_two_civic_consequence(
            "local-player",
            TIDEGATE_SWITCHYARD.coord,
            ActTwoCivicConsequenceOperationId::RouteThroughInterop,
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
            event_sequence: 23,
            ..valid_event.clone()
        },
        CampaignEvent {
            event_sequence: 25,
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
    let mut wrong_receipt_event = valid_event.clone();
    if let CampaignEventKind::ActTwoCivicSettlementCompleted { receipt, .. } =
        &mut wrong_receipt_event.kind
    {
        *receipt = forged_receipt;
    }
    let mut state = game.campaign.clone();
    let before = state.clone();
    assert!(state
        .apply_event_with_learning(&wrong_receipt_event, &game.learning_events)
        .is_err());
    assert_eq!(state, before);

    let mut missing = game.campaign.clone();
    let before = missing.clone();
    assert!(matches!(
        missing.apply_event(&valid_event),
        Err(CampaignError::LearningReceipt(_))
    ));
    assert_eq!(missing, before);

    let mut stale = game.campaign.clone();
    let before = stale.clone();
    assert!(stale
        .apply_event_with_learning(
            &valid_event,
            &game.learning_events[..game.learning_events.len() - 1],
        )
        .is_err());
    assert_eq!(stale, before);

    let mut committed = game.campaign.clone();
    committed
        .apply_event_with_learning(&valid_event, &game.learning_events)
        .unwrap();
    assert_eq!(committed.events().len(), 24);
    assert_eq!(
        committed.current_objective(),
        CampaignObjectiveId::RelayCivicSettlementComplete
    );
    assert_eq!(
        committed.act_two_downstream_artifact(),
        Some(ActTwoDownstreamArtifactId::ClosureRecordHandoff)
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
    for sequence in [24, 26] {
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
