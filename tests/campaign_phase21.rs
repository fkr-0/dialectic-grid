use std::collections::BTreeSet;

use dialectic_grid::campaign::{
    campaign_location, CampaignContractId, CampaignError, CampaignEvent, CampaignEventKind,
    CampaignLocationId, CampaignObjectiveId, CampaignState, EvidenceId, InferenceVerdict,
    VoluntaryContractDecision, MAX_CAMPAIGN_ACTOR_BYTES, PUBLIC_KEY_LAB_COORD,
};
use dialectic_grid::campaign_content::{
    act_two_civic_consequence_decision, act_two_civic_docket_decision,
    act_two_civic_synthesis_decision, act_two_civic_watch_decision, act_two_counterparty_decision,
    act_two_downstream_decision, act_two_implementation_decision,
    act_two_labor_settlement_decision, act_two_public_annotation_decision,
    act_two_public_answerability_decision, act_two_public_notice_decision,
    act_two_public_reasoning_decision, act_two_public_resource_decision, actor_definition,
    branch_definition, ActOneBranchId, ActTwoActorId, ActTwoAftermathServiceId,
    ActTwoCivicConsequenceArtifactId, ActTwoCivicConsequenceOperationId,
    ActTwoCivicDocketArtifactId, ActTwoCivicDocketOperationId, ActTwoCivicSynthesisArtifactId,
    ActTwoCivicSynthesisOperationId, ActTwoCivicWatchArtifactId, ActTwoCivicWatchOperationId,
    ActTwoCounterpartyArtifactId, ActTwoCounterpartyResponseId, ActTwoDownstreamArtifactId,
    ActTwoDownstreamOperationId, ActTwoHandoffDispositionId, ActTwoHandoffMechanismId,
    ActTwoHearingRemedyId, ActTwoImplementationArtifactId, ActTwoImplementationOperationId,
    ActTwoInstitutionalChoiceId, ActTwoLaborSettlementArtifactId, ActTwoLaborSettlementOperationId,
    ActTwoPublicAnnotationArtifactId, ActTwoPublicAnnotationOperationId,
    ActTwoPublicAnswerabilityArtifactId, ActTwoPublicAnswerabilityOperationId,
    ActTwoPublicNoticeArtifactId, ActTwoPublicNoticeOperationId, ActTwoPublicReasoningArtifactId,
    ActTwoPublicReasoningOperationId, ActTwoPublicResourceArtifactId,
    ActTwoPublicResourceOperationId, ActTwoRecoveryStateId, ActTwoReviewChoiceId,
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

fn reachable_phase15_games() -> Vec<Game> {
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
    let mut games = Vec::new();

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
                        let phase13 = phase13_complete(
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
                        let labor_artifact = phase13
                            .campaign
                            .act_two_labor_settlement_artifact()
                            .unwrap();
                        for public_operation in ActTwoPublicResourceOperationId::ALL {
                            let Some(public) =
                                act_two_public_resource_decision(labor_artifact, public_operation)
                            else {
                                continue;
                            };
                            if phase13
                                .campaign
                                .faction(dialectic_grid::campaign::FactionId::ReviewBench)
                                .capacity
                                < public.review_capacity_cost
                            {
                                continue;
                            }
                            let mut phase14 = phase13.clone();
                            phase14.player.pos = BREAKWATER_FORUM.coord;
                            phase14
                                .execute(Command::CampaignActTwoPublicResource(public_operation));
                            if phase14.campaign.events().len() != 26 {
                                continue;
                            }
                            let public_artifact =
                                phase14.campaign.act_two_public_resource_artifact().unwrap();
                            for docket_operation in ActTwoCivicDocketOperationId::ALL {
                                if act_two_civic_docket_decision(public_artifact, docket_operation)
                                    .is_none()
                                {
                                    continue;
                                }
                                let mut phase15 = phase14.clone();
                                phase15.player.pos =
                                    actor_definition(NamedActorId::MiraVoss).location.coord();
                                phase15
                                    .execute(Command::CampaignActTwoCivicDocket(docket_operation));
                                if phase15.campaign.events().len() != 27 {
                                    continue;
                                }
                                let docket_artifact =
                                    phase15.campaign.act_two_civic_docket_artifact().unwrap();
                                if seen.insert(docket_artifact) {
                                    games.push(phase15);
                                    if games.len() == 6 {
                                        return games;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    games
}

fn reachable_phase16_games() -> Vec<Game> {
    reachable_phase15_games()
        .into_iter()
        .map(|mut game| {
            let docket_artifact = game.campaign.act_two_civic_docket_artifact().unwrap();
            let operation = ActTwoPublicNoticeOperationId::ALL
                .into_iter()
                .find(|operation| {
                    act_two_public_notice_decision(docket_artifact, *operation).is_some()
                })
                .unwrap();
            game.player.pos = actor_definition(NamedActorId::JunPark).location.coord();
            game.execute(Command::CampaignActTwoPublicNotice(operation));
            assert_eq!(game.campaign.events().len(), 28);
            assert_eq!(
                game.campaign.current_objective(),
                CampaignObjectiveId::RelayPublicNoticeComplete
            );
            game
        })
        .collect()
}

fn reachable_phase17_games() -> Vec<Game> {
    reachable_phase16_games()
        .into_iter()
        .map(|mut game| {
            let notice_artifact = game.campaign.act_two_public_notice_artifact().unwrap();
            let operation = ActTwoCivicWatchOperationId::ALL
                .into_iter()
                .find(|operation| {
                    act_two_civic_watch_decision(notice_artifact, *operation).is_some()
                })
                .unwrap();
            game.player.pos = actor_definition(NamedActorId::ImaniCross).location.coord();
            game.execute(Command::CampaignActTwoCivicWatch(operation));
            assert_eq!(game.campaign.events().len(), 29);
            assert_eq!(
                game.campaign.current_objective(),
                CampaignObjectiveId::RelayCivicWatchComplete
            );
            game
        })
        .collect()
}

fn reachable_phase18_games() -> Vec<Game> {
    reachable_phase17_games()
        .into_iter()
        .map(|mut game| {
            let watch_artifact = game.campaign.act_two_civic_watch_artifact().unwrap();
            let operation = ActTwoPublicAnnotationOperationId::ALL
                .into_iter()
                .find(|operation| {
                    act_two_public_annotation_decision(watch_artifact, *operation).is_some()
                })
                .unwrap();
            game.player.pos = actor_definition(NamedActorId::SableQuine).location.coord();
            game.execute(Command::CampaignActTwoPublicAnnotation(operation));
            assert_eq!(game.campaign.events().len(), 30);
            assert_eq!(
                game.campaign.current_objective(),
                CampaignObjectiveId::RelayCrossTendencyAnnotationComplete
            );
            game
        })
        .collect()
}

fn reachable_phase19_games() -> Vec<Game> {
    reachable_phase18_games()
        .into_iter()
        .map(|mut game| {
            let annotation_artifact = game.campaign.act_two_public_annotation_artifact().unwrap();
            let operation = ActTwoPublicReasoningOperationId::ALL
                .into_iter()
                .find(|operation| {
                    act_two_public_reasoning_decision(annotation_artifact, *operation).is_some()
                })
                .unwrap();
            game.player.pos = TIDEGATE_SWITCHYARD.coord;
            game.execute(Command::CampaignActTwoPublicReasoning(operation));
            assert_eq!(game.campaign.events().len(), 31);
            assert_eq!(
                game.campaign.current_objective(),
                CampaignObjectiveId::RelayPublicReasoningAcknowledgmentComplete
            );
            game
        })
        .collect()
}

fn reachable_phase20_games() -> Vec<Game> {
    reachable_phase19_games()
        .into_iter()
        .map(|mut game| {
            let reasoning_artifact = game.campaign.act_two_public_reasoning_artifact().unwrap();
            let operation = ActTwoPublicAnswerabilityOperationId::ALL
                .into_iter()
                .find(|operation| {
                    act_two_public_answerability_decision(reasoning_artifact, *operation).is_some()
                })
                .unwrap();
            game.player.pos = actor_definition(NamedActorId::ImaniCross).location.coord();
            game.execute(Command::CampaignActTwoPublicAnswerability(operation));
            assert_eq!(game.campaign.events().len(), 32);
            assert_eq!(
                game.campaign.current_objective(),
                CampaignObjectiveId::RelayPublicAnswerabilityComplete
            );
            game
        })
        .collect()
}

fn civic_synthesis_event(game: &Game, operation: ActTwoCivicSynthesisOperationId) -> CampaignEvent {
    let mut state = game.campaign.clone();
    state
        .complete_act_two_civic_synthesis(
            "local-player",
            BREAKWATER_FORUM.coord,
            operation,
            &game.learning_events,
        )
        .unwrap();
    state.events().last().unwrap().clone()
}

#[test]
fn every_reachable_phase20_answerability_record_gets_one_civic_synthesis_and_replays() {
    let games = reachable_phase20_games();
    assert_eq!(games.len(), 6);
    let mut seen = BTreeSet::new();
    let mut saw_review_synthesis = false;
    let mut saw_dissent_context = false;

    for game in games {
        assert_eq!(game.campaign.events().len(), 32);
        let answerability_artifact = game
            .campaign
            .act_two_public_answerability_artifact()
            .unwrap();
        seen.insert(answerability_artifact);
        let available = ActTwoCivicSynthesisOperationId::ALL
            .into_iter()
            .filter_map(|operation| {
                act_two_civic_synthesis_decision(answerability_artifact, operation)
                    .map(|decision| (operation, decision))
            })
            .collect::<Vec<_>>();
        assert_eq!(available.len(), 1, "{}", answerability_artifact.key());
        let (operation, decision) = available[0];
        let mut state = game.campaign.clone();
        let before = state.clone();
        let learning_before = game.learning_events.clone();
        let receipt_before = before.act_two_knowledge_receipt();
        let factions_before = [
            before.faction(dialectic_grid::campaign::FactionId::HarborMutual),
            before.faction(dialectic_grid::campaign::FactionId::CharterLeague),
            before.faction(dialectic_grid::campaign::FactionId::ReviewBench),
            before.faction(dialectic_grid::campaign::FactionId::Meshwrights),
        ];
        let relief_before = before.phase_three_relief_capacity();
        let coordination_before = before.act_two_harbor_coordination_capacity();

        state
            .complete_act_two_civic_synthesis(
                "local-player",
                BREAKWATER_FORUM.coord,
                operation,
                &game.learning_events,
            )
            .unwrap();

        assert_eq!(game.learning_events, learning_before);
        assert_eq!(state.events().len(), 33);
        assert_eq!(
            state.current_objective(),
            CampaignObjectiveId::RelayCivicSynthesisComplete
        );
        assert_eq!(state.act_two_civic_synthesis_operation(), Some(operation));
        assert_eq!(
            state.act_two_civic_synthesis_artifact(),
            Some(decision.local_artifact)
        );
        assert_eq!(
            state.act_two_review_answerability_synthesized(),
            decision.review_answerability_synthesized
        );
        assert_eq!(
            state.act_two_dissent_context_taught(),
            decision.dissent_context_taught
        );
        assert!(state.act_two_public_civic_synthesis_visible());
        assert_ne!(
            state.act_two_review_answerability_synthesized(),
            state.act_two_dissent_context_taught()
        );
        saw_review_synthesis |= state.act_two_review_answerability_synthesized();
        saw_dissent_context |= state.act_two_dissent_context_taught();

        assert_eq!(
            state.act_two_public_answerability_operation(),
            before.act_two_public_answerability_operation()
        );
        assert_eq!(
            state.act_two_public_answerability_artifact(),
            before.act_two_public_answerability_artifact()
        );
        assert_eq!(
            state.act_two_review_answerability_replied(),
            before.act_two_review_answerability_replied()
        );
        assert_eq!(
            state.act_two_dissent_civic_memory_recorded(),
            before.act_two_dissent_civic_memory_recorded()
        );
        assert_eq!(
            state.act_two_public_answerability_visible(),
            before.act_two_public_answerability_visible()
        );
        assert_eq!(
            state.act_two_public_reasoning_artifact(),
            before.act_two_public_reasoning_artifact()
        );
        assert_eq!(
            state.act_two_public_annotation_artifact(),
            before.act_two_public_annotation_artifact()
        );
        assert_eq!(
            state.act_two_civic_watch_artifact(),
            before.act_two_civic_watch_artifact()
        );
        assert_eq!(
            state.act_two_public_notice_artifact(),
            before.act_two_public_notice_artifact()
        );
        assert_eq!(
            state.act_two_civic_docket_artifact(),
            before.act_two_civic_docket_artifact()
        );
        assert_eq!(state.act_two_knowledge_receipt(), receipt_before);
        assert_eq!(state.phase_three_relief_capacity(), relief_before);
        assert_eq!(
            state.act_two_harbor_coordination_capacity(),
            coordination_before
        );
        assert_eq!(
            [
                state.faction(dialectic_grid::campaign::FactionId::HarborMutual),
                state.faction(dialectic_grid::campaign::FactionId::CharterLeague),
                state.faction(dialectic_grid::campaign::FactionId::ReviewBench),
                state.faction(dialectic_grid::campaign::FactionId::Meshwrights),
            ],
            factions_before
        );
        assert_eq!(state.act_two_emergency_authority_ticks(), 0);
        assert_eq!(
            CampaignState::replay_with_learning(state.events(), &game.learning_events).unwrap(),
            state
        );
        assert!(matches!(
            CampaignState::replay(state.events()),
            Err(CampaignError::LearningReceipt(_))
        ));

        let unavailable =
            if operation == ActTwoCivicSynthesisOperationId::SynthesizeReviewAnswerability {
                ActTwoCivicSynthesisOperationId::ContextualizeDissentMemory
            } else {
                ActTwoCivicSynthesisOperationId::SynthesizeReviewAnswerability
            };
        let mut rejected = before.clone();
        let rejected_before = rejected.clone();
        assert!(rejected
            .complete_act_two_civic_synthesis(
                "local-player",
                BREAKWATER_FORUM.coord,
                unavailable,
                &game.learning_events,
            )
            .is_err());
        assert_eq!(rejected, rejected_before);
    }

    assert!(saw_review_synthesis);
    assert!(saw_dissent_context);
    assert_eq!(seen.len(), 6);
    assert!(!seen.contains(&ActTwoPublicAnswerabilityArtifactId::NonServiceStagingReviewReply));
    assert_eq!(
        parse("synthesize review").unwrap(),
        Command::CampaignActTwoCivicSynthesis(
            ActTwoCivicSynthesisOperationId::SynthesizeReviewAnswerability
        )
    );
    assert_eq!(
        parse("public-teaching dissent").unwrap(),
        Command::CampaignActTwoCivicSynthesis(
            ActTwoCivicSynthesisOperationId::ContextualizeDissentMemory
        )
    );
    assert!(parse("synthesize emergency").is_err());
}

#[test]
fn every_phase20_answerability_artifact_has_one_fail_closed_civic_synthesis_rule() {
    use ActTwoCivicSynthesisOperationId::{
        ContextualizeDissentMemory, SynthesizeReviewAnswerability,
    };
    let cases = [
        (
            ActTwoPublicAnswerabilityArtifactId::ServiceReviewReply,
            SynthesizeReviewAnswerability,
            ActTwoCivicSynthesisArtifactId::ServiceReviewCivicSynthesis,
            true,
        ),
        (
            ActTwoPublicAnswerabilityArtifactId::ServiceAccountabilityCivicMemory,
            ContextualizeDissentMemory,
            ActTwoCivicSynthesisArtifactId::ServiceAccountabilityCivicContext,
            false,
        ),
        (
            ActTwoPublicAnswerabilityArtifactId::RerouteMitigationReviewReply,
            SynthesizeReviewAnswerability,
            ActTwoCivicSynthesisArtifactId::RerouteMitigationReviewCivicSynthesis,
            true,
        ),
        (
            ActTwoPublicAnswerabilityArtifactId::UnresolvedAccountabilityCivicMemory,
            ContextualizeDissentMemory,
            ActTwoCivicSynthesisArtifactId::UnresolvedAccountabilityCivicContext,
            false,
        ),
        (
            ActTwoPublicAnswerabilityArtifactId::NonServiceStagingReviewReply,
            SynthesizeReviewAnswerability,
            ActTwoCivicSynthesisArtifactId::NonServiceStagingReviewCivicSynthesis,
            true,
        ),
        (
            ActTwoPublicAnswerabilityArtifactId::NonServiceAccountabilityCivicMemory,
            ContextualizeDissentMemory,
            ActTwoCivicSynthesisArtifactId::NonServiceAccountabilityCivicContext,
            false,
        ),
        (
            ActTwoPublicAnswerabilityArtifactId::DurableClosureAccountabilityCivicMemory,
            ContextualizeDissentMemory,
            ActTwoCivicSynthesisArtifactId::DurableClosureAccountabilityCivicContext,
            false,
        ),
    ];

    for (artifact, expected_operation, expected_artifact, review_synthesis) in cases {
        let available = ActTwoCivicSynthesisOperationId::ALL
            .into_iter()
            .filter_map(|operation| {
                act_two_civic_synthesis_decision(artifact, operation).map(|d| (operation, d))
            })
            .collect::<Vec<_>>();
        assert_eq!(available.len(), 1, "{}", artifact.key());
        let (operation, decision) = available[0];
        assert_eq!(operation, expected_operation);
        assert_eq!(decision.local_artifact, expected_artifact);
        assert_eq!(decision.review_answerability_synthesized, review_synthesis);
        assert_eq!(decision.dissent_context_taught, !review_synthesis);
        assert!(decision.public_civic_synthesis_visible);
        assert!(!decision.creates_adjudication);
        assert!(!decision.creates_implementation_authority);
        assert!(!decision.creates_review_admission);
        assert!(!decision.creates_resource_allocation);
        assert!(!decision.creates_funding);
        assert!(!decision.adds_service_fulfillment);
        assert!(!decision.creates_labor_duty);
        assert!(!decision.creates_provider_entitlement);
        assert!(!decision.reactivates_service);
        assert!(!decision.creates_emergency_authority);
        assert!(!decision.creates_contract_or_service_decision);
        assert!(!decision.creates_interop_assignment);
        assert!(!decision.reopens_appeal_or_recovery);
        assert!(!decision.creates_administrative_order);
        assert!(!decision.creates_learning_or_mastery_authority);
        assert!(!decision.creates_cryptographic_proof);
    }
}

#[test]
fn civic_synthesis_rejects_skips_phase6_to_20_mismatch_actor_site_sequence_and_learning_atomically()
{
    let game = reachable_phase20_games()
        .into_iter()
        .find(|game| {
            game.campaign.act_two_public_answerability_artifact()
                == Some(
                    ActTwoPublicAnswerabilityArtifactId::DurableClosureAccountabilityCivicMemory,
                )
        })
        .expect("durable closure Phase-20 fixture");
    let valid_event = civic_synthesis_event(
        &game,
        ActTwoCivicSynthesisOperationId::ContextualizeDissentMemory,
    );
    let receipt = game.campaign.act_two_knowledge_receipt().unwrap();

    let mut skipped =
        CampaignState::replay_with_learning(&game.campaign.events()[..31], &game.learning_events)
            .unwrap();
    let skipped_before = skipped.clone();
    let mut skipped_event = valid_event.clone();
    skipped_event.event_sequence = 32;
    assert!(skipped
        .apply_event_with_learning(&skipped_event, &game.learning_events)
        .is_err());
    assert_eq!(skipped, skipped_before);

    macro_rules! forged {
        ($field:ident, $value:expr) => {{
            let mut event = valid_event.clone();
            if let CampaignEventKind::ActTwoCivicSynthesisRecorded { $field, .. } = &mut event.kind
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
        forged!(
            docket_operation,
            ActTwoCivicDocketOperationId::AdmitAllocatedReview
        ),
        forged!(
            docket_artifact,
            ActTwoCivicDocketArtifactId::NonServiceAccountabilityDocket
        ),
        forged!(docket_review_admitted, true),
        forged!(docket_accountability_recorded, false),
        forged!(
            public_notice_operation,
            ActTwoPublicNoticeOperationId::PublishReviewNotice
        ),
        forged!(
            public_notice_artifact,
            ActTwoPublicNoticeArtifactId::NonServiceAccountabilityIndex
        ),
        forged!(review_notice_published, true),
        forged!(accountability_index_published, false),
        forged!(public_visibility_recorded, false),
        forged!(
            civic_watch_operation,
            ActTwoCivicWatchOperationId::MirrorReviewWatchBulletin
        ),
        forged!(
            civic_watch_artifact,
            ActTwoCivicWatchArtifactId::NonServiceAccountability
        ),
        forged!(review_watch_completed, true),
        forged!(accountability_watch_completed, false),
        forged!(civic_readership_visible, false),
        forged!(annotation_actor, NamedActorId::JunPark),
        forged!(
            annotation_operation,
            ActTwoPublicAnnotationOperationId::ReviewWatch
        ),
        forged!(
            annotation_artifact,
            ActTwoPublicAnnotationArtifactId::NonServiceAccountability
        ),
        forged!(review_annotation_completed, true),
        forged!(accountability_annotation_completed, false),
        forged!(cross_tendency_public_discourse_visible, false),
        forged!(reasoning_actor, PostActOneActorId::NiaCalder),
        forged!(
            reasoning_operation,
            ActTwoPublicReasoningOperationId::AcknowledgeReview
        ),
        forged!(
            reasoning_artifact,
            ActTwoPublicReasoningArtifactId::NonServiceAccountabilityDissent
        ),
        forged!(review_contestability_acknowledged, true),
        forged!(accountability_dissent_registered, false),
        forged!(public_reasoning_visible, false),
        forged!(response_actor, NamedActorId::SableQuine),
        forged!(
            answerability_operation,
            ActTwoPublicAnswerabilityOperationId::ReplyToReview
        ),
        forged!(
            answerability_artifact,
            ActTwoPublicAnswerabilityArtifactId::NonServiceAccountabilityCivicMemory
        ),
        forged!(review_answerability_replied, true),
        forged!(dissent_civic_memory_recorded, false),
        forged!(public_answerability_visible, false),
        forged!(
            operation,
            ActTwoCivicSynthesisOperationId::SynthesizeReviewAnswerability
        ),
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
        .complete_act_two_civic_synthesis(
            "local-player",
            BREAKWATER_FORUM.coord,
            ActTwoCivicSynthesisOperationId::SynthesizeReviewAnswerability,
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
            event_sequence: 32,
            ..valid_event.clone()
        },
        CampaignEvent {
            event_sequence: 34,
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
    if let CampaignEventKind::ActTwoCivicSynthesisRecorded { receipt, .. } =
        &mut wrong_receipt_event.kind
    {
        *receipt = forged_receipt;
    }
    let mut wrong_receipt = game.campaign.clone();
    let before = wrong_receipt.clone();
    assert!(wrong_receipt
        .apply_event_with_learning(&wrong_receipt_event, &game.learning_events)
        .is_err());
    assert_eq!(wrong_receipt, before);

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

    let mut committed = game.campaign.clone();
    committed
        .apply_event_with_learning(&valid_event, &game.learning_events)
        .unwrap();
    assert_eq!(committed.events().len(), 33);
    assert_eq!(
        committed.current_objective(),
        CampaignObjectiveId::RelayCivicSynthesisComplete
    );
    assert_eq!(
        committed.act_two_civic_synthesis_artifact(),
        Some(ActTwoCivicSynthesisArtifactId::DurableClosureAccountabilityCivicContext)
    );
    assert!(!committed.act_two_review_answerability_synthesized());
    assert!(committed.act_two_dissent_context_taught());
    assert!(committed.act_two_public_civic_synthesis_visible());
    assert_eq!(
        committed.act_two_public_answerability_artifact(),
        Some(ActTwoPublicAnswerabilityArtifactId::DurableClosureAccountabilityCivicMemory)
    );
    assert!(!committed.act_two_review_answerability_replied());
    assert!(committed.act_two_dissent_civic_memory_recorded());
    assert!(committed.act_two_public_answerability_visible());
    assert_eq!(committed.act_two_emergency_authority_ticks(), 0);

    let mut duplicate = valid_event.clone();
    duplicate.event_sequence = 34;
    let before = committed.clone();
    assert!(committed
        .apply_event_with_learning(&duplicate, &game.learning_events)
        .is_err());
    assert_eq!(committed, before);
}
