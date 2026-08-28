use std::collections::BTreeSet;

use dialectic_grid::campaign::{
    campaign_location, CampaignContractId, CampaignError, CampaignEvent, CampaignEventKind,
    CampaignLocationId, CampaignObjectiveId, CampaignState, EvidenceId, InferenceVerdict,
    VoluntaryContractDecision, MAX_CAMPAIGN_ACTOR_BYTES, PUBLIC_KEY_LAB_COORD,
};
use dialectic_grid::campaign_content::{
    act_two_civic_consequence_decision, act_two_counterparty_decision, act_two_downstream_decision,
    act_two_implementation_decision, act_two_labor_settlement_decision,
    act_two_public_resource_decision, actor_definition, branch_definition, ActOneBranchId,
    ActTwoActorId, ActTwoAftermathServiceId, ActTwoCivicConsequenceArtifactId,
    ActTwoCivicConsequenceOperationId, ActTwoCounterpartyArtifactId, ActTwoCounterpartyResponseId,
    ActTwoDownstreamArtifactId, ActTwoDownstreamOperationId, ActTwoHandoffDispositionId,
    ActTwoHandoffMechanismId, ActTwoHearingRemedyId, ActTwoImplementationArtifactId,
    ActTwoImplementationOperationId, ActTwoInstitutionalChoiceId, ActTwoLaborSettlementArtifactId,
    ActTwoLaborSettlementOperationId, ActTwoPublicResourceOperationId, ActTwoRecoveryStateId,
    ActTwoReviewChoiceId, ActTwoServiceContinuityId, DialogueChoiceId, NamedActorId,
    PhaseThreeBargainChoiceId, PhaseThreeScopeChoiceId, PostActOneActorId, BREAKWATER_FORUM,
    TIDEGATE_SWITCHYARD,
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

fn phase12_complete(
    choice: ActTwoInstitutionalChoiceId,
    disposition: ActTwoHandoffDispositionId,
    remedy: ActTwoHearingRemedyId,
    implementation_operation: ActTwoImplementationOperationId,
    response: ActTwoCounterpartyResponseId,
    downstream_operation: ActTwoDownstreamOperationId,
    civic_operation: ActTwoCivicConsequenceOperationId,
) -> Game {
    let mut game = phase11_complete(
        choice,
        disposition,
        remedy,
        implementation_operation,
        response,
        downstream_operation,
    );
    game.player.pos = TIDEGATE_SWITCHYARD.coord;
    game.execute(Command::CampaignActTwoCivicConsequence(civic_operation));
    assert_eq!(game.campaign.events().len(), 24);
    assert_eq!(
        game.campaign.current_objective(),
        CampaignObjectiveId::RelayCivicSettlementComplete
    );
    assert!(game.campaign.act_two_civic_consequence_artifact().is_some());
    assert_eq!(game.campaign.act_two_emergency_authority_ticks(), 0);
    game
}

#[derive(Clone, Copy)]
struct Phase13Path {
    choice: ActTwoInstitutionalChoiceId,
    disposition: ActTwoHandoffDispositionId,
    remedy: ActTwoHearingRemedyId,
    implementation_operation: ActTwoImplementationOperationId,
    response: ActTwoCounterpartyResponseId,
    downstream_operation: ActTwoDownstreamOperationId,
    civic_operation: ActTwoCivicConsequenceOperationId,
}

fn phase13_complete(path: Phase13Path, labor_operation: ActTwoLaborSettlementOperationId) -> Game {
    let mut game = phase12_complete(
        path.choice,
        path.disposition,
        path.remedy,
        path.implementation_operation,
        path.response,
        path.downstream_operation,
        path.civic_operation,
    );
    game.player.pos = TIDEGATE_SWITCHYARD.coord;
    game.execute(Command::CampaignActTwoLaborSettlement(labor_operation));
    assert_eq!(game.campaign.events().len(), 25);
    assert_eq!(
        game.campaign.current_objective(),
        CampaignObjectiveId::RelayLaborSettlementComplete
    );
    assert!(game.campaign.act_two_labor_settlement_artifact().is_some());
    assert_eq!(game.campaign.act_two_emergency_authority_ticks(), 0);
    game
}

fn public_resource_event(
    state: &CampaignState,
    operation: ActTwoPublicResourceOperationId,
) -> CampaignEvent {
    CampaignEvent {
        event_sequence: state.events().len() as u64 + 1,
        actor: "local-player".into(),
        actor_coord: BREAKWATER_FORUM.coord,
        kind: CampaignEventKind::ActTwoPublicResourceConsequenceCompleted {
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
            civic_operation: state.act_two_civic_consequence_operation().unwrap(),
            civic_artifact: state.act_two_civic_consequence_artifact().unwrap(),
            labor_operation: state.act_two_labor_settlement_operation().unwrap(),
            labor_artifact: state.act_two_labor_settlement_artifact().unwrap(),
            labor_duty_completed: state.act_two_labor_duty_completed(),
            unresolved_load_observed: state.act_two_unresolved_load_observed(),
            civic_actor: ActTwoActorId::MaraKeene,
            operation,
            receipt: state.act_two_knowledge_receipt().unwrap(),
        },
    }
}

#[test]
fn every_phase13_labor_artifact_has_bounded_public_resource_consequence_and_replays() {
    let phase9_cases = [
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

    for (choice, disposition, remedy, implementation_operation) in phase9_cases {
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
                let Some(downstream) =
                    act_two_downstream_decision(counterparty_artifact, downstream_operation)
                else {
                    continue;
                };
                let phase11 = phase11_complete(
                    choice,
                    disposition,
                    remedy,
                    implementation_operation,
                    response,
                    downstream_operation,
                );
                for civic_operation in ActTwoCivicConsequenceOperationId::ALL {
                    let Some(civic) = act_two_civic_consequence_decision(
                        downstream.local_artifact,
                        civic_operation,
                    ) else {
                        continue;
                    };
                    if phase11
                        .campaign
                        .faction(dialectic_grid::campaign::FactionId::Meshwrights)
                        .capacity
                        < civic.meshwright_capacity_cost
                    {
                        continue;
                    }
                    let phase12 = phase12_complete(
                        choice,
                        disposition,
                        remedy,
                        implementation_operation,
                        response,
                        downstream_operation,
                        civic_operation,
                    );
                    let civic_artifact = phase12
                        .campaign
                        .act_two_civic_consequence_artifact()
                        .unwrap();
                    for labor_operation in ActTwoLaborSettlementOperationId::ALL {
                        let Some(labor) =
                            act_two_labor_settlement_decision(civic_artifact, labor_operation)
                        else {
                            continue;
                        };
                        if phase12.campaign.phase_three_relief_capacity()
                            < labor.relief_capacity_cost
                        {
                            continue;
                        }
                        let game = phase13_complete(
                            Phase13Path {
                                choice,
                                disposition,
                                remedy,
                                implementation_operation,
                                response,
                                downstream_operation,
                                civic_operation,
                            },
                            labor_operation,
                        );
                        let phase13 = game.campaign.clone();
                        let labor_artifact = phase13.act_two_labor_settlement_artifact().unwrap();
                        seen.insert(labor_artifact);

                        for operation in ActTwoPublicResourceOperationId::ALL {
                            let definition =
                                act_two_public_resource_decision(labor_artifact, operation);
                            let mut state = phase13.clone();
                            let before = state.clone();
                            if let Some(definition) = definition {
                                let review_before = before
                                    .faction(dialectic_grid::campaign::FactionId::ReviewBench);
                                if review_before.capacity < definition.review_capacity_cost {
                                    assert!(state
                                        .complete_act_two_public_resource_consequence(
                                            "local-player",
                                            BREAKWATER_FORUM.coord,
                                            operation,
                                            &game.learning_events,
                                        )
                                        .is_err());
                                    assert_eq!(state, before);
                                    continue;
                                }
                                state
                                    .complete_act_two_public_resource_consequence(
                                        "local-player",
                                        BREAKWATER_FORUM.coord,
                                        operation,
                                        &game.learning_events,
                                    )
                                    .unwrap();
                                assert_eq!(state.events().len(), 26);
                                assert_eq!(
                                    state.current_objective(),
                                    CampaignObjectiveId::RelayPublicResourceComplete
                                );
                                assert_eq!(
                                    state.act_two_public_resource_operation(),
                                    Some(operation)
                                );
                                assert_eq!(
                                    state.act_two_public_resource_artifact(),
                                    Some(definition.local_artifact)
                                );
                                assert_eq!(
                                    state.act_two_public_resource_allocation_completed(),
                                    definition.allocation_completed
                                );
                                assert!(state.act_two_public_accountability_observed());
                                assert_eq!(
                                    state.act_two_labor_settlement_operation(),
                                    before.act_two_labor_settlement_operation()
                                );
                                assert_eq!(
                                    state.act_two_labor_settlement_artifact(),
                                    before.act_two_labor_settlement_artifact()
                                );
                                assert_eq!(
                                    state.act_two_labor_duty_completed(),
                                    before.act_two_labor_duty_completed()
                                );
                                assert_eq!(
                                    state.act_two_unresolved_load_observed(),
                                    before.act_two_unresolved_load_observed()
                                );
                                assert_eq!(
                                    state.act_two_civic_consequence_operation(),
                                    before.act_two_civic_consequence_operation()
                                );
                                assert_eq!(
                                    state.act_two_civic_consequence_artifact(),
                                    before.act_two_civic_consequence_artifact()
                                );
                                assert_eq!(
                                    state.act_two_counterparty_response(),
                                    before.act_two_counterparty_response()
                                );
                                assert_eq!(
                                    state.act_two_downstream_operation(),
                                    before.act_two_downstream_operation()
                                );
                                assert_eq!(
                                    state.act_two_aftermath_service(),
                                    before.act_two_aftermath_service()
                                );
                                assert_eq!(
                                    state.act_two_recovery_state(),
                                    before.act_two_recovery_state()
                                );
                                assert_eq!(
                                    state.act_two_provider_exit_exercised(),
                                    before.act_two_provider_exit_exercised()
                                );
                                assert_eq!(state.act_two_emergency_authority_ticks(), 0);
                                let review_after =
                                    state.faction(dialectic_grid::campaign::FactionId::ReviewBench);
                                assert_eq!(
                                    review_after.capacity,
                                    review_before.capacity - definition.review_capacity_cost
                                );
                                assert!(
                                    review_after.trust_basis_points
                                        > review_before.trust_basis_points
                                );
                                assert!(!definition.adds_service_fulfillment);
                                assert!(!definition.reactivates_service);
                                if !before.act_two_labor_duty_completed() {
                                    assert_eq!(
                                        operation,
                                        ActTwoPublicResourceOperationId::RecordQueueObservation
                                    );
                                    assert_eq!(definition.review_capacity_cost, 0);
                                    assert!(!state.act_two_public_resource_allocation_completed());
                                }
                                assert_eq!(
                                    CampaignState::replay_with_learning(
                                        state.events(),
                                        &game.learning_events,
                                    )
                                    .unwrap(),
                                    state
                                );
                                assert!(matches!(
                                    CampaignState::replay(state.events()),
                                    Err(CampaignError::LearningReceipt(_))
                                ));
                            } else {
                                assert!(!before.act_two_labor_duty_completed());
                                assert_eq!(
                                    operation,
                                    ActTwoPublicResourceOperationId::AllocateBoundedReview
                                );
                                assert!(state
                                    .complete_act_two_public_resource_consequence(
                                        "local-player",
                                        BREAKWATER_FORUM.coord,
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
        }
    }

    assert_eq!(seen.len(), 7);
    assert!(seen.contains(&ActTwoLaborSettlementArtifactId::ServiceShiftDuty));
    assert!(seen.contains(&ActTwoLaborSettlementArtifactId::ServiceLoadObservation));
    assert!(seen.contains(&ActTwoLaborSettlementArtifactId::RerouteMitigationDuty));
    assert!(seen.contains(&ActTwoLaborSettlementArtifactId::UnresolvedLoadObservation));
    assert!(seen.contains(&ActTwoLaborSettlementArtifactId::NonServiceRecordDuty));
    assert!(seen.contains(&ActTwoLaborSettlementArtifactId::NonServiceLoadObservation));
    assert!(seen.contains(&ActTwoLaborSettlementArtifactId::DurableClosureLoadObservation));
    assert_eq!(
        parse("public allocate").unwrap(),
        Command::CampaignActTwoPublicResource(
            ActTwoPublicResourceOperationId::AllocateBoundedReview
        )
    );
    assert_eq!(
        parse("public record").unwrap(),
        Command::CampaignActTwoPublicResource(
            ActTwoPublicResourceOperationId::RecordQueueObservation
        )
    );
    assert!(parse("public emergency").is_err());
}

#[test]
fn breakwater_public_resource_rejects_skips_tuple_artifacts_operation_site_sequence_and_learning_atomically(
) {
    let game = phase13_complete(
        Phase13Path {
            choice: ActTwoInstitutionalChoiceId::ReciprocalCredentialExit,
            disposition: ActTwoHandoffDispositionId::AuthorityBoundaryFirst,
            remedy: ActTwoHearingRemedyId::RecoveryAndClose,
            implementation_operation: ActTwoImplementationOperationId::RecoverOrExport,
            response: ActTwoCounterpartyResponseId::RelyWithinScope,
            downstream_operation: ActTwoDownstreamOperationId::CoordinateHandoff,
            civic_operation: ActTwoCivicConsequenceOperationId::RecordOutcome,
        },
        ActTwoLaborSettlementOperationId::RecordLoadObservation,
    );
    assert_eq!(
        game.campaign.act_two_labor_settlement_artifact(),
        Some(ActTwoLaborSettlementArtifactId::DurableClosureLoadObservation)
    );
    let valid_event = public_resource_event(
        &game.campaign,
        ActTwoPublicResourceOperationId::RecordQueueObservation,
    );
    let receipt = game.campaign.act_two_knowledge_receipt().unwrap();

    let phase12 = phase12_complete(
        ActTwoInstitutionalChoiceId::ReciprocalCredentialExit,
        ActTwoHandoffDispositionId::AuthorityBoundaryFirst,
        ActTwoHearingRemedyId::RecoveryAndClose,
        ActTwoImplementationOperationId::RecoverOrExport,
        ActTwoCounterpartyResponseId::RelyWithinScope,
        ActTwoDownstreamOperationId::CoordinateHandoff,
        ActTwoCivicConsequenceOperationId::RecordOutcome,
    );
    let mut skipped = phase12.campaign.clone();
    let before = skipped.clone();
    let skipped_event = CampaignEvent {
        event_sequence: 25,
        ..valid_event.clone()
    };
    assert!(skipped
        .apply_event_with_learning(&skipped_event, &phase12.learning_events)
        .is_err());
    assert_eq!(skipped, before);

    macro_rules! forged {
        ($field:ident, $value:expr) => {{
            let mut event = valid_event.clone();
            if let CampaignEventKind::ActTwoPublicResourceConsequenceCompleted { $field, .. } =
                &mut event.kind
            {
                *$field = $value;
            }
            event
        }};
    }
    let forged_events = vec![
        forged!(
            institutional_choice,
            ActTwoInstitutionalChoiceId::ReviewableEligibilityFirewall
        ),
        forged!(
            handoff_disposition,
            ActTwoHandoffDispositionId::ContinuityFirst
        ),
        forged!(
            handoff_mechanism,
            ActTwoHandoffMechanismId::OrdinaryEligibilityReview
        ),
        forged!(
            historical_service_state,
            ActTwoServiceContinuityId::PausedPendingReview
        ),
        forged!(hearing_remedy, ActTwoHearingRemedyId::ReviewedContinuity),
        forged!(
            aftermath_service_state,
            ActTwoAftermathServiceId::ReviewedContinuity
        ),
        forged!(
            recovery_state,
            ActTwoRecoveryStateId::OrdinaryReviewComplete
        ),
        forged!(
            implementation_operation,
            ActTwoImplementationOperationId::FulfillService
        ),
        forged!(
            implementation_artifact,
            ActTwoImplementationArtifactId::OrdinaryServiceUseReceipt
        ),
        forged!(
            counterparty_response,
            ActTwoCounterpartyResponseId::DeclineNewService
        ),
        forged!(
            counterparty_artifact,
            ActTwoCounterpartyArtifactId::OrdinaryServiceHandoff
        ),
        forged!(
            downstream_operation,
            ActTwoDownstreamOperationId::RerouteOrRecord
        ),
        forged!(
            downstream_artifact,
            ActTwoDownstreamArtifactId::OrdinaryServiceSettlement
        ),
        forged!(
            civic_operation,
            ActTwoCivicConsequenceOperationId::RouteThroughInterop
        ),
        forged!(
            civic_artifact,
            ActTwoCivicConsequenceArtifactId::LocalServiceSettlementRecord
        ),
        forged!(
            labor_operation,
            ActTwoLaborSettlementOperationId::StaffBoundedDuty
        ),
        forged!(
            labor_artifact,
            ActTwoLaborSettlementArtifactId::ServiceLoadObservation
        ),
        forged!(labor_duty_completed, true),
        forged!(unresolved_load_observed, false),
    ];
    for event in forged_events {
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
        .complete_act_two_public_resource_consequence(
            "local-player",
            BREAKWATER_FORUM.coord,
            ActTwoPublicResourceOperationId::AllocateBoundedReview,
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
            event_sequence: 25,
            ..valid_event.clone()
        },
        CampaignEvent {
            event_sequence: 27,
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
    if let CampaignEventKind::ActTwoPublicResourceConsequenceCompleted { receipt, .. } =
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
    assert_eq!(committed.events().len(), 26);
    assert_eq!(
        committed.current_objective(),
        CampaignObjectiveId::RelayPublicResourceComplete
    );
    assert_eq!(
        committed.act_two_public_resource_operation(),
        Some(ActTwoPublicResourceOperationId::RecordQueueObservation)
    );
    assert_eq!(
        committed.act_two_public_resource_artifact().unwrap().key(),
        "artifact.breakwater-durable-closure-queue-observation"
    );
    assert!(!committed.act_two_public_resource_allocation_completed());
    assert!(committed.act_two_public_accountability_observed());
    assert_eq!(committed.act_two_emergency_authority_ticks(), 0);

    let mut duplicate = valid_event.clone();
    duplicate.event_sequence = 27;
    let before = committed.clone();
    assert!(committed
        .apply_event_with_learning(&duplicate, &game.learning_events)
        .is_err());
    assert_eq!(committed, before);
}
