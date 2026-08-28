use std::collections::BTreeSet;

use dialectic_grid::campaign::{
    campaign_location, CampaignContractId, CampaignError, CampaignEvent, CampaignEventKind,
    CampaignLocationId, CampaignObjectiveId, CampaignState, EvidenceId, InferenceVerdict,
    VoluntaryContractDecision, MAX_CAMPAIGN_ACTOR_BYTES, PUBLIC_KEY_LAB_COORD,
};
use dialectic_grid::campaign_content::{
    act_two_civic_consequence_decision, act_two_civic_docket_decision,
    act_two_counterparty_decision, act_two_downstream_decision, act_two_implementation_decision,
    act_two_labor_settlement_decision, act_two_public_resource_decision, actor_definition,
    branch_definition, ActOneBranchId, ActTwoActorId, ActTwoAftermathServiceId,
    ActTwoCivicConsequenceArtifactId, ActTwoCivicConsequenceOperationId,
    ActTwoCivicDocketArtifactId, ActTwoCivicDocketOperationId, ActTwoCounterpartyArtifactId,
    ActTwoCounterpartyResponseId, ActTwoDownstreamArtifactId, ActTwoDownstreamOperationId,
    ActTwoHandoffDispositionId, ActTwoHandoffMechanismId, ActTwoHearingRemedyId,
    ActTwoImplementationArtifactId, ActTwoImplementationOperationId, ActTwoInstitutionalChoiceId,
    ActTwoLaborSettlementArtifactId, ActTwoLaborSettlementOperationId,
    ActTwoPublicResourceArtifactId, ActTwoPublicResourceOperationId, ActTwoRecoveryStateId,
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

fn civic_docket_event(
    state: &CampaignState,
    operation: ActTwoCivicDocketOperationId,
) -> CampaignEvent {
    CampaignEvent {
        event_sequence: state.events().len() as u64 + 1,
        actor: "local-player".into(),
        actor_coord: actor_definition(NamedActorId::MiraVoss).location.coord(),
        kind: CampaignEventKind::ActTwoCivicDocketConsequenceCompleted {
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
            public_operation: state.act_two_public_resource_operation().unwrap(),
            public_artifact: state.act_two_public_resource_artifact().unwrap(),
            public_allocation_completed: state.act_two_public_resource_allocation_completed(),
            public_accountability_observed: state.act_two_public_accountability_observed(),
            registry_actor: NamedActorId::MiraVoss,
            operation,
            receipt: state.act_two_knowledge_receipt().unwrap(),
        },
    }
}

#[test]
fn every_reachable_phase14_public_artifact_has_exact_registry_docket_consequence_and_replays() {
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
                        let phase13_game = phase13_complete(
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
                        let labor_artifact = phase13_game
                            .campaign
                            .act_two_labor_settlement_artifact()
                            .unwrap();
                        for public_operation in ActTwoPublicResourceOperationId::ALL {
                            let Some(public) =
                                act_two_public_resource_decision(labor_artifact, public_operation)
                            else {
                                continue;
                            };
                            if phase13_game
                                .campaign
                                .faction(dialectic_grid::campaign::FactionId::ReviewBench)
                                .capacity
                                < public.review_capacity_cost
                            {
                                continue;
                            }
                            let mut phase14_game = phase13_game.clone();
                            phase14_game.player.pos = BREAKWATER_FORUM.coord;
                            phase14_game
                                .execute(Command::CampaignActTwoPublicResource(public_operation));
                            assert_eq!(
                                phase14_game.campaign.events().len(),
                                26,
                                "{}",
                                phase14_game.status
                            );
                            assert_eq!(
                                phase14_game.campaign.current_objective(),
                                CampaignObjectiveId::RelayPublicResourceComplete
                            );
                            let public_artifact = phase14_game
                                .campaign
                                .act_two_public_resource_artifact()
                                .unwrap();
                            seen.insert(public_artifact);

                            for operation in ActTwoCivicDocketOperationId::ALL {
                                let definition =
                                    act_two_civic_docket_decision(public_artifact, operation);
                                let mut state = phase14_game.campaign.clone();
                                let before = state.clone();
                                let review_before = before
                                    .faction(dialectic_grid::campaign::FactionId::ReviewBench);
                                if let Some(definition) = definition {
                                    state
                                        .complete_act_two_civic_docket_consequence(
                                            "local-player",
                                            actor_definition(NamedActorId::MiraVoss)
                                                .location
                                                .coord(),
                                            operation,
                                            &phase14_game.learning_events,
                                        )
                                        .unwrap();
                                    assert_eq!(state.events().len(), 27);
                                    assert_eq!(
                                        state.current_objective(),
                                        CampaignObjectiveId::RelayCivicDocketComplete
                                    );
                                    assert_eq!(
                                        state.act_two_civic_docket_operation(),
                                        Some(operation)
                                    );
                                    assert_eq!(
                                        state.act_two_civic_docket_artifact(),
                                        Some(definition.local_artifact)
                                    );
                                    assert_eq!(
                                        state.act_two_civic_docket_review_admitted(),
                                        definition.review_admitted
                                    );
                                    assert!(state.act_two_civic_docket_accountability_recorded());
                                    assert_eq!(
                                        state.act_two_public_resource_operation(),
                                        before.act_two_public_resource_operation()
                                    );
                                    assert_eq!(
                                        state.act_two_public_resource_artifact(),
                                        before.act_two_public_resource_artifact()
                                    );
                                    assert_eq!(
                                        state.act_two_public_resource_allocation_completed(),
                                        before.act_two_public_resource_allocation_completed()
                                    );
                                    assert_eq!(
                                        state.act_two_public_accountability_observed(),
                                        before.act_two_public_accountability_observed()
                                    );
                                    assert_eq!(
                                        state.act_two_labor_settlement_operation(),
                                        before.act_two_labor_settlement_operation()
                                    );
                                    assert_eq!(
                                        state.act_two_labor_settlement_artifact(),
                                        before.act_two_labor_settlement_artifact()
                                    );
                                    assert_eq!(
                                        state.act_two_civic_consequence_operation(),
                                        before.act_two_civic_consequence_operation()
                                    );
                                    assert_eq!(
                                        state.act_two_downstream_operation(),
                                        before.act_two_downstream_operation()
                                    );
                                    assert_eq!(
                                        state.act_two_counterparty_response(),
                                        before.act_two_counterparty_response()
                                    );
                                    assert_eq!(
                                        state.act_two_implementation_operation(),
                                        before.act_two_implementation_operation()
                                    );
                                    assert_eq!(
                                        state.act_two_aftermath_service(),
                                        before.act_two_aftermath_service()
                                    );
                                    assert_eq!(
                                        state.act_two_recovery_state(),
                                        before.act_two_recovery_state()
                                    );
                                    assert_eq!(state.act_two_emergency_authority_ticks(), 0);
                                    let review_after = state
                                        .faction(dialectic_grid::campaign::FactionId::ReviewBench);
                                    assert_eq!(review_after.capacity, review_before.capacity, "Phase 15 must execute the Phase-14 allocation without double-spending capacity");
                                    assert!(
                                        review_after.trust_basis_points
                                            > review_before.trust_basis_points
                                    );
                                    assert!(!definition.adds_service_fulfillment);
                                    assert!(!definition.creates_labor_duty);
                                    assert!(!definition.creates_provider_entitlement);
                                    assert!(!definition.reactivates_service);
                                    if !before.act_two_public_resource_allocation_completed() {
                                        assert_eq!(operation, ActTwoCivicDocketOperationId::RecordAccountabilityDocket);
                                        assert!(!state.act_two_civic_docket_review_admitted());
                                    }
                                    assert_eq!(
                                        CampaignState::replay_with_learning(
                                            state.events(),
                                            &phase14_game.learning_events
                                        )
                                        .unwrap(),
                                        state
                                    );
                                    assert!(matches!(
                                        CampaignState::replay(state.events()),
                                        Err(CampaignError::LearningReceipt(_))
                                    ));
                                } else {
                                    assert!(state
                                        .complete_act_two_civic_docket_consequence(
                                            "local-player",
                                            actor_definition(NamedActorId::MiraVoss)
                                                .location
                                                .coord(),
                                            operation,
                                            &phase14_game.learning_events,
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
    }

    assert_eq!(seen.len(), 6);
    for artifact in [
        ActTwoPublicResourceArtifactId::ServiceReliefReviewAllocation,
        ActTwoPublicResourceArtifactId::ServiceQueueObservation,
        ActTwoPublicResourceArtifactId::RerouteMitigationReviewAllocation,
        ActTwoPublicResourceArtifactId::UnresolvedQueueObservation,
        ActTwoPublicResourceArtifactId::NonServiceQueueObservation,
        ActTwoPublicResourceArtifactId::DurableClosureQueueObservation,
    ] {
        assert!(
            seen.contains(&artifact),
            "missing reachable Phase-14 artifact {}",
            artifact.key()
        );
    }
    // The non-service staging allocation is a valid Phase-14 typed authority case but is not
    // reachable on the current campaign resource projection: paths that produce its Phase-13
    // staging duty do not retain the extra Review Bench point needed to allocate it. Its exact
    // Phase-15 rule is covered independently below rather than forging an impossible history.
    assert_eq!(
        parse("docket admit").unwrap(),
        Command::CampaignActTwoCivicDocket(ActTwoCivicDocketOperationId::AdmitAllocatedReview)
    );
    assert_eq!(
        parse("docket record").unwrap(),
        Command::CampaignActTwoCivicDocket(
            ActTwoCivicDocketOperationId::RecordAccountabilityDocket
        )
    );
    assert!(parse("docket emergency").is_err());
}

#[test]
fn every_phase14_local_artifact_has_one_fail_closed_registry_docket_rule() {
    use ActTwoCivicDocketOperationId::{AdmitAllocatedReview, RecordAccountabilityDocket};
    let cases = [
        (
            ActTwoPublicResourceArtifactId::ServiceReliefReviewAllocation,
            AdmitAllocatedReview,
            true,
        ),
        (
            ActTwoPublicResourceArtifactId::ServiceQueueObservation,
            RecordAccountabilityDocket,
            false,
        ),
        (
            ActTwoPublicResourceArtifactId::RerouteMitigationReviewAllocation,
            AdmitAllocatedReview,
            true,
        ),
        (
            ActTwoPublicResourceArtifactId::UnresolvedQueueObservation,
            RecordAccountabilityDocket,
            false,
        ),
        (
            ActTwoPublicResourceArtifactId::NonServiceStagingReviewAllocation,
            AdmitAllocatedReview,
            true,
        ),
        (
            ActTwoPublicResourceArtifactId::NonServiceQueueObservation,
            RecordAccountabilityDocket,
            false,
        ),
        (
            ActTwoPublicResourceArtifactId::DurableClosureQueueObservation,
            RecordAccountabilityDocket,
            false,
        ),
    ];
    for (artifact, expected_operation, review_admitted) in cases {
        let available = ActTwoCivicDocketOperationId::ALL
            .into_iter()
            .filter_map(|operation| {
                act_two_civic_docket_decision(artifact, operation).map(|d| (operation, d))
            })
            .collect::<Vec<_>>();
        assert_eq!(
            available.len(),
            1,
            "{} must have exactly one downstream docket interpretation",
            artifact.key()
        );
        let (operation, decision) = available[0];
        assert_eq!(operation, expected_operation);
        assert_eq!(decision.source_public_artifact, artifact);
        assert_eq!(decision.review_admitted, review_admitted);
        assert!(decision.accountability_recorded);
        assert!(!decision.adds_service_fulfillment);
        assert!(!decision.creates_labor_duty);
        assert!(!decision.creates_provider_entitlement);
        assert!(!decision.reactivates_service);
        let unavailable = if expected_operation == AdmitAllocatedReview {
            RecordAccountabilityDocket
        } else {
            AdmitAllocatedReview
        };
        assert!(act_two_civic_docket_decision(artifact, unavailable).is_none());
    }
}

#[test]
fn registry_civic_docket_rejects_skips_full_tuple_public_state_actor_site_sequence_and_learning_atomically(
) {
    let mut game = phase13_complete(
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
    game.player.pos = BREAKWATER_FORUM.coord;
    game.execute(Command::CampaignActTwoPublicResource(
        ActTwoPublicResourceOperationId::RecordQueueObservation,
    ));
    assert_eq!(game.campaign.events().len(), 26);
    assert_eq!(
        game.campaign.act_two_public_resource_artifact(),
        Some(ActTwoPublicResourceArtifactId::DurableClosureQueueObservation)
    );
    let valid_event = civic_docket_event(
        &game.campaign,
        ActTwoCivicDocketOperationId::RecordAccountabilityDocket,
    );
    let receipt = game.campaign.act_two_knowledge_receipt().unwrap();

    let phase13 = phase13_complete(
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
    let mut skipped = phase13.campaign.clone();
    let before = skipped.clone();
    let skipped_event = CampaignEvent {
        event_sequence: 26,
        ..valid_event.clone()
    };
    assert!(skipped
        .apply_event_with_learning(&skipped_event, &phase13.learning_events)
        .is_err());
    assert_eq!(skipped, before);

    macro_rules! forged {
        ($field:ident, $value:expr) => {{
            let mut event = valid_event.clone();
            if let CampaignEventKind::ActTwoCivicDocketConsequenceCompleted { $field, .. } =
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
            ActTwoLaborSettlementArtifactId::NonServiceLoadObservation
        ),
        forged!(labor_duty_completed, true),
        forged!(unresolved_load_observed, false),
        forged!(
            public_operation,
            ActTwoPublicResourceOperationId::AllocateBoundedReview
        ),
        forged!(
            public_artifact,
            ActTwoPublicResourceArtifactId::NonServiceQueueObservation
        ),
        forged!(public_allocation_completed, true),
        forged!(public_accountability_observed, false),
        forged!(registry_actor, NamedActorId::ImaniCross),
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
        .complete_act_two_civic_docket_consequence(
            "local-player",
            actor_definition(NamedActorId::MiraVoss).location.coord(),
            ActTwoCivicDocketOperationId::AdmitAllocatedReview,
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
            event_sequence: 26,
            ..valid_event.clone()
        },
        CampaignEvent {
            event_sequence: 28,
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
    if let CampaignEventKind::ActTwoCivicDocketConsequenceCompleted { receipt, .. } =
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
            &game.learning_events[..game.learning_events.len() - 1]
        )
        .is_err());
    assert_eq!(stale, before);

    let capacity_before = game
        .campaign
        .faction(dialectic_grid::campaign::FactionId::ReviewBench)
        .capacity;
    let mut committed = game.campaign.clone();
    committed
        .apply_event_with_learning(&valid_event, &game.learning_events)
        .unwrap();
    assert_eq!(committed.events().len(), 27);
    assert_eq!(
        committed.current_objective(),
        CampaignObjectiveId::RelayCivicDocketComplete
    );
    assert_eq!(
        committed.act_two_civic_docket_artifact(),
        Some(ActTwoCivicDocketArtifactId::DurableClosureAccountabilityDocket)
    );
    assert!(!committed.act_two_civic_docket_review_admitted());
    assert!(committed.act_two_civic_docket_accountability_recorded());
    assert_eq!(
        committed
            .faction(dialectic_grid::campaign::FactionId::ReviewBench)
            .capacity,
        capacity_before
    );
    assert_eq!(committed.act_two_emergency_authority_ticks(), 0);

    let mut duplicate = valid_event.clone();
    duplicate.event_sequence = 28;
    let before = committed.clone();
    assert!(committed
        .apply_event_with_learning(&duplicate, &game.learning_events)
        .is_err());
    assert_eq!(committed, before);
}
