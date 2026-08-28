use std::collections::BTreeMap;
use std::fmt;

use crate::campaign_content::{
    act_two_actor_definition, act_two_civic_consequence_decision, act_two_civic_docket_decision,
    act_two_civic_synthesis_decision, act_two_civic_watch_decision, act_two_counterparty_decision,
    act_two_downstream_decision, act_two_handoff_decision, act_two_hearing_decision,
    act_two_implementation_decision, act_two_institutional_choice,
    act_two_labor_settlement_decision, act_two_public_annotation_decision,
    act_two_public_answerability_decision, act_two_public_notice_decision,
    act_two_public_reasoning_decision, act_two_public_resource_decision, act_two_review_choice,
    actor_definition, branch_definition, contract_definition, dialogue_choice,
    phase_three_bargain_choice, phase_three_resolution, phase_three_scope_choice,
    post_act_one_actor_definition, ActOneBranchId, ActOneContractId, ActTwoActorId,
    ActTwoAftermathServiceId, ActTwoAlignmentId, ActTwoCivicConsequenceArtifactId,
    ActTwoCivicConsequenceDecisionDef, ActTwoCivicConsequenceOperationId,
    ActTwoCivicDocketArtifactId, ActTwoCivicDocketDecisionDef, ActTwoCivicDocketOperationId,
    ActTwoCivicSynthesisArtifactId, ActTwoCivicSynthesisDecisionDef,
    ActTwoCivicSynthesisOperationId, ActTwoCivicWatchArtifactId, ActTwoCivicWatchDecisionDef,
    ActTwoCivicWatchOperationId, ActTwoCounterpartyArtifactId, ActTwoCounterpartyDecisionDef,
    ActTwoCounterpartyResponseId, ActTwoDownstreamArtifactId, ActTwoDownstreamDecisionDef,
    ActTwoDownstreamOperationId, ActTwoHandoffDispositionId, ActTwoHandoffMechanismId,
    ActTwoHearingDecisionDef, ActTwoHearingRemedyId, ActTwoImplementationArtifactId,
    ActTwoImplementationDecisionDef, ActTwoImplementationOperationId, ActTwoInstitutionalChoiceId,
    ActTwoLaborSettlementArtifactId, ActTwoLaborSettlementDecisionDef,
    ActTwoLaborSettlementOperationId, ActTwoPublicAnnotationArtifactId,
    ActTwoPublicAnnotationDecisionDef, ActTwoPublicAnnotationOperationId,
    ActTwoPublicAnswerabilityArtifactId, ActTwoPublicAnswerabilityDecisionDef,
    ActTwoPublicAnswerabilityOperationId, ActTwoPublicNoticeArtifactId,
    ActTwoPublicNoticeDecisionDef, ActTwoPublicNoticeOperationId, ActTwoPublicReasoningArtifactId,
    ActTwoPublicReasoningDecisionDef, ActTwoPublicReasoningOperationId,
    ActTwoPublicResourceArtifactId, ActTwoPublicResourceDecisionDef,
    ActTwoPublicResourceOperationId, ActTwoRecoveryStateId, ActTwoReviewChoiceId,
    ActTwoServiceContinuityId, ArcUnlock, DialogueChoiceId, DialogueNodeId, LocationRef,
    NamedActorId, PhaseThreeBargainChoiceId, PhaseThreeCapacityCost, PhaseThreeResolutionId,
    PhaseThreeScopeChoiceId, PostActOneActorId, RewardDef, ACT_ONE_SITES,
    ACT_TWO_ACCOUNTABILITY_HEARING, ACT_TWO_ACCOUNTABILITY_HEARING_ID, ACT_TWO_ACTORS,
    ACT_TWO_CIVIC_CONSEQUENCE_CASE, ACT_TWO_CIVIC_CONSEQUENCE_CASE_ID, ACT_TWO_CIVIC_DOCKET_CASE,
    ACT_TWO_CIVIC_DOCKET_CASE_ID, ACT_TWO_CIVIC_SYNTHESIS_CASE, ACT_TWO_CIVIC_SYNTHESIS_CASE_ID,
    ACT_TWO_CIVIC_WATCH_CASE, ACT_TWO_CIVIC_WATCH_CASE_ID, ACT_TWO_COUNTERPARTY_RELIANCE_CASE,
    ACT_TWO_COUNTERPARTY_RELIANCE_CASE_ID, ACT_TWO_CREDENTIAL_HANDOFF_CASE,
    ACT_TWO_CREDENTIAL_HANDOFF_CASE_ID, ACT_TWO_DOWNSTREAM_OBLIGATION_CASE,
    ACT_TWO_DOWNSTREAM_OBLIGATION_CASE_ID, ACT_TWO_IMPLEMENTATION_DAY_CASE,
    ACT_TWO_IMPLEMENTATION_DAY_CASE_ID, ACT_TWO_INSTITUTIONAL_CHOICES,
    ACT_TWO_INSTITUTIONAL_CONFLICT, ACT_TWO_LABOR_SETTLEMENT_CASE,
    ACT_TWO_LABOR_SETTLEMENT_CASE_ID, ACT_TWO_PUBLIC_ANNOTATION_CASE,
    ACT_TWO_PUBLIC_ANNOTATION_CASE_ID, ACT_TWO_PUBLIC_ANSWERABILITY_CASE,
    ACT_TWO_PUBLIC_ANSWERABILITY_CASE_ID, ACT_TWO_PUBLIC_NOTICE_CASE,
    ACT_TWO_PUBLIC_NOTICE_CASE_ID, ACT_TWO_PUBLIC_REASONING_CASE, ACT_TWO_PUBLIC_REASONING_CASE_ID,
    ACT_TWO_PUBLIC_RESOURCE_CASE, ACT_TWO_PUBLIC_RESOURCE_CASE_ID, ACT_TWO_REVIEW_CHOICES,
    BREAKWATER_FORUM, NAMED_ACTORS, PHASE_THREE_BARGAIN_DIALOGUE, PHASE_THREE_SCOPE_DIALOGUE,
    POST_ACT_ONE_ACTORS, REGISTRY_DIALOGUE, TIDEGATE_SWITCHYARD, VOLUNTARY_CONTRACTS,
};
use crate::knowledge::{LearningEvent, QuestId, PASSING_SCORE};
use crate::mastery::{MasteryGraph, MasteryNodeId, MasteryState, INSTITUTIONAL_REASONED_AUTHORITY};
use crate::world::Coord;

pub const MAX_CAMPAIGN_EVENTS: usize = 64;
pub const MAX_CAMPAIGN_ACTOR_BYTES: usize = 64;
pub const CAMPAIGN_INTERACTION_RADIUS: i32 = 1;
pub const PUBLIC_KEY_LAB_COORD: Coord = Coord::new(36, 16);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum CampaignKnowledgeReceiptId {
    InstitutionalReasoning = 1,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ActTwoPhase20AuthorityInput {
    phase19: ActTwoPhase19AuthorityInput,
    answerability_operation: ActTwoPublicAnswerabilityOperationId,
    answerability_artifact: ActTwoPublicAnswerabilityArtifactId,
    review_answerability_replied: bool,
    dissent_civic_memory_recorded: bool,
    public_answerability_visible: bool,
}

fn validate_act_two_phase20_authority(
    state: &CampaignState,
    input: ActTwoPhase20AuthorityInput,
    learning_events: &[LearningEvent],
) -> Result<(), CampaignError> {
    let recorded = state.phase20_authority_input()?;
    if input != recorded {
        return Err(CampaignError::State(
            "Breakwater civic-synthesis input does not exactly match the authoritative Phase-6/7/8/9/10/11/12/13/14/15/16/17/18/19/20 tuple, artifacts, public-reasoning/public-answerability state, and review-reply/dissent-memory flags",
        ));
    }
    validate_act_two_phase19_authority(state, input.phase19, learning_events)?;
    let answerability = act_two_public_answerability_decision(
        input.phase19.reasoning_artifact,
        input.answerability_operation,
    )
    .ok_or(CampaignError::State(
        "authoritative Phase-20 public-answerability operation is unavailable for its retained Phase-19 reasoning artifact at Breakwater civic synthesis",
    ))?;
    if answerability.local_artifact != input.answerability_artifact
        || answerability.review_answerability_replied != input.review_answerability_replied
        || answerability.dissent_civic_memory_recorded != input.dissent_civic_memory_recorded
        || answerability.public_answerability_visible != input.public_answerability_visible
    {
        return Err(CampaignError::State(
            "authoritative Phase-20 operation/local artifact or review-answerability/dissent-memory state is inconsistent at Breakwater civic synthesis",
        ));
    }
    validate_act_two_public_answerability_resources(
        input.phase19.reasoning_artifact,
        input.phase19.review_contestability_acknowledged,
        input.phase19.accountability_dissent_registered,
        input.phase19.public_reasoning_visible,
        input
            .phase19
            .phase18
            .phase17
            .phase16
            .phase15
            .docket_review_admitted,
        answerability,
        state.act_two_emergency_authority_ticks,
    )?;
    Ok(())
}

fn validate_act_two_civic_synthesis_resources(
    answerability_artifact: ActTwoPublicAnswerabilityArtifactId,
    review_answerability_replied: bool,
    dissent_civic_memory_recorded: bool,
    public_answerability_visible: bool,
    docket_review_admitted: bool,
    decision: &ActTwoCivicSynthesisDecisionDef,
    emergency_authority_ticks: u8,
) -> Result<(), CampaignError> {
    if decision.source_public_answerability_artifact != answerability_artifact {
        return Err(CampaignError::State(
            "Breakwater civic-synthesis operation does not match the authoritative Phase-20 Harbor public-answerability artifact",
        ));
    }
    if emergency_authority_ticks != 0 || decision.creates_emergency_authority {
        return Err(CampaignError::State(
            "Phase-21 Breakwater civic synthesis cannot exercise or resurrect emergency authority",
        ));
    }
    if !public_answerability_visible || !decision.public_civic_synthesis_visible {
        return Err(CampaignError::State(
            "Phase-21 Breakwater civic synthesis requires the already-public Phase-20 answerability record and explicit public-synthesis visibility",
        ));
    }
    if review_answerability_replied == dissent_civic_memory_recorded {
        return Err(CampaignError::State(
            "Phase-20 Harbor answerability must remain exactly one review-answerability reply or dissent civic-memory record at Breakwater synthesis",
        ));
    }
    if review_answerability_replied {
        if !docket_review_admitted
            || !decision.review_answerability_synthesized
            || decision.dissent_context_taught
        {
            return Err(CampaignError::State(
                "a Phase-20 review-answerability reply may support one public synthesis only while Phase 15 remains the sole review admission",
            ));
        }
    } else if docket_review_admitted
        || decision.review_answerability_synthesized
        || !decision.dissent_context_taught
    {
        return Err(CampaignError::State(
            "a Phase-20 dissent civic-memory response may yield only public context/teaching and cannot synthesize review admission",
        ));
    }
    if decision.creates_adjudication
        || decision.creates_implementation_authority
        || decision.creates_review_admission
        || decision.creates_resource_allocation
        || decision.creates_funding
        || decision.adds_service_fulfillment
        || decision.creates_labor_duty
        || decision.creates_provider_entitlement
        || decision.reactivates_service
        || decision.creates_contract_or_service_decision
        || decision.creates_interop_assignment
        || decision.reopens_appeal_or_recovery
        || decision.creates_administrative_order
        || decision.creates_learning_or_mastery_authority
        || decision.creates_cryptographic_proof
    {
        return Err(CampaignError::State(
            "Breakwater civic synthesis cannot adjudicate, implement, allocate/fund, fulfill service, assign labor/interoperability, create provider/contract authority, reopen appeal/recovery, reactivate service, issue an administrative order, reward learning/mastery, or mint cryptographic proof",
        ));
    }
    if matches!(
        answerability_artifact,
        ActTwoPublicAnswerabilityArtifactId::ServiceAccountabilityCivicMemory
            | ActTwoPublicAnswerabilityArtifactId::UnresolvedAccountabilityCivicMemory
            | ActTwoPublicAnswerabilityArtifactId::NonServiceAccountabilityCivicMemory
            | ActTwoPublicAnswerabilityArtifactId::DurableClosureAccountabilityCivicMemory
    ) && decision.review_answerability_synthesized
    {
        return Err(CampaignError::State(
            "dissent civic-memory history cannot become a Breakwater review synthesis",
        ));
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ActTwoPhase19AuthorityInput {
    phase18: ActTwoPhase18AuthorityInput,
    reasoning_operation: ActTwoPublicReasoningOperationId,
    reasoning_artifact: ActTwoPublicReasoningArtifactId,
    review_contestability_acknowledged: bool,
    accountability_dissent_registered: bool,
    public_reasoning_visible: bool,
}

fn validate_act_two_phase19_authority(
    state: &CampaignState,
    input: ActTwoPhase19AuthorityInput,
    learning_events: &[LearningEvent],
) -> Result<(), CampaignError> {
    let recorded = state.phase19_authority_input()?;
    if input != recorded {
        return Err(CampaignError::State(
            "Harbor public-answerability input does not exactly match the authoritative Phase-6/7/8/9/10/11/12/13/14/15/16/17/18/19 tuple, artifacts, public-discourse/public-reasoning state, and acknowledgment/dissent flags",
        ));
    }
    validate_act_two_phase18_authority(state, input.phase18, learning_events)?;
    let reasoning = act_two_public_reasoning_decision(
        input.phase18.annotation_artifact,
        input.reasoning_operation,
    )
    .ok_or(CampaignError::State(
        "authoritative Phase-19 public-reasoning operation is unavailable for its retained Phase-18 annotation artifact at Harbor public answerability",
    ))?;
    if reasoning.local_artifact != input.reasoning_artifact
        || reasoning.review_contestability_acknowledged != input.review_contestability_acknowledged
        || reasoning.accountability_dissent_registered != input.accountability_dissent_registered
        || reasoning.public_reasoning_visible != input.public_reasoning_visible
    {
        return Err(CampaignError::State(
            "authoritative Phase-19 operation/local artifact or public-reasoning acknowledgment/dissent state is inconsistent at Harbor public answerability",
        ));
    }
    validate_act_two_public_reasoning_resources(
        input.phase18.annotation_artifact,
        input.phase18.review_annotation_completed,
        input.phase18.accountability_annotation_completed,
        input.phase18.cross_tendency_public_discourse_visible,
        input.phase18.phase17.phase16.phase15.docket_review_admitted,
        reasoning,
        state.act_two_emergency_authority_ticks,
    )?;
    Ok(())
}

fn validate_act_two_public_answerability_resources(
    reasoning_artifact: ActTwoPublicReasoningArtifactId,
    review_contestability_acknowledged: bool,
    accountability_dissent_registered: bool,
    public_reasoning_visible: bool,
    docket_review_admitted: bool,
    decision: &ActTwoPublicAnswerabilityDecisionDef,
    emergency_authority_ticks: u8,
) -> Result<(), CampaignError> {
    if decision.source_public_reasoning_artifact != reasoning_artifact {
        return Err(CampaignError::State(
            "Harbor public-answerability operation does not match the authoritative Phase-19 Tidegate public-reasoning artifact",
        ));
    }
    if emergency_authority_ticks != 0 || decision.creates_emergency_authority {
        return Err(CampaignError::State(
            "Phase-20 Harbor public answerability cannot exercise or resurrect emergency authority",
        ));
    }
    if !public_reasoning_visible || !decision.public_answerability_visible {
        return Err(CampaignError::State(
            "Phase-20 Harbor public answerability requires the already-public Phase-19 reasoning record and explicit answerability visibility",
        ));
    }
    if review_contestability_acknowledged == accountability_dissent_registered {
        return Err(CampaignError::State(
            "Phase-19 Tidegate reasoning must remain exactly one review-contestability acknowledgment or accountability dissent registration at Harbor answerability",
        ));
    }
    if review_contestability_acknowledged {
        if !docket_review_admitted
            || !decision.review_answerability_replied
            || decision.dissent_civic_memory_recorded
        {
            return Err(CampaignError::State(
                "a Phase-19 review-contestability acknowledgment may receive exactly one deliberative answerability reply while Phase 15 remains the sole review admission",
            ));
        }
    } else if docket_review_admitted
        || decision.review_answerability_replied
        || !decision.dissent_civic_memory_recorded
    {
        return Err(CampaignError::State(
            "a Phase-19 accountability dissent may yield only a civic-memory/public-answerability response and cannot synthesize review admission",
        ));
    }
    if decision.creates_adjudication
        || decision.creates_implementation_authority
        || decision.creates_review_admission
        || decision.creates_resource_allocation
        || decision.creates_funding
        || decision.adds_service_fulfillment
        || decision.creates_labor_duty
        || decision.creates_provider_entitlement
        || decision.reactivates_service
        || decision.creates_contract_or_service_decision
        || decision.creates_interop_assignment
        || decision.reopens_appeal_or_recovery
        || decision.creates_administrative_order
    {
        return Err(CampaignError::State(
            "Harbor public answerability cannot adjudicate, implement, allocate/fund, fulfill service, assign labor/interoperability, create provider/contract authority, reopen appeal/recovery, reactivate service, or issue an administrative order",
        ));
    }
    if matches!(
        reasoning_artifact,
        ActTwoPublicReasoningArtifactId::ServiceAccountabilityDissent
            | ActTwoPublicReasoningArtifactId::UnresolvedAccountabilityDissent
            | ActTwoPublicReasoningArtifactId::NonServiceAccountabilityDissent
            | ActTwoPublicReasoningArtifactId::DurableClosureAccountabilityDissent
    ) && decision.review_answerability_replied
    {
        return Err(CampaignError::State(
            "accountability dissent history cannot become a Harbor review-answerability reply",
        ));
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ActTwoPhase18AuthorityInput {
    phase17: ActTwoPhase17AuthorityInput,
    annotation_operation: ActTwoPublicAnnotationOperationId,
    annotation_artifact: ActTwoPublicAnnotationArtifactId,
    review_annotation_completed: bool,
    accountability_annotation_completed: bool,
    cross_tendency_public_discourse_visible: bool,
}

fn validate_act_two_phase18_authority(
    state: &CampaignState,
    input: ActTwoPhase18AuthorityInput,
    learning_events: &[LearningEvent],
) -> Result<(), CampaignError> {
    let recorded = state.phase18_authority_input()?;
    if input != recorded {
        return Err(CampaignError::State(
            "Tidegate public-reasoning input does not exactly match the authoritative Phase-6/7/8/9/10/11/12/13/14/15/16/17/18 tuple, artifacts, watch/readership/annotation state, and public-discourse flags",
        ));
    }
    validate_act_two_phase17_authority(state, input.phase17, learning_events)?;
    let annotation = act_two_public_annotation_decision(
        input.phase17.civic_watch_artifact,
        input.annotation_operation,
    )
    .ok_or(CampaignError::State(
        "authoritative Phase-18 public-annotation operation is unavailable for its retained Phase-17 civic-watch artifact at Tidegate public reasoning",
    ))?;
    if annotation.local_artifact != input.annotation_artifact
        || annotation.review_annotation_completed != input.review_annotation_completed
        || annotation.accountability_annotation_completed
            != input.accountability_annotation_completed
        || annotation.cross_tendency_visible != input.cross_tendency_public_discourse_visible
    {
        return Err(CampaignError::State(
            "authoritative Phase-18 operation/local artifact or annotation/public-discourse state is inconsistent at Tidegate public reasoning",
        ));
    }
    validate_act_two_public_annotation_resources(
        input.phase17.civic_watch_artifact,
        input.phase17.review_watch_completed,
        input.phase17.accountability_watch_completed,
        input.phase17.civic_readership_visible,
        input.phase17.phase16.phase15.docket_review_admitted,
        annotation,
        state.act_two_emergency_authority_ticks,
    )?;
    Ok(())
}

fn validate_act_two_public_reasoning_resources(
    annotation_artifact: ActTwoPublicAnnotationArtifactId,
    review_annotation_completed: bool,
    accountability_annotation_completed: bool,
    cross_tendency_public_discourse_visible: bool,
    docket_review_admitted: bool,
    decision: &ActTwoPublicReasoningDecisionDef,
    emergency_authority_ticks: u8,
) -> Result<(), CampaignError> {
    if decision.source_public_annotation_artifact != annotation_artifact {
        return Err(CampaignError::State(
            "Tidegate public-reasoning operation does not match the authoritative Phase-18 Charter annotation artifact",
        ));
    }
    if emergency_authority_ticks != 0 || decision.creates_emergency_authority {
        return Err(CampaignError::State(
            "Phase-19 Tidegate public reasoning cannot exercise or resurrect emergency authority",
        ));
    }
    if !cross_tendency_public_discourse_visible || !decision.public_reasoning_visible {
        return Err(CampaignError::State(
            "Phase-19 Tidegate public reasoning requires the already-public cross-tendency Charter annotation and explicit public-reasoning visibility",
        ));
    }
    if review_annotation_completed == accountability_annotation_completed {
        return Err(CampaignError::State(
            "Phase-18 Charter annotation must remain exactly one review annotation or accountability annotation at Tidegate public reasoning",
        ));
    }
    if review_annotation_completed {
        if !docket_review_admitted
            || !decision.review_contestability_acknowledged
            || decision.accountability_dissent_registered
        {
            return Err(CampaignError::State(
                "a review annotation may yield exactly one public contestability acknowledgment while retaining the existing Phase-15 admission as sole review authority",
            ));
        }
    } else if docket_review_admitted
        || decision.review_contestability_acknowledged
        || !decision.accountability_dissent_registered
    {
        return Err(CampaignError::State(
            "an accountability annotation may yield only a dissent-register acknowledgment and cannot synthesize review admission",
        ));
    }
    if decision.creates_review_admission
        || decision.creates_resource_allocation
        || decision.creates_funding
        || decision.adds_service_fulfillment
        || decision.creates_labor_duty
        || decision.creates_provider_entitlement
        || decision.reactivates_service
        || decision.creates_contract_or_service_decision
        || decision.creates_interop_assignment
        || decision.reopens_appeal_or_recovery
        || decision.creates_administrative_order
    {
        return Err(CampaignError::State(
            "Tidegate public reasoning cannot adjudicate, allocate/fund, fulfill service, assign labor/interoperability, create provider/contract authority, reopen appeal/recovery, reactivate service, or issue an administrative order",
        ));
    }
    if matches!(
        annotation_artifact,
        ActTwoPublicAnnotationArtifactId::ServiceAccountability
            | ActTwoPublicAnnotationArtifactId::UnresolvedAccountability
            | ActTwoPublicAnnotationArtifactId::NonServiceAccountability
            | ActTwoPublicAnnotationArtifactId::DurableClosureAccountability
    ) && decision.review_contestability_acknowledged
    {
        return Err(CampaignError::State(
            "accountability annotation history cannot become a Tidegate review acknowledgment",
        ));
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ActTwoPhase17AuthorityInput {
    phase16: ActTwoPhase16AuthorityInput,
    civic_watch_operation: ActTwoCivicWatchOperationId,
    civic_watch_artifact: ActTwoCivicWatchArtifactId,
    review_watch_completed: bool,
    accountability_watch_completed: bool,
    civic_readership_visible: bool,
}

fn validate_act_two_phase17_authority(
    state: &CampaignState,
    input: ActTwoPhase17AuthorityInput,
    learning_events: &[LearningEvent],
) -> Result<(), CampaignError> {
    let recorded = state.phase17_authority_input()?;
    if input != recorded {
        return Err(CampaignError::State(
            "Charter public-annotation input does not exactly match the authoritative Phase-6/7/8/9/10/11/12/13/14/15/16/17 tuple, artifacts, publication/watch state, and readership flags",
        ));
    }
    validate_act_two_phase16_authority(state, input.phase16, learning_events)?;
    let watch = act_two_civic_watch_decision(
        input.phase16.public_notice_artifact,
        input.civic_watch_operation,
    )
    .ok_or(CampaignError::State(
        "authoritative Phase-17 civic-watch operation is unavailable for its retained Phase-16 publication artifact at Charter public annotation",
    ))?;
    if watch.local_artifact != input.civic_watch_artifact
        || watch.review_watch_completed != input.review_watch_completed
        || watch.accountability_watch_completed != input.accountability_watch_completed
        || watch.civic_readership_visible != input.civic_readership_visible
    {
        return Err(CampaignError::State(
            "authoritative Phase-17 operation/local artifact or watch/readership state is inconsistent at Charter public annotation",
        ));
    }
    validate_act_two_civic_watch_resources(
        input.phase16.public_notice_artifact,
        input.phase16.review_notice_published,
        input.phase16.accountability_index_published,
        input.phase16.public_visibility_recorded,
        input.phase16.phase15.docket_review_admitted,
        watch,
        state.act_two_emergency_authority_ticks,
    )?;
    Ok(())
}

fn validate_act_two_public_annotation_resources(
    civic_watch_artifact: ActTwoCivicWatchArtifactId,
    review_watch_completed: bool,
    accountability_watch_completed: bool,
    civic_readership_visible: bool,
    docket_review_admitted: bool,
    decision: &ActTwoPublicAnnotationDecisionDef,
    emergency_authority_ticks: u8,
) -> Result<(), CampaignError> {
    if decision.source_civic_watch_artifact != civic_watch_artifact {
        return Err(CampaignError::State(
            "Charter public-annotation operation does not match the authoritative Phase-17 Harbor civic-watch artifact",
        ));
    }
    if emergency_authority_ticks != 0 || decision.creates_emergency_authority {
        return Err(CampaignError::State(
            "Phase-18 Charter public annotation requires emergency authority to remain zero",
        ));
    }
    if !civic_readership_visible || !decision.cross_tendency_visible {
        return Err(CampaignError::State(
            "Phase-18 Charter public annotation requires the already-public Harbor readership record and explicit cross-tendency visibility",
        ));
    }
    if review_watch_completed == accountability_watch_completed {
        return Err(CampaignError::State(
            "Phase-17 Harbor watch must remain exactly one review-watch or accountability-watch bulletin at Charter annotation",
        ));
    }
    if review_watch_completed {
        if !docket_review_admitted
            || !decision.review_annotation_completed
            || decision.accountability_annotation_completed
        {
            return Err(CampaignError::State(
                "an already-admitted review-watch bulletin may receive exactly one bounded review annotation without a second review admission",
            ));
        }
    } else if docket_review_admitted
        || decision.review_annotation_completed
        || !decision.accountability_annotation_completed
    {
        return Err(CampaignError::State(
            "an accountability-watch bulletin may receive only an accountability annotation and cannot synthesize review admission",
        ));
    }
    if decision.creates_review_admission
        || decision.adds_service_fulfillment
        || decision.creates_labor_duty
        || decision.creates_provider_entitlement
        || decision.reactivates_service
        || decision.creates_contract_or_service_decision
    {
        return Err(CampaignError::State(
            "Charter public annotation cannot create review admission, service fulfillment, labor duty, provider entitlement, service reactivation, or a contract/service decision",
        ));
    }
    if matches!(
        civic_watch_artifact,
        ActTwoCivicWatchArtifactId::UnresolvedAccountability
            | ActTwoCivicWatchArtifactId::NonServiceAccountability
            | ActTwoCivicWatchArtifactId::DurableClosureAccountability
    ) && decision.review_annotation_completed
    {
        return Err(CampaignError::State(
            "unresolved, non-service, or durable-closure accountability watch history cannot become a Charter review annotation",
        ));
    }
    Ok(())
}

fn validate_act_two_knowledge_receipt(
    state: &CampaignState,
    receipt: CampaignKnowledgeReceipt,
    learning_events: &[LearningEvent],
) -> Result<(), CampaignError> {
    if receipt.id != CampaignKnowledgeReceiptId::InstitutionalReasoning
        || receipt.mastery_node != INSTITUTIONAL_REASONED_AUTHORITY
    {
        return Err(CampaignError::LearningReceipt(
            "institutional receipt semantic identity or mastery capability is mismatched",
        ));
    }
    if receipt.learning_event_sequence == 0
        || state
            .knowledge_gate_learning_sequence
            .is_none_or(|cursor| receipt.learning_event_sequence <= cursor)
    {
        return Err(CampaignError::LearningReceipt(
            "institutional receipt cursor is stale relative to the Act-I knowledge receipt",
        ));
    }
    let final_index = learning_events
        .iter()
        .position(|event| event.event_sequence == receipt.learning_event_sequence)
        .ok_or(CampaignError::LearningReceipt(
            "institutional receipt cursor is not present in canonical learning history",
        ))?;
    let prefix = &learning_events[..=final_index];
    let final_event = &prefix[final_index];
    if final_event.quest != QuestId::InstitutionalReasoning
        || final_event.stage_index != 3
        || final_event.score < PASSING_SCORE
        || !final_event.advanced
        || !final_event.quest_completed
    {
        return Err(CampaignError::LearningReceipt(
            "institutional receipt must point exactly at the completed final reasoning stage",
        ));
    }
    for prerequisite in [QuestId::RsaWorkshop, QuestId::ElGamalRelay] {
        if !prefix
            .iter()
            .any(|event| event.quest == prerequisite && event.advanced && event.quest_completed)
        {
            return Err(CampaignError::LearningReceipt(
                "institutional receipt is missing the completed RSA/ElGamal foundation",
            ));
        }
    }
    let graph = MasteryGraph::canonical()
        .map_err(|_| CampaignError::LearningReceipt("canonical mastery graph validation failed"))?;
    let mastery = MasteryState::replay(&graph, MasteryState::canonical_domain_genesis, prefix)
        .map_err(|_| {
            CampaignError::LearningReceipt(
                "institutional receipt learning history does not replay exactly into mastery",
            )
        })?;
    if !mastery.node_mastered(&graph, receipt.mastery_node) {
        return Err(CampaignError::LearningReceipt(
            "institutional receipt mastery capability is not proven at its learning cursor",
        ));
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ActTwoPhase16AuthorityInput {
    phase15: ActTwoPhase15AuthorityInput,
    public_notice_operation: ActTwoPublicNoticeOperationId,
    public_notice_artifact: ActTwoPublicNoticeArtifactId,
    review_notice_published: bool,
    accountability_index_published: bool,
    public_visibility_recorded: bool,
}

fn validate_act_two_phase16_authority(
    state: &CampaignState,
    input: ActTwoPhase16AuthorityInput,
    learning_events: &[LearningEvent],
) -> Result<(), CampaignError> {
    let recorded = state.phase16_authority_input()?;
    if input != recorded {
        return Err(CampaignError::State(
            "Harbor civic-watch input does not exactly match the authoritative Phase-6/7/8/9/10/11/12/13/14/15/16 tuple, artifacts, docket state, and publication state",
        ));
    }
    validate_act_two_phase15_authority(state, input.phase15, learning_events)?;
    let notice = act_two_public_notice_decision(
        input.phase15.docket_artifact,
        input.public_notice_operation,
    )
    .ok_or(CampaignError::State(
        "authoritative Phase-16 publication operation is unavailable for its retained Phase-15 docket artifact at Harbor civic watch",
    ))?;
    if notice.local_artifact != input.public_notice_artifact
        || notice.review_notice_published != input.review_notice_published
        || notice.accountability_index_published != input.accountability_index_published
        || notice.public_visibility_recorded != input.public_visibility_recorded
    {
        return Err(CampaignError::State(
            "authoritative Phase-16 publication operation/local artifact or visibility state is inconsistent at Harbor civic watch",
        ));
    }
    validate_act_two_public_notice_resources(
        input.phase15.phase14.phase13.institutional_choice,
        input.phase15.phase14.phase13.aftermath_service_state,
        input.phase15.docket_artifact,
        input.phase15.docket_review_admitted,
        input.phase15.docket_accountability_recorded,
        notice,
        state.act_two_emergency_authority_ticks,
    )?;
    Ok(())
}

fn validate_act_two_civic_watch_resources(
    public_notice_artifact: ActTwoPublicNoticeArtifactId,
    review_notice_published: bool,
    accountability_index_published: bool,
    public_visibility_recorded: bool,
    docket_review_admitted: bool,
    decision: &ActTwoCivicWatchDecisionDef,
    emergency_authority_ticks: u8,
) -> Result<(), CampaignError> {
    if decision.source_public_notice_artifact != public_notice_artifact {
        return Err(CampaignError::State(
            "Harbor civic-watch operation does not match the authoritative Phase-16 public-notice artifact",
        ));
    }
    if emergency_authority_ticks != 0 || decision.creates_emergency_authority {
        return Err(CampaignError::State(
            "Phase-17 Harbor civic watch requires emergency authority to remain zero",
        ));
    }
    if !public_visibility_recorded || !decision.civic_readership_visible {
        return Err(CampaignError::State(
            "Phase-17 Harbor civic watch requires an already-public Phase-16 record and explicit civic readership visibility",
        ));
    }
    if review_notice_published == accountability_index_published {
        return Err(CampaignError::State(
            "Phase-16 publication must remain exactly one review notice or accountability index at Harbor civic watch",
        ));
    }
    if review_notice_published {
        if !docket_review_admitted
            || !decision.review_watch_completed
            || decision.accountability_watch_completed
        {
            return Err(CampaignError::State(
                "an already-admitted public review may become exactly one review-watch bulletin without a second review admission",
            ));
        }
    } else if docket_review_admitted
        || decision.review_watch_completed
        || !decision.accountability_watch_completed
    {
        return Err(CampaignError::State(
            "an accountability index may become only an accountability-watch bulletin and cannot synthesize review admission",
        ));
    }
    if decision.creates_review_admission
        || decision.adds_service_fulfillment
        || decision.creates_labor_duty
        || decision.creates_provider_entitlement
        || decision.reactivates_service
    {
        return Err(CampaignError::State(
            "Harbor civic watch cannot create review admission, service fulfillment, labor duty, provider entitlement, or service reactivation",
        ));
    }
    if matches!(
        public_notice_artifact,
        ActTwoPublicNoticeArtifactId::UnresolvedAccountabilityIndex
            | ActTwoPublicNoticeArtifactId::NonServiceAccountabilityIndex
            | ActTwoPublicNoticeArtifactId::DurableClosureAccountabilityIndex
    ) && decision.review_watch_completed
    {
        return Err(CampaignError::State(
            "unresolved, non-service, or durable-closure accountability history cannot become a Harbor review-watch bulletin",
        ));
    }
    Ok(())
}

fn validate_act_two_public_notice_resources(
    recorded_choice: ActTwoInstitutionalChoiceId,
    recorded_aftermath: ActTwoAftermathServiceId,
    docket_artifact: ActTwoCivicDocketArtifactId,
    docket_review_admitted: bool,
    docket_accountability_recorded: bool,
    decision: &ActTwoPublicNoticeDecisionDef,
    emergency_authority_ticks: u8,
) -> Result<(), CampaignError> {
    if decision.source_docket_artifact != docket_artifact {
        return Err(CampaignError::State(
            "Public Key Lab notice operation does not match the authoritative Phase-15 civic-docket artifact",
        ));
    }
    if recorded_choice == ActTwoInstitutionalChoiceId::ReciprocalCredentialExit
        && emergency_authority_ticks != 0
    {
        return Err(CampaignError::State(
            "reciprocal-provider public notice cannot manufacture emergency entitlement",
        ));
    }
    if emergency_authority_ticks != 0 || decision.creates_emergency_authority {
        return Err(CampaignError::State(
            "Phase-16 Public Key Lab publication requires emergency authority to remain zero",
        ));
    }
    if !docket_accountability_recorded || !decision.public_visibility_recorded {
        return Err(CampaignError::State(
            "Phase-16 Public Key Lab publication requires the settled Phase-15 accountability record and explicit public visibility",
        ));
    }
    let review_artifact = matches!(
        docket_artifact,
        ActTwoCivicDocketArtifactId::ServiceReviewDocketAdmission
            | ActTwoCivicDocketArtifactId::RerouteMitigationReviewDocketAdmission
            | ActTwoCivicDocketArtifactId::NonServiceStagingReviewDocketAdmission
    );
    if review_artifact != docket_review_admitted {
        return Err(CampaignError::State(
            "Phase-15 review-admitted flag does not match its authoritative civic-docket artifact",
        ));
    }
    if docket_review_admitted {
        if !decision.review_notice_published || decision.accountability_index_published {
            return Err(CampaignError::State(
                "an admitted Phase-15 review may publish exactly one bounded review notice only",
            ));
        }
    } else if decision.review_notice_published || !decision.accountability_index_published {
        return Err(CampaignError::State(
            "an accountability-only Phase-15 docket may publish only an accountability index entry and cannot synthesize review admission",
        ));
    }
    if decision.creates_review_admission
        || decision.adds_service_fulfillment
        || decision.creates_labor_duty
        || decision.creates_provider_entitlement
        || decision.reactivates_service
    {
        return Err(CampaignError::State(
            "Public Key Lab publication cannot create review admission, service fulfillment, labor duty, provider entitlement, or service reactivation",
        ));
    }
    if matches!(
        docket_artifact,
        ActTwoCivicDocketArtifactId::UnresolvedAccountabilityDocket
            | ActTwoCivicDocketArtifactId::NonServiceAccountabilityDocket
            | ActTwoCivicDocketArtifactId::DurableClosureAccountabilityDocket
    ) && decision.review_notice_published
    {
        return Err(CampaignError::State(
            "unresolved, non-service, or durable-closure accountability history cannot become an admitted public review notice",
        ));
    }
    if matches!(
        recorded_aftermath,
        ActTwoAftermathServiceId::PausedWithRecovery
            | ActTwoAftermathServiceId::ClosedWithRecovery
            | ActTwoAftermathServiceId::DurableClosure
    ) && decision.reactivates_service
    {
        return Err(CampaignError::State(
            "paused or closed Relay-17 service cannot be reactivated by public notice publication",
        ));
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ActTwoPhase15AuthorityInput {
    phase14: ActTwoPhase14AuthorityInput,
    docket_operation: ActTwoCivicDocketOperationId,
    docket_artifact: ActTwoCivicDocketArtifactId,
    docket_review_admitted: bool,
    docket_accountability_recorded: bool,
}

fn validate_act_two_phase15_authority(
    state: &CampaignState,
    input: ActTwoPhase15AuthorityInput,
    learning_events: &[LearningEvent],
) -> Result<(), CampaignError> {
    let recorded = state.phase15_authority_input()?;
    if input != recorded {
        return Err(CampaignError::State(
            "Public Key Lab notice input does not exactly match the authoritative Phase-6/7/8/9/10/11/12/13/14/15 tuple, artifacts, and docket state",
        ));
    }
    validate_act_two_phase14_authority(state, input.phase14, learning_events)?;
    let docket = act_two_civic_docket_decision(
        input.phase14.public_artifact,
        input.docket_operation,
    )
    .ok_or(CampaignError::State(
        "authoritative Phase-15 civic-docket operation is unavailable for its retained Phase-14 public-resource artifact at Public Key Lab publication",
    ))?;
    if docket.local_artifact != input.docket_artifact
        || docket.review_admitted != input.docket_review_admitted
        || docket.accountability_recorded != input.docket_accountability_recorded
        || docket.source_public_artifact != input.phase14.public_artifact
    {
        return Err(CampaignError::State(
            "authoritative Phase-15 operation/local artifact or review/accountability state is inconsistent at Public Key Lab publication",
        ));
    }
    validate_act_two_civic_docket_resources(
        input.phase14.phase13.institutional_choice,
        input.phase14.phase13.aftermath_service_state,
        input.phase14.public_artifact,
        input.phase14.public_allocation_completed,
        input.phase14.public_accountability_observed,
        docket,
        state.act_two_emergency_authority_ticks,
    )?;
    if !input.docket_accountability_recorded {
        return Err(CampaignError::State(
            "Public Key Lab publication requires the authoritative Phase-15 accountability record",
        ));
    }
    Ok(())
}

fn validate_act_two_civic_consequence_resources(
    recorded_choice: ActTwoInstitutionalChoiceId,
    recorded_aftermath: ActTwoAftermathServiceId,
    downstream_artifact: ActTwoDownstreamArtifactId,
    decision: &ActTwoCivicConsequenceDecisionDef,
    emergency_authority_ticks: u8,
    meshwright_capacity: u8,
) -> Result<(), CampaignError> {
    if recorded_choice == ActTwoInstitutionalChoiceId::ReciprocalCredentialExit
        && emergency_authority_ticks != 0
    {
        return Err(CampaignError::State(
            "reciprocal-route Tidegate settlement cannot manufacture emergency entitlement",
        ));
    }
    if emergency_authority_ticks != 0 {
        return Err(CampaignError::State(
            "Phase-12 Tidegate civic settlement requires emergency authority to remain zero",
        ));
    }
    if meshwright_capacity < decision.meshwright_capacity_cost {
        return Err(CampaignError::State(
            "Tidegate civic settlement requires unavailable Meshwright interoperability capacity",
        ));
    }
    if matches!(
        downstream_artifact,
        ActTwoDownstreamArtifactId::OrdinaryServiceReroute
            | ActTwoDownstreamArtifactId::OrdinaryRefusalReroute
            | ActTwoDownstreamArtifactId::ReciprocalServiceReroute
            | ActTwoDownstreamArtifactId::ReciprocalRefusalReroute
            | ActTwoDownstreamArtifactId::FreshTermsServiceReroute
            | ActTwoDownstreamArtifactId::FreshTermsRefusalReroute
    ) && decision.treats_source_as_fulfilled_service
    {
        return Err(CampaignError::State(
            "a Phase-11 Harbor reroute/refusal/non-fulfillment cannot be silently converted into fulfillment or entitlement",
        ));
    }
    if matches!(
        downstream_artifact,
        ActTwoDownstreamArtifactId::RecoveryFilingHandoff
            | ActTwoDownstreamArtifactId::PortableExitHandoff
            | ActTwoDownstreamArtifactId::RecoveryExportHandoff
            | ActTwoDownstreamArtifactId::ClosureRecordHandoff
    ) && decision.treats_source_as_fulfilled_service
    {
        return Err(CampaignError::State(
            "re-entry, recovery, portability, or closure Harbor artifacts cannot become hidden service-reactivation tokens at Tidegate",
        ));
    }
    if matches!(
        recorded_aftermath,
        ActTwoAftermathServiceId::PausedWithRecovery
            | ActTwoAftermathServiceId::ClosedWithRecovery
            | ActTwoAftermathServiceId::DurableClosure
    ) && decision.treats_source_as_fulfilled_service
    {
        return Err(CampaignError::State(
            "paused or closed Relay-17 service cannot be reactivated by Tidegate civic settlement",
        ));
    }
    Ok(())
}

fn validate_act_two_labor_settlement_resources(
    recorded_choice: ActTwoInstitutionalChoiceId,
    recorded_aftermath: ActTwoAftermathServiceId,
    civic_artifact: ActTwoCivicConsequenceArtifactId,
    decision: &ActTwoLaborSettlementDecisionDef,
    emergency_authority_ticks: u8,
    relief_capacity: u8,
) -> Result<(), CampaignError> {
    if recorded_choice == ActTwoInstitutionalChoiceId::ReciprocalCredentialExit
        && emergency_authority_ticks != 0
    {
        return Err(CampaignError::State(
            "reciprocal-provider labor settlement cannot manufacture emergency entitlement",
        ));
    }
    if emergency_authority_ticks != 0 {
        return Err(CampaignError::State(
            "Phase-13 Tidegate labor settlement requires emergency authority to remain zero",
        ));
    }
    if relief_capacity < decision.relief_capacity_cost {
        return Err(CampaignError::State(
            "Tidegate labor settlement requires unavailable worker-controlled relief-loading capacity",
        ));
    }
    if matches!(
        civic_artifact,
        ActTwoCivicConsequenceArtifactId::InteroperableReroute
            | ActTwoCivicConsequenceArtifactId::UnresolvedRerouteRecord
    ) && decision.treats_source_as_fulfilled_service
    {
        return Err(CampaignError::State(
            "a Phase-12 reroute or unresolved route record cannot become implicit fulfillment through labor settlement",
        ));
    }
    if matches!(
        civic_artifact,
        ActTwoCivicConsequenceArtifactId::NonServiceInteropRoute
            | ActTwoCivicConsequenceArtifactId::NonServiceLocalRecord
            | ActTwoCivicConsequenceArtifactId::DurableClosureRecord
    ) && decision.treats_source_as_fulfilled_service
    {
        return Err(CampaignError::State(
            "Phase-12 recovery, portability, or closure artifacts cannot reactivate service through labor settlement",
        ));
    }
    if matches!(
        recorded_aftermath,
        ActTwoAftermathServiceId::PausedWithRecovery
            | ActTwoAftermathServiceId::ClosedWithRecovery
            | ActTwoAftermathServiceId::DurableClosure
    ) && decision.treats_source_as_fulfilled_service
    {
        return Err(CampaignError::State(
            "paused or closed Relay-17 service cannot be reactivated by Tidegate labor settlement",
        ));
    }
    if civic_artifact == ActTwoCivicConsequenceArtifactId::DurableClosureRecord
        && decision.labor_duty_completed
    {
        return Err(CampaignError::State(
            "durable closure permits a labor load record only; no service shift can be staffed",
        ));
    }
    Ok(())
}

fn validate_act_two_public_resource_resources(
    recorded_choice: ActTwoInstitutionalChoiceId,
    recorded_aftermath: ActTwoAftermathServiceId,
    labor_artifact: ActTwoLaborSettlementArtifactId,
    labor_duty_completed: bool,
    decision: &ActTwoPublicResourceDecisionDef,
    emergency_authority_ticks: u8,
    review_capacity: u8,
) -> Result<(), CampaignError> {
    if decision.source_labor_artifact != labor_artifact {
        return Err(CampaignError::State(
            "Breakwater public-resource operation does not match the authoritative Phase-13 local labor artifact",
        ));
    }
    if recorded_choice == ActTwoInstitutionalChoiceId::ReciprocalCredentialExit
        && emergency_authority_ticks != 0
    {
        return Err(CampaignError::State(
            "reciprocal-provider public-resource accountability cannot manufacture emergency entitlement",
        ));
    }
    if emergency_authority_ticks != 0 {
        return Err(CampaignError::State(
            "Phase-14 Breakwater public-resource consequence requires emergency authority to remain zero",
        ));
    }
    if decision.allocation_completed {
        if !labor_duty_completed {
            return Err(CampaignError::State(
                "a Phase-13 load observation cannot silently become a downstream public-resource allocation",
            ));
        }
        if decision.review_capacity_cost != 1 {
            return Err(CampaignError::State(
                "a Breakwater public-resource allocation must consume exactly one bounded Review Bench capacity point",
            ));
        }
    } else if decision.review_capacity_cost != 0 {
        return Err(CampaignError::State(
            "a Breakwater queue/accountability record must not consume public review capacity",
        ));
    }
    if review_capacity < decision.review_capacity_cost {
        return Err(CampaignError::CapacityCost {
            faction: FactionId::ReviewBench,
            needed: decision.review_capacity_cost,
            available: review_capacity,
        });
    }
    if decision.adds_service_fulfillment {
        return Err(CampaignError::State(
            "Phase-14 public-resource accountability cannot add service fulfillment beyond the authoritative Phase-13 result",
        ));
    }
    if matches!(
        labor_artifact,
        ActTwoLaborSettlementArtifactId::RerouteMitigationDuty
            | ActTwoLaborSettlementArtifactId::UnresolvedLoadObservation
    ) && (decision.adds_service_fulfillment || decision.reactivates_service)
    {
        return Err(CampaignError::State(
            "unresolved or rerouted Phase-13 load cannot become implicit fulfillment through Breakwater public-resource allocation",
        ));
    }
    if matches!(
        labor_artifact,
        ActTwoLaborSettlementArtifactId::NonServiceRecordDuty
            | ActTwoLaborSettlementArtifactId::NonServiceLoadObservation
            | ActTwoLaborSettlementArtifactId::DurableClosureLoadObservation
    ) && (decision.adds_service_fulfillment || decision.reactivates_service)
    {
        return Err(CampaignError::State(
            "Phase-13 non-service or closure load cannot reactivate service through Breakwater public-resource accountability",
        ));
    }
    if matches!(
        recorded_aftermath,
        ActTwoAftermathServiceId::PausedWithRecovery
            | ActTwoAftermathServiceId::ClosedWithRecovery
            | ActTwoAftermathServiceId::DurableClosure
    ) && decision.reactivates_service
    {
        return Err(CampaignError::State(
            "paused or closed Relay-17 service cannot be reactivated by Breakwater public-resource accountability",
        ));
    }
    if labor_artifact == ActTwoLaborSettlementArtifactId::DurableClosureLoadObservation
        && decision.allocation_completed
    {
        return Err(CampaignError::State(
            "durable closure permits a public queue record only; no downstream allocation may reopen it",
        ));
    }
    if !decision.accountability_observed {
        return Err(CampaignError::State(
            "Phase-14 Breakwater consequence must leave an explicit public accountability observation",
        ));
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ActTwoPhase13AuthorityInput {
    institutional_choice: ActTwoInstitutionalChoiceId,
    handoff_disposition: ActTwoHandoffDispositionId,
    handoff_mechanism: ActTwoHandoffMechanismId,
    historical_service_state: ActTwoServiceContinuityId,
    hearing_remedy: ActTwoHearingRemedyId,
    aftermath_service_state: ActTwoAftermathServiceId,
    recovery_state: ActTwoRecoveryStateId,
    implementation_operation: ActTwoImplementationOperationId,
    implementation_artifact: ActTwoImplementationArtifactId,
    counterparty_response: ActTwoCounterpartyResponseId,
    counterparty_artifact: ActTwoCounterpartyArtifactId,
    downstream_operation: ActTwoDownstreamOperationId,
    downstream_artifact: ActTwoDownstreamArtifactId,
    civic_operation: ActTwoCivicConsequenceOperationId,
    civic_artifact: ActTwoCivicConsequenceArtifactId,
    labor_operation: ActTwoLaborSettlementOperationId,
    labor_artifact: ActTwoLaborSettlementArtifactId,
    labor_duty_completed: bool,
    unresolved_load_observed: bool,
    receipt: CampaignKnowledgeReceipt,
}

fn validate_act_two_phase13_authority(
    state: &CampaignState,
    input: ActTwoPhase13AuthorityInput,
    learning_events: &[LearningEvent],
) -> Result<(), CampaignError> {
    let recorded = state.phase13_authority_input()?;
    if input != recorded {
        return Err(CampaignError::State(
            "Breakwater public-resource input does not exactly match the authoritative Phase-6/7/8/9/10/11/12/13 tuple, artifacts, and labor state",
        ));
    }

    let handoff = act_two_handoff_decision(input.institutional_choice, input.handoff_disposition);
    if handoff.mechanism != input.handoff_mechanism
        || handoff.service_state != input.historical_service_state
    {
        return Err(CampaignError::State(
            "authoritative Phase-7 mechanism/service state is inconsistent at Breakwater public-resource accountability",
        ));
    }
    let hearing = act_two_hearing_decision(input.historical_service_state, input.hearing_remedy);
    if hearing.aftermath_service_state != input.aftermath_service_state
        || hearing.recovery_state != input.recovery_state
    {
        return Err(CampaignError::State(
            "authoritative Phase-8 aftermath/recovery state is inconsistent at Breakwater public-resource accountability",
        ));
    }
    let implementation = act_two_implementation_decision(
        input.aftermath_service_state,
        input.implementation_operation,
    )
    .ok_or(CampaignError::State(
        "authoritative Phase-9 operation is unavailable for its retained aftermath at Breakwater public-resource accountability",
    ))?;
    if implementation.required_recovery_state != input.recovery_state
        || implementation.artifact != input.implementation_artifact
    {
        return Err(CampaignError::State(
            "authoritative Phase-9 operation/artifact is inconsistent at Breakwater public-resource accountability",
        ));
    }
    let counterparty = act_two_counterparty_decision(
        input.implementation_artifact,
        input.counterparty_response,
    )
    .ok_or(CampaignError::State(
        "authoritative Phase-10 response is unavailable for its retained Phase-9 artifact at Breakwater public-resource accountability",
    ))?;
    if counterparty.acknowledgment_artifact != input.counterparty_artifact {
        return Err(CampaignError::State(
            "authoritative Phase-10 response/local artifact is inconsistent at Breakwater public-resource accountability",
        ));
    }
    let downstream =
        act_two_downstream_decision(input.counterparty_artifact, input.downstream_operation).ok_or(
            CampaignError::State(
                "authoritative Phase-11 operation is unavailable for its retained Phase-10 artifact at Breakwater public-resource accountability",
            ),
        )?;
    if downstream.local_artifact != input.downstream_artifact {
        return Err(CampaignError::State(
            "authoritative Phase-11 operation/local artifact is inconsistent at Breakwater public-resource accountability",
        ));
    }
    let civic = act_two_civic_consequence_decision(input.downstream_artifact, input.civic_operation)
        .ok_or(CampaignError::State(
            "authoritative Phase-12 operation is unavailable for its retained Phase-11 artifact at Breakwater public-resource accountability",
        ))?;
    if civic.local_artifact != input.civic_artifact
        || civic.nonfulfillment_or_nonservice_observed
            != state.act_two_civic_nonfulfillment_or_nonservice_observed
    {
        return Err(CampaignError::State(
            "authoritative Phase-12 operation/local artifact is inconsistent at Breakwater public-resource accountability",
        ));
    }
    let labor = act_two_labor_settlement_decision(input.civic_artifact, input.labor_operation)
        .ok_or(CampaignError::State(
            "authoritative Phase-13 operation is unavailable for its retained Phase-12 artifact at Breakwater public-resource accountability",
        ))?;
    if labor.local_artifact != input.labor_artifact
        || labor.labor_duty_completed != input.labor_duty_completed
        || labor.unresolved_load_observed != input.unresolved_load_observed
    {
        return Err(CampaignError::State(
            "authoritative Phase-13 operation/local artifact or labor-duty/load state is inconsistent at Breakwater public-resource accountability",
        ));
    }
    validate_act_two_knowledge_receipt(state, input.receipt, learning_events)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ActTwoPhase14AuthorityInput {
    phase13: ActTwoPhase13AuthorityInput,
    public_operation: ActTwoPublicResourceOperationId,
    public_artifact: ActTwoPublicResourceArtifactId,
    public_allocation_completed: bool,
    public_accountability_observed: bool,
}

fn validate_act_two_phase14_authority(
    state: &CampaignState,
    input: ActTwoPhase14AuthorityInput,
    learning_events: &[LearningEvent],
) -> Result<(), CampaignError> {
    let recorded = state.phase14_authority_input()?;
    if input != recorded {
        return Err(CampaignError::State(
            "Registry civic-docket input does not exactly match the authoritative Phase-6/7/8/9/10/11/12/13/14 tuple, artifacts, and public accountability state",
        ));
    }
    validate_act_two_phase13_authority(state, input.phase13, learning_events)?;
    let public = act_two_public_resource_decision(
        input.phase13.labor_artifact,
        input.public_operation,
    )
    .ok_or(CampaignError::State(
        "authoritative Phase-14 public-resource operation is unavailable for its retained Phase-13 labor artifact at Registry civic docket",
    ))?;
    if public.local_artifact != input.public_artifact
        || public.allocation_completed != input.public_allocation_completed
        || public.accountability_observed != input.public_accountability_observed
        || public.source_labor_artifact != input.phase13.labor_artifact
    {
        return Err(CampaignError::State(
            "authoritative Phase-14 operation/local artifact or allocation/accountability state is inconsistent at Registry civic docket",
        ));
    }
    if public.adds_service_fulfillment || public.reactivates_service {
        return Err(CampaignError::State(
            "authoritative Phase-14 public-resource history cannot contain hidden fulfillment or service reactivation",
        ));
    }
    if !input.public_accountability_observed {
        return Err(CampaignError::State(
            "Registry civic docket requires the authoritative Phase-14 public accountability observation",
        ));
    }
    Ok(())
}

fn validate_act_two_civic_docket_resources(
    recorded_choice: ActTwoInstitutionalChoiceId,
    recorded_aftermath: ActTwoAftermathServiceId,
    public_artifact: ActTwoPublicResourceArtifactId,
    public_allocation_completed: bool,
    public_accountability_observed: bool,
    decision: &ActTwoCivicDocketDecisionDef,
    emergency_authority_ticks: u8,
) -> Result<(), CampaignError> {
    if decision.source_public_artifact != public_artifact {
        return Err(CampaignError::State(
            "Registry civic-docket operation does not match the authoritative Phase-14 local public-resource artifact",
        ));
    }
    if recorded_choice == ActTwoInstitutionalChoiceId::ReciprocalCredentialExit
        && emergency_authority_ticks != 0
    {
        return Err(CampaignError::State(
            "reciprocal-provider civic docket cannot manufacture emergency entitlement",
        ));
    }
    if emergency_authority_ticks != 0 {
        return Err(CampaignError::State(
            "Phase-15 Registry civic docket requires emergency authority to remain zero",
        ));
    }
    if !public_accountability_observed || !decision.accountability_recorded {
        return Err(CampaignError::State(
            "Phase-15 Registry civic docket must preserve explicit Phase-14 public accountability",
        ));
    }
    let allocation_artifact = matches!(
        public_artifact,
        ActTwoPublicResourceArtifactId::ServiceReliefReviewAllocation
            | ActTwoPublicResourceArtifactId::RerouteMitigationReviewAllocation
            | ActTwoPublicResourceArtifactId::NonServiceStagingReviewAllocation
    );
    if allocation_artifact != public_allocation_completed {
        return Err(CampaignError::State(
            "Phase-14 allocation-completed flag does not match its authoritative public-resource artifact",
        ));
    }
    if decision.review_admitted != public_allocation_completed {
        return Err(CampaignError::State(
            "only an actual Phase-14 allocation may admit one bounded downstream Registry review",
        ));
    }
    if decision.adds_service_fulfillment
        || decision.creates_labor_duty
        || decision.creates_provider_entitlement
        || decision.reactivates_service
    {
        return Err(CampaignError::State(
            "Registry civic docket cannot create service fulfillment, labor duty, provider entitlement, or service reactivation",
        ));
    }
    if matches!(
        public_artifact,
        ActTwoPublicResourceArtifactId::UnresolvedQueueObservation
    ) && decision.review_admitted
    {
        return Err(CampaignError::State(
            "unresolved or rerouted public queue history cannot become implicit fulfillment through Registry docket admission",
        ));
    }
    if matches!(
        public_artifact,
        ActTwoPublicResourceArtifactId::NonServiceQueueObservation
            | ActTwoPublicResourceArtifactId::DurableClosureQueueObservation
    ) && decision.review_admitted
    {
        return Err(CampaignError::State(
            "non-service or durable-closure queue history may be recorded only and cannot become a funded review admission",
        ));
    }
    if matches!(
        recorded_aftermath,
        ActTwoAftermathServiceId::PausedWithRecovery
            | ActTwoAftermathServiceId::ClosedWithRecovery
            | ActTwoAftermathServiceId::DurableClosure
    ) && decision.reactivates_service
    {
        return Err(CampaignError::State(
            "paused or closed Relay-17 service cannot be reactivated by Registry civic docket",
        ));
    }
    Ok(())
}

fn validate_act_two_downstream_resources(
    recorded_choice: ActTwoInstitutionalChoiceId,
    recorded_aftermath: ActTwoAftermathServiceId,
    counterparty_response: ActTwoCounterpartyResponseId,
    counterparty_artifact: ActTwoCounterpartyArtifactId,
    decision: &ActTwoDownstreamDecisionDef,
    emergency_authority_ticks: u8,
    harbor_capacity: u8,
) -> Result<(), CampaignError> {
    if decision.counterparty_artifact != counterparty_artifact {
        return Err(CampaignError::State(
            "Harbor downstream operation does not match the authoritative Phase-10 local artifact",
        ));
    }
    if recorded_choice == ActTwoInstitutionalChoiceId::ReciprocalCredentialExit
        && emergency_authority_ticks != 0
    {
        return Err(CampaignError::State(
            "reciprocal-route Harbor coordination cannot manufacture emergency entitlement",
        ));
    }
    if emergency_authority_ticks != 0 {
        return Err(CampaignError::State(
            "Phase-11 Harbor coordination requires emergency authority to remain zero",
        ));
    }
    if harbor_capacity < decision.harbor_capacity_cost {
        return Err(CampaignError::State(
            "Harbor Study Cell downstream obligation requires unavailable bounded coordination capacity",
        ));
    }
    if counterparty_response == ActTwoCounterpartyResponseId::DeclineNewService
        && decision.activates_scoped_service
    {
        return Err(CampaignError::State(
            "a Phase-10 Freehouse refusal cannot be silently converted into downstream fulfillment or entitlement",
        ));
    }
    if matches!(
        counterparty_artifact,
        ActTwoCounterpartyArtifactId::RecoveryFilingAcknowledgment
            | ActTwoCounterpartyArtifactId::PortableExitAcknowledgment
            | ActTwoCounterpartyArtifactId::RecoveryExportAcknowledgment
            | ActTwoCounterpartyArtifactId::ClosureAcknowledgment
    ) && decision.activates_scoped_service
    {
        return Err(CampaignError::State(
            "re-entry, recovery, portability, or closure acknowledgment cannot become a hidden service-reactivation token",
        ));
    }
    if matches!(
        recorded_aftermath,
        ActTwoAftermathServiceId::PausedWithRecovery
            | ActTwoAftermathServiceId::ClosedWithRecovery
            | ActTwoAftermathServiceId::DurableClosure
    ) && decision.activates_scoped_service
    {
        return Err(CampaignError::State(
            "paused or closed Relay-17 service cannot be reactivated by Harbor downstream coordination",
        ));
    }
    Ok(())
}

fn validate_act_two_counterparty_resources(
    recorded_choice: ActTwoInstitutionalChoiceId,
    recorded_aftermath: ActTwoAftermathServiceId,
    implementation_artifact: ActTwoImplementationArtifactId,
    decision: &ActTwoCounterpartyDecisionDef,
    emergency_authority_ticks: u8,
    counterparty_capacity: u8,
) -> Result<(), CampaignError> {
    if decision.implementation_artifact != implementation_artifact {
        return Err(CampaignError::State(
            "counterparty response does not match the authoritative Phase-9 artifact",
        ));
    }
    if recorded_choice == ActTwoInstitutionalChoiceId::ReciprocalCredentialExit
        && emergency_authority_ticks != 0
    {
        return Err(CampaignError::State(
            "reciprocal-route counterparty reliance cannot manufacture emergency entitlement",
        ));
    }
    if emergency_authority_ticks != 0 {
        return Err(CampaignError::State(
            "Phase-10 counterparty reliance requires Phase-9 emergency authority to remain zero",
        ));
    }
    if counterparty_capacity < decision.counterparty_capacity_cost {
        return Err(CampaignError::State(
            "Charter Freehouse counterparty reliance requires unavailable bounded capacity",
        ));
    }
    if matches!(
        recorded_aftermath,
        ActTwoAftermathServiceId::PausedWithRecovery
            | ActTwoAftermathServiceId::ClosedWithRecovery
            | ActTwoAftermathServiceId::DurableClosure
    ) && decision.activates_downstream_service
    {
        return Err(CampaignError::State(
            "recovery or closure evidence cannot be used as a hidden service-reactivation token",
        ));
    }
    Ok(())
}

fn validate_act_two_implementation_resources(
    recorded_choice: ActTwoInstitutionalChoiceId,
    decision: &ActTwoImplementationDecisionDef,
    appeal_scope: u8,
    emergency_authority_ticks: u8,
    institutional: FactionId,
    institutional_capacity: u8,
) -> Result<(), CampaignError> {
    if recorded_choice == ActTwoInstitutionalChoiceId::ReciprocalCredentialExit
        && emergency_authority_ticks != 0
    {
        return Err(CampaignError::State(
            "reciprocal-route implementation cannot manufacture emergency entitlement",
        ));
    }
    if emergency_authority_ticks != 0 {
        return Err(CampaignError::State(
            "Phase-9 implementation requires Phase-8 emergency authority to remain fully retired",
        ));
    }
    if appeal_scope < decision.appeal_scope_cost {
        return Err(CampaignError::State(
            "implementation-day operation requires unavailable remaining appeal/recovery scope",
        ));
    }
    if institutional_capacity < decision.institutional_capacity_cost {
        return Err(CampaignError::CapacityCost {
            faction: institutional,
            needed: decision.institutional_capacity_cost,
            available: institutional_capacity,
        });
    }
    Ok(())
}

fn validate_act_two_hearing_resources(
    recorded_choice: ActTwoInstitutionalChoiceId,
    recorded_service: ActTwoServiceContinuityId,
    decision: &ActTwoHearingDecisionDef,
    appeal_scope: u8,
    emergency_authority_ticks: u8,
    institutional: FactionId,
    institutional_capacity: u8,
) -> Result<(), CampaignError> {
    if appeal_scope < decision.appeal_scope_cost {
        return Err(CampaignError::State(
            "accountability remedy requires unavailable remaining appeal scope",
        ));
    }
    if emergency_authority_ticks < decision.emergency_authority_cost {
        return Err(CampaignError::State(
            "accountability remedy requires unavailable bounded emergency authority",
        ));
    }
    if recorded_service == ActTwoServiceContinuityId::ProvisionalBridge
        && emergency_authority_ticks != 0
    {
        return Err(CampaignError::State(
            "the Phase-7 provisional bridge already spent its emergency tick and accountability cannot resurrect it",
        ));
    }
    if recorded_choice == ActTwoInstitutionalChoiceId::ReciprocalCredentialExit
        && (emergency_authority_ticks != 0
            || decision.emergency_authority_cost != 0
            || decision.retire_unused_emergency_authority)
    {
        return Err(CampaignError::State(
            "reciprocal-exit accountability has no emergency-authority entitlement to spend, retire, or recreate",
        ));
    }
    if decision.retire_unused_emergency_authority && emergency_authority_ticks == 0 {
        return Err(CampaignError::State(
            "accountability cannot retire emergency authority that is no longer available",
        ));
    }
    if institutional_capacity < decision.institutional_capacity_cost {
        return Err(CampaignError::CapacityCost {
            faction: institutional,
            needed: decision.institutional_capacity_cost,
            available: institutional_capacity,
        });
    }
    Ok(())
}

impl CampaignKnowledgeReceiptId {
    pub const fn key(self) -> &'static str {
        match self {
            Self::InstitutionalReasoning => "receipt.act2-institutional-reasoning",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CampaignKnowledgeReceipt {
    pub id: CampaignKnowledgeReceiptId,
    pub learning_event_sequence: u64,
    pub mastery_node: MasteryNodeId,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum CampaignLocationId {
    ContractRegistry = 1,
    HarborStudyCell = 2,
}

impl CampaignLocationId {
    pub const ALL: [Self; 2] = [Self::ContractRegistry, Self::HarborStudyCell];

    pub const fn key(self) -> &'static str {
        match self {
            Self::ContractRegistry => "site.contract-registry",
            Self::HarborStudyCell => "site.harbor-study-cell",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CampaignLocationDef {
    pub id: CampaignLocationId,
    pub coord: Coord,
    pub label: &'static str,
}

pub const CAMPAIGN_LOCATIONS: [CampaignLocationDef; 2] = [
    CampaignLocationDef {
        id: CampaignLocationId::ContractRegistry,
        coord: Coord::new(6, 4),
        label: "Contract Registry kiosk",
    },
    CampaignLocationDef {
        id: CampaignLocationId::HarborStudyCell,
        coord: Coord::new(18, 10),
        label: "Harbor Mutual study cell",
    },
];

pub fn campaign_location(id: CampaignLocationId) -> &'static CampaignLocationDef {
    CAMPAIGN_LOCATIONS
        .iter()
        .find(|definition| definition.id == id)
        .expect("stable campaign locations have definitions")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum CampaignContractId {
    BasicAccess = 1,
}

impl CampaignContractId {
    pub const fn key(self) -> &'static str {
        match self {
            Self::BasicAccess => "contract.access-01",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        match key.to_ascii_lowercase().as_str() {
            "access-01" | "contract.access-01" | "basic-access" => Some(Self::BasicAccess),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ContractDefinition {
    pub id: CampaignContractId,
    pub title: &'static str,
    pub issuer: &'static str,
    pub terms: &'static str,
    pub policy_context: &'static str,
}

pub const BASIC_ACCESS_CONTRACT: ContractDefinition = ContractDefinition {
    id: CampaignContractId::BasicAccess,
    title: "Universal Access Covenant 01",
    issuer: "Civic Exchange Authority",
    terms: "a signed civic identity credential is required for ordinary housing, transit, and market eligibility; refusal is formally permitted",
    policy_context: "Default Access Schedule plus Exception Notice 07",
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum ArgumentId {
    SignatureImpliesConsent = 1,
}

impl ArgumentId {
    pub const fn key(self) -> &'static str {
        match self {
            Self::SignatureImpliesConsent => "claim.signature-implies-consent",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        match key.to_ascii_lowercase().as_str() {
            "signature-consent" | "claim.signature-implies-consent" => {
                Some(Self::SignatureImpliesConsent)
            }
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ArgumentDefinition {
    pub id: ArgumentId,
    pub premise: &'static str,
    pub conclusion: &'static str,
    pub explanation: &'static str,
}

pub const SIGNATURE_CONSENT_ARGUMENT: ArgumentDefinition = ArgumentDefinition {
    id: ArgumentId::SignatureImpliesConsent,
    premise: "the access contract carries the player's valid signature",
    conclusion: "therefore the agreement was freely consented to",
    explanation: "signature authenticity can establish who signed a record, but it does not by itself establish that refusal was materially available",
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InferenceVerdict {
    Valid,
    Invalid,
}

impl InferenceVerdict {
    pub const fn key(self) -> &'static str {
        match self {
            Self::Valid => "valid",
            Self::Invalid => "invalid",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        match key.to_ascii_lowercase().as_str() {
            "valid" => Some(Self::Valid),
            "invalid" => Some(Self::Invalid),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum EvidenceId {
    ExceptionNotice07 = 1,
}

impl EvidenceId {
    pub const fn key(self) -> &'static str {
        match self {
            Self::ExceptionNotice07 => "evidence.exception-07",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        match key.to_ascii_lowercase().as_str() {
            "exception-07" | "evidence.exception-07" | "notice-07" => Some(Self::ExceptionNotice07),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EvidenceDefinition {
    pub id: EvidenceId,
    pub signer: &'static str,
    pub fingerprint: &'static str,
    pub statement: &'static str,
}

pub const EXCEPTION_NOTICE_07: EvidenceDefinition = EvidenceDefinition {
    id: EvidenceId::ExceptionNotice07,
    signer: "registry.notice-key",
    fingerprint: "D1-A1-EC-07",
    statement: "declining the civic identity covenant suspends ordinary housing, transit, and market eligibility while Exception Notice 07 is active",
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum FactionId {
    HarborMutual = 1,
    CharterLeague = 2,
    ReviewBench = 3,
    Meshwrights = 4,
}

impl FactionId {
    pub const ALL: [Self; 4] = [
        Self::HarborMutual,
        Self::CharterLeague,
        Self::ReviewBench,
        Self::Meshwrights,
    ];

    pub const fn key(self) -> &'static str {
        match self {
            Self::HarborMutual => "faction.harbor-mutual",
            Self::CharterLeague => "faction.charter-league",
            Self::ReviewBench => "faction.review-bench",
            Self::Meshwrights => "faction.meshwrights",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::HarborMutual => "Harbor Mutual",
            Self::CharterLeague => "Charter League",
            Self::ReviewBench => "Review Bench",
            Self::Meshwrights => "Meshwright Cooperative",
        }
    }

    pub const fn motive(self) -> &'static str {
        match self {
            Self::HarborMutual => {
                "mutual aid, public teaching, and institutions that keep evidence contestable"
            }
            Self::CharterLeague => {
                "voluntary exchange, property, and a strict refusal to call structurally coerced assent a contract"
            }
            Self::ReviewBench => {
                "shared administrative standards constrained by bounded review, appeal, and ordinary legal limits"
            }
            Self::Meshwrights => {
                "interoperable verification infrastructure with plural providers and auditable provenance"
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FactionStanding {
    pub trust_basis_points: u16,
    pub coalition_member: bool,
    pub capacity: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VoluntaryContractDecision {
    Accept,
    Refuse,
}

impl VoluntaryContractDecision {
    pub const fn key(self) -> &'static str {
        match self {
            Self::Accept => "accept",
            Self::Refuse => "refuse",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        match key.to_ascii_lowercase().as_str() {
            "accept" | "join" | "sign" => Some(Self::Accept),
            "refuse" | "decline" | "reject" => Some(Self::Refuse),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VoluntaryContractState {
    Unseen,
    Inspected,
    Accepted,
    Refused,
}

impl VoluntaryContractState {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Unseen => "unseen",
            Self::Inspected => "inspected",
            Self::Accepted => "accepted-voluntarily",
            Self::Refused => "refused-without-civic-penalty",
        }
    }

    pub const fn decided(self) -> bool {
        matches!(self, Self::Accepted | Self::Refused)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContractState {
    Unseen,
    Inspected,
    SignedUnderConstraint,
    Challenged,
}

impl ContractState {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Unseen => "unseen",
            Self::Inspected => "inspected",
            Self::SignedUnderConstraint => "signed-under-constraint",
            Self::Challenged => "challenged",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EvidenceState {
    Unavailable,
    HeldUnverified,
    Verified,
    Presented,
}

impl EvidenceState {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Unavailable => "unavailable",
            Self::HeldUnverified => "held-unverified",
            Self::Verified => "verified",
            Self::Presented => "presented",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CampaignObjectiveId {
    ReachRegistry,
    InspectContract,
    SignContract,
    ChallengeConsentInference,
    VerifyExceptionNotice,
    PresentEvidenceToCell,
    FirstContestComplete,
    ChallengeRegistryScope,
    CompleteKnowledgeCircuit,
    DecideCounterContract,
    CommitBranch,
    ActOneComplete,
    ChallengeEmergencyScope,
    ResolveTidegateBargain,
    TidegateDisputeComplete,
    ResolveBreakwaterReview,
    BreakwaterReviewComplete,
    LaterActTwoBranchReady,
    InstitutionalBranchComplete,
    CredentialHandoffComplete,
    RelayAccountabilityComplete,
    RelayImplementationComplete,
    RelayCounterpartyRelianceComplete,
    RelayDownstreamObligationComplete,
    RelayCivicSettlementComplete,
    RelayLaborSettlementComplete,
    RelayPublicResourceComplete,
    RelayCivicDocketComplete,
    RelayPublicNoticeComplete,
    RelayCivicWatchComplete,
    RelayCrossTendencyAnnotationComplete,
    RelayPublicReasoningAcknowledgmentComplete,
    RelayPublicAnswerabilityComplete,
    RelayCivicSynthesisComplete,
}

impl CampaignObjectiveId {
    pub const fn key(self) -> &'static str {
        match self {
            Self::ReachRegistry => "act1.reach-registry",
            Self::InspectContract => "act1.inspect-access-contract",
            Self::SignContract => "act1.sign-access-contract",
            Self::ChallengeConsentInference => "act1.challenge-signature-consent",
            Self::VerifyExceptionNotice => "act1.verify-exception-notice",
            Self::PresentEvidenceToCell => "act1.present-evidence",
            Self::FirstContestComplete => "act1.first-contest-complete",
            Self::ChallengeRegistryScope => "act1.challenge-registry-scope",
            Self::CompleteKnowledgeCircuit => "act1.complete-crypto-circuit",
            Self::DecideCounterContract => "act1.decide-counter-contract",
            Self::CommitBranch => "act1.commit-coalition-branch",
            Self::ActOneComplete => "act1.complete",
            Self::ChallengeEmergencyScope => "act2.challenge-emergency-scope",
            Self::ResolveTidegateBargain => "act2.resolve-tidegate-bargain",
            Self::TidegateDisputeComplete => "act2.tidegate-dispute-complete",
            Self::ResolveBreakwaterReview => "act2.resolve-breakwater-review",
            Self::BreakwaterReviewComplete => "act2.breakwater-review-complete",
            Self::LaterActTwoBranchReady => "act2.later-branch-prerequisite-ready",
            Self::InstitutionalBranchComplete => "act2.institutional-branch-complete",
            Self::CredentialHandoffComplete => "act2.credential-handoff-complete",
            Self::RelayAccountabilityComplete => "act2.relay-accountability-complete",
            Self::RelayImplementationComplete => "act2.relay-implementation-complete",
            Self::RelayCounterpartyRelianceComplete => "act2.relay-counterparty-reliance-complete",
            Self::RelayDownstreamObligationComplete => "act2.relay-downstream-obligation-complete",
            Self::RelayCivicSettlementComplete => "act2.relay-civic-settlement-complete",
            Self::RelayLaborSettlementComplete => "act2.relay-labor-settlement-complete",
            Self::RelayPublicResourceComplete => "act2.relay-public-resource-complete",
            Self::RelayCivicDocketComplete => "act2.relay-civic-docket-complete",
            Self::RelayPublicNoticeComplete => "act2.relay-public-notice-complete",
            Self::RelayCivicWatchComplete => "act2.relay-civic-watch-complete",
            Self::RelayCrossTendencyAnnotationComplete => {
                "act2.relay-cross-tendency-annotation-complete"
            }
            Self::RelayPublicReasoningAcknowledgmentComplete => {
                "act2.relay-public-reasoning-acknowledgment-complete"
            }
            Self::RelayPublicAnswerabilityComplete => "act2.relay-public-answerability-complete",
            Self::RelayCivicSynthesisComplete => "act2.relay-civic-synthesis-complete",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CampaignEvent {
    pub event_sequence: u64,
    pub actor: String,
    pub actor_coord: Coord,
    pub kind: CampaignEventKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CampaignEventKind {
    ContractInspected {
        contract: CampaignContractId,
    },
    ContractSigned {
        contract: CampaignContractId,
    },
    InferenceClassified {
        argument: ArgumentId,
        verdict: InferenceVerdict,
    },
    EvidenceVerified {
        evidence: EvidenceId,
    },
    EvidencePresented {
        evidence: EvidenceId,
        faction: FactionId,
    },
    ActorMet {
        actor: NamedActorId,
    },
    DialogueResolved {
        node: DialogueNodeId,
        choice: DialogueChoiceId,
    },
    KnowledgeGateRecorded {
        actor: NamedActorId,
        learning_event_sequence: u64,
    },
    VoluntaryContractInspected {
        contract: ActOneContractId,
    },
    VoluntaryContractDecided {
        contract: ActOneContractId,
        decision: VoluntaryContractDecision,
    },
    BranchCommitted {
        branch: ActOneBranchId,
    },
    PostActOneEntered {
        actor: PostActOneActorId,
    },
    PostActOneScopeResolved {
        choice: PhaseThreeScopeChoiceId,
    },
    PostActOneResolutionCommitted {
        resolution: PhaseThreeResolutionId,
    },
    ActTwoEntered {
        actor: ActTwoActorId,
    },
    ActTwoReviewCommitted {
        choice: ActTwoReviewChoiceId,
    },
    ActTwoKnowledgeReceiptRecorded {
        receipt: CampaignKnowledgeReceipt,
    },
    ActTwoInstitutionalDecisionCommitted {
        choice: ActTwoInstitutionalChoiceId,
        receipt: CampaignKnowledgeReceipt,
    },
    ActTwoCredentialHandoffResolved {
        institutional_choice: ActTwoInstitutionalChoiceId,
        disposition: ActTwoHandoffDispositionId,
        mechanism: ActTwoHandoffMechanismId,
        receipt: CampaignKnowledgeReceipt,
    },
    ActTwoAccountabilityHearingResolved {
        institutional_choice: ActTwoInstitutionalChoiceId,
        handoff_disposition: ActTwoHandoffDispositionId,
        handoff_mechanism: ActTwoHandoffMechanismId,
        prior_service_state: ActTwoServiceContinuityId,
        remedy: ActTwoHearingRemedyId,
        receipt: CampaignKnowledgeReceipt,
    },
    ActTwoImplementationDayCompleted {
        institutional_choice: ActTwoInstitutionalChoiceId,
        handoff_disposition: ActTwoHandoffDispositionId,
        handoff_mechanism: ActTwoHandoffMechanismId,
        historical_service_state: ActTwoServiceContinuityId,
        hearing_remedy: ActTwoHearingRemedyId,
        aftermath_service_state: ActTwoAftermathServiceId,
        recovery_state: ActTwoRecoveryStateId,
        operation: ActTwoImplementationOperationId,
        receipt: CampaignKnowledgeReceipt,
    },
    ActTwoCounterpartyRelianceResolved {
        institutional_choice: ActTwoInstitutionalChoiceId,
        handoff_disposition: ActTwoHandoffDispositionId,
        handoff_mechanism: ActTwoHandoffMechanismId,
        historical_service_state: ActTwoServiceContinuityId,
        hearing_remedy: ActTwoHearingRemedyId,
        aftermath_service_state: ActTwoAftermathServiceId,
        recovery_state: ActTwoRecoveryStateId,
        implementation_operation: ActTwoImplementationOperationId,
        implementation_artifact: ActTwoImplementationArtifactId,
        response: ActTwoCounterpartyResponseId,
        receipt: CampaignKnowledgeReceipt,
    },
    ActTwoDownstreamObligationCompleted {
        institutional_choice: ActTwoInstitutionalChoiceId,
        handoff_disposition: ActTwoHandoffDispositionId,
        handoff_mechanism: ActTwoHandoffMechanismId,
        historical_service_state: ActTwoServiceContinuityId,
        hearing_remedy: ActTwoHearingRemedyId,
        aftermath_service_state: ActTwoAftermathServiceId,
        recovery_state: ActTwoRecoveryStateId,
        implementation_operation: ActTwoImplementationOperationId,
        implementation_artifact: ActTwoImplementationArtifactId,
        counterparty_response: ActTwoCounterpartyResponseId,
        counterparty_artifact: ActTwoCounterpartyArtifactId,
        operation: ActTwoDownstreamOperationId,
        receipt: CampaignKnowledgeReceipt,
    },
    ActTwoCivicSettlementCompleted {
        institutional_choice: ActTwoInstitutionalChoiceId,
        handoff_disposition: ActTwoHandoffDispositionId,
        handoff_mechanism: ActTwoHandoffMechanismId,
        historical_service_state: ActTwoServiceContinuityId,
        hearing_remedy: ActTwoHearingRemedyId,
        aftermath_service_state: ActTwoAftermathServiceId,
        recovery_state: ActTwoRecoveryStateId,
        implementation_operation: ActTwoImplementationOperationId,
        implementation_artifact: ActTwoImplementationArtifactId,
        counterparty_response: ActTwoCounterpartyResponseId,
        counterparty_artifact: ActTwoCounterpartyArtifactId,
        downstream_operation: ActTwoDownstreamOperationId,
        downstream_artifact: ActTwoDownstreamArtifactId,
        operation: ActTwoCivicConsequenceOperationId,
        receipt: CampaignKnowledgeReceipt,
    },
    ActTwoLaborSettlementCompleted {
        institutional_choice: ActTwoInstitutionalChoiceId,
        handoff_disposition: ActTwoHandoffDispositionId,
        handoff_mechanism: ActTwoHandoffMechanismId,
        historical_service_state: ActTwoServiceContinuityId,
        hearing_remedy: ActTwoHearingRemedyId,
        aftermath_service_state: ActTwoAftermathServiceId,
        recovery_state: ActTwoRecoveryStateId,
        implementation_operation: ActTwoImplementationOperationId,
        implementation_artifact: ActTwoImplementationArtifactId,
        counterparty_response: ActTwoCounterpartyResponseId,
        counterparty_artifact: ActTwoCounterpartyArtifactId,
        downstream_operation: ActTwoDownstreamOperationId,
        downstream_artifact: ActTwoDownstreamArtifactId,
        civic_operation: ActTwoCivicConsequenceOperationId,
        civic_artifact: ActTwoCivicConsequenceArtifactId,
        operation: ActTwoLaborSettlementOperationId,
        receipt: CampaignKnowledgeReceipt,
    },
    ActTwoPublicResourceConsequenceCompleted {
        institutional_choice: ActTwoInstitutionalChoiceId,
        handoff_disposition: ActTwoHandoffDispositionId,
        handoff_mechanism: ActTwoHandoffMechanismId,
        historical_service_state: ActTwoServiceContinuityId,
        hearing_remedy: ActTwoHearingRemedyId,
        aftermath_service_state: ActTwoAftermathServiceId,
        recovery_state: ActTwoRecoveryStateId,
        implementation_operation: ActTwoImplementationOperationId,
        implementation_artifact: ActTwoImplementationArtifactId,
        counterparty_response: ActTwoCounterpartyResponseId,
        counterparty_artifact: ActTwoCounterpartyArtifactId,
        downstream_operation: ActTwoDownstreamOperationId,
        downstream_artifact: ActTwoDownstreamArtifactId,
        civic_operation: ActTwoCivicConsequenceOperationId,
        civic_artifact: ActTwoCivicConsequenceArtifactId,
        labor_operation: ActTwoLaborSettlementOperationId,
        labor_artifact: ActTwoLaborSettlementArtifactId,
        labor_duty_completed: bool,
        unresolved_load_observed: bool,
        civic_actor: ActTwoActorId,
        operation: ActTwoPublicResourceOperationId,
        receipt: CampaignKnowledgeReceipt,
    },
    ActTwoCivicDocketConsequenceCompleted {
        institutional_choice: ActTwoInstitutionalChoiceId,
        handoff_disposition: ActTwoHandoffDispositionId,
        handoff_mechanism: ActTwoHandoffMechanismId,
        historical_service_state: ActTwoServiceContinuityId,
        hearing_remedy: ActTwoHearingRemedyId,
        aftermath_service_state: ActTwoAftermathServiceId,
        recovery_state: ActTwoRecoveryStateId,
        implementation_operation: ActTwoImplementationOperationId,
        implementation_artifact: ActTwoImplementationArtifactId,
        counterparty_response: ActTwoCounterpartyResponseId,
        counterparty_artifact: ActTwoCounterpartyArtifactId,
        downstream_operation: ActTwoDownstreamOperationId,
        downstream_artifact: ActTwoDownstreamArtifactId,
        civic_operation: ActTwoCivicConsequenceOperationId,
        civic_artifact: ActTwoCivicConsequenceArtifactId,
        labor_operation: ActTwoLaborSettlementOperationId,
        labor_artifact: ActTwoLaborSettlementArtifactId,
        labor_duty_completed: bool,
        unresolved_load_observed: bool,
        public_operation: ActTwoPublicResourceOperationId,
        public_artifact: ActTwoPublicResourceArtifactId,
        public_allocation_completed: bool,
        public_accountability_observed: bool,
        registry_actor: NamedActorId,
        operation: ActTwoCivicDocketOperationId,
        receipt: CampaignKnowledgeReceipt,
    },
    ActTwoPublicNoticeConsequenceCompleted {
        institutional_choice: ActTwoInstitutionalChoiceId,
        handoff_disposition: ActTwoHandoffDispositionId,
        handoff_mechanism: ActTwoHandoffMechanismId,
        historical_service_state: ActTwoServiceContinuityId,
        hearing_remedy: ActTwoHearingRemedyId,
        aftermath_service_state: ActTwoAftermathServiceId,
        recovery_state: ActTwoRecoveryStateId,
        implementation_operation: ActTwoImplementationOperationId,
        implementation_artifact: ActTwoImplementationArtifactId,
        counterparty_response: ActTwoCounterpartyResponseId,
        counterparty_artifact: ActTwoCounterpartyArtifactId,
        downstream_operation: ActTwoDownstreamOperationId,
        downstream_artifact: ActTwoDownstreamArtifactId,
        civic_operation: ActTwoCivicConsequenceOperationId,
        civic_artifact: ActTwoCivicConsequenceArtifactId,
        labor_operation: ActTwoLaborSettlementOperationId,
        labor_artifact: ActTwoLaborSettlementArtifactId,
        labor_duty_completed: bool,
        unresolved_load_observed: bool,
        public_operation: ActTwoPublicResourceOperationId,
        public_artifact: ActTwoPublicResourceArtifactId,
        public_allocation_completed: bool,
        public_accountability_observed: bool,
        docket_operation: ActTwoCivicDocketOperationId,
        docket_artifact: ActTwoCivicDocketArtifactId,
        docket_review_admitted: bool,
        docket_accountability_recorded: bool,
        public_actor: NamedActorId,
        operation: ActTwoPublicNoticeOperationId,
        receipt: CampaignKnowledgeReceipt,
    },
    ActTwoCivicWatchBulletinCompleted {
        institutional_choice: ActTwoInstitutionalChoiceId,
        handoff_disposition: ActTwoHandoffDispositionId,
        handoff_mechanism: ActTwoHandoffMechanismId,
        historical_service_state: ActTwoServiceContinuityId,
        hearing_remedy: ActTwoHearingRemedyId,
        aftermath_service_state: ActTwoAftermathServiceId,
        recovery_state: ActTwoRecoveryStateId,
        implementation_operation: ActTwoImplementationOperationId,
        implementation_artifact: ActTwoImplementationArtifactId,
        counterparty_response: ActTwoCounterpartyResponseId,
        counterparty_artifact: ActTwoCounterpartyArtifactId,
        downstream_operation: ActTwoDownstreamOperationId,
        downstream_artifact: ActTwoDownstreamArtifactId,
        civic_operation: ActTwoCivicConsequenceOperationId,
        civic_artifact: ActTwoCivicConsequenceArtifactId,
        labor_operation: ActTwoLaborSettlementOperationId,
        labor_artifact: ActTwoLaborSettlementArtifactId,
        labor_duty_completed: bool,
        unresolved_load_observed: bool,
        public_operation: ActTwoPublicResourceOperationId,
        public_artifact: ActTwoPublicResourceArtifactId,
        public_allocation_completed: bool,
        public_accountability_observed: bool,
        docket_operation: ActTwoCivicDocketOperationId,
        docket_artifact: ActTwoCivicDocketArtifactId,
        docket_review_admitted: bool,
        docket_accountability_recorded: bool,
        public_notice_operation: ActTwoPublicNoticeOperationId,
        public_notice_artifact: ActTwoPublicNoticeArtifactId,
        review_notice_published: bool,
        accountability_index_published: bool,
        public_visibility_recorded: bool,
        civic_actor: NamedActorId,
        operation: ActTwoCivicWatchOperationId,
        receipt: CampaignKnowledgeReceipt,
    },
    ActTwoPublicAnnotationCompleted {
        institutional_choice: ActTwoInstitutionalChoiceId,
        handoff_disposition: ActTwoHandoffDispositionId,
        handoff_mechanism: ActTwoHandoffMechanismId,
        historical_service_state: ActTwoServiceContinuityId,
        hearing_remedy: ActTwoHearingRemedyId,
        aftermath_service_state: ActTwoAftermathServiceId,
        recovery_state: ActTwoRecoveryStateId,
        implementation_operation: ActTwoImplementationOperationId,
        implementation_artifact: ActTwoImplementationArtifactId,
        counterparty_response: ActTwoCounterpartyResponseId,
        counterparty_artifact: ActTwoCounterpartyArtifactId,
        downstream_operation: ActTwoDownstreamOperationId,
        downstream_artifact: ActTwoDownstreamArtifactId,
        civic_operation: ActTwoCivicConsequenceOperationId,
        civic_artifact: ActTwoCivicConsequenceArtifactId,
        labor_operation: ActTwoLaborSettlementOperationId,
        labor_artifact: ActTwoLaborSettlementArtifactId,
        labor_duty_completed: bool,
        unresolved_load_observed: bool,
        public_operation: ActTwoPublicResourceOperationId,
        public_artifact: ActTwoPublicResourceArtifactId,
        public_allocation_completed: bool,
        public_accountability_observed: bool,
        docket_operation: ActTwoCivicDocketOperationId,
        docket_artifact: ActTwoCivicDocketArtifactId,
        docket_review_admitted: bool,
        docket_accountability_recorded: bool,
        public_notice_operation: ActTwoPublicNoticeOperationId,
        public_notice_artifact: ActTwoPublicNoticeArtifactId,
        review_notice_published: bool,
        accountability_index_published: bool,
        public_visibility_recorded: bool,
        civic_watch_operation: ActTwoCivicWatchOperationId,
        civic_watch_artifact: ActTwoCivicWatchArtifactId,
        review_watch_completed: bool,
        accountability_watch_completed: bool,
        civic_readership_visible: bool,
        annotation_actor: NamedActorId,
        operation: ActTwoPublicAnnotationOperationId,
        receipt: CampaignKnowledgeReceipt,
    },
    ActTwoPublicReasoningAcknowledged {
        institutional_choice: ActTwoInstitutionalChoiceId,
        handoff_disposition: ActTwoHandoffDispositionId,
        handoff_mechanism: ActTwoHandoffMechanismId,
        historical_service_state: ActTwoServiceContinuityId,
        hearing_remedy: ActTwoHearingRemedyId,
        aftermath_service_state: ActTwoAftermathServiceId,
        recovery_state: ActTwoRecoveryStateId,
        implementation_operation: ActTwoImplementationOperationId,
        implementation_artifact: ActTwoImplementationArtifactId,
        counterparty_response: ActTwoCounterpartyResponseId,
        counterparty_artifact: ActTwoCounterpartyArtifactId,
        downstream_operation: ActTwoDownstreamOperationId,
        downstream_artifact: ActTwoDownstreamArtifactId,
        civic_operation: ActTwoCivicConsequenceOperationId,
        civic_artifact: ActTwoCivicConsequenceArtifactId,
        labor_operation: ActTwoLaborSettlementOperationId,
        labor_artifact: ActTwoLaborSettlementArtifactId,
        labor_duty_completed: bool,
        unresolved_load_observed: bool,
        public_operation: ActTwoPublicResourceOperationId,
        public_artifact: ActTwoPublicResourceArtifactId,
        public_allocation_completed: bool,
        public_accountability_observed: bool,
        docket_operation: ActTwoCivicDocketOperationId,
        docket_artifact: ActTwoCivicDocketArtifactId,
        docket_review_admitted: bool,
        docket_accountability_recorded: bool,
        public_notice_operation: ActTwoPublicNoticeOperationId,
        public_notice_artifact: ActTwoPublicNoticeArtifactId,
        review_notice_published: bool,
        accountability_index_published: bool,
        public_visibility_recorded: bool,
        civic_watch_operation: ActTwoCivicWatchOperationId,
        civic_watch_artifact: ActTwoCivicWatchArtifactId,
        review_watch_completed: bool,
        accountability_watch_completed: bool,
        civic_readership_visible: bool,
        annotation_actor: NamedActorId,
        annotation_operation: ActTwoPublicAnnotationOperationId,
        annotation_artifact: ActTwoPublicAnnotationArtifactId,
        review_annotation_completed: bool,
        accountability_annotation_completed: bool,
        cross_tendency_public_discourse_visible: bool,
        reasoning_actor: PostActOneActorId,
        operation: ActTwoPublicReasoningOperationId,
        receipt: CampaignKnowledgeReceipt,
    },
    ActTwoPublicAnswerabilityResponded {
        institutional_choice: ActTwoInstitutionalChoiceId,
        handoff_disposition: ActTwoHandoffDispositionId,
        handoff_mechanism: ActTwoHandoffMechanismId,
        historical_service_state: ActTwoServiceContinuityId,
        hearing_remedy: ActTwoHearingRemedyId,
        aftermath_service_state: ActTwoAftermathServiceId,
        recovery_state: ActTwoRecoveryStateId,
        implementation_operation: ActTwoImplementationOperationId,
        implementation_artifact: ActTwoImplementationArtifactId,
        counterparty_response: ActTwoCounterpartyResponseId,
        counterparty_artifact: ActTwoCounterpartyArtifactId,
        downstream_operation: ActTwoDownstreamOperationId,
        downstream_artifact: ActTwoDownstreamArtifactId,
        civic_operation: ActTwoCivicConsequenceOperationId,
        civic_artifact: ActTwoCivicConsequenceArtifactId,
        labor_operation: ActTwoLaborSettlementOperationId,
        labor_artifact: ActTwoLaborSettlementArtifactId,
        labor_duty_completed: bool,
        unresolved_load_observed: bool,
        public_operation: ActTwoPublicResourceOperationId,
        public_artifact: ActTwoPublicResourceArtifactId,
        public_allocation_completed: bool,
        public_accountability_observed: bool,
        docket_operation: ActTwoCivicDocketOperationId,
        docket_artifact: ActTwoCivicDocketArtifactId,
        docket_review_admitted: bool,
        docket_accountability_recorded: bool,
        public_notice_operation: ActTwoPublicNoticeOperationId,
        public_notice_artifact: ActTwoPublicNoticeArtifactId,
        review_notice_published: bool,
        accountability_index_published: bool,
        public_visibility_recorded: bool,
        civic_watch_operation: ActTwoCivicWatchOperationId,
        civic_watch_artifact: ActTwoCivicWatchArtifactId,
        review_watch_completed: bool,
        accountability_watch_completed: bool,
        civic_readership_visible: bool,
        annotation_actor: NamedActorId,
        annotation_operation: ActTwoPublicAnnotationOperationId,
        annotation_artifact: ActTwoPublicAnnotationArtifactId,
        review_annotation_completed: bool,
        accountability_annotation_completed: bool,
        cross_tendency_public_discourse_visible: bool,
        reasoning_actor: PostActOneActorId,
        reasoning_operation: ActTwoPublicReasoningOperationId,
        reasoning_artifact: ActTwoPublicReasoningArtifactId,
        review_contestability_acknowledged: bool,
        accountability_dissent_registered: bool,
        public_reasoning_visible: bool,
        response_actor: NamedActorId,
        operation: ActTwoPublicAnswerabilityOperationId,
        receipt: CampaignKnowledgeReceipt,
    },
    ActTwoCivicSynthesisRecorded {
        institutional_choice: ActTwoInstitutionalChoiceId,
        handoff_disposition: ActTwoHandoffDispositionId,
        handoff_mechanism: ActTwoHandoffMechanismId,
        historical_service_state: ActTwoServiceContinuityId,
        hearing_remedy: ActTwoHearingRemedyId,
        aftermath_service_state: ActTwoAftermathServiceId,
        recovery_state: ActTwoRecoveryStateId,
        implementation_operation: ActTwoImplementationOperationId,
        implementation_artifact: ActTwoImplementationArtifactId,
        counterparty_response: ActTwoCounterpartyResponseId,
        counterparty_artifact: ActTwoCounterpartyArtifactId,
        downstream_operation: ActTwoDownstreamOperationId,
        downstream_artifact: ActTwoDownstreamArtifactId,
        civic_operation: ActTwoCivicConsequenceOperationId,
        civic_artifact: ActTwoCivicConsequenceArtifactId,
        labor_operation: ActTwoLaborSettlementOperationId,
        labor_artifact: ActTwoLaborSettlementArtifactId,
        labor_duty_completed: bool,
        unresolved_load_observed: bool,
        public_operation: ActTwoPublicResourceOperationId,
        public_artifact: ActTwoPublicResourceArtifactId,
        public_allocation_completed: bool,
        public_accountability_observed: bool,
        docket_operation: ActTwoCivicDocketOperationId,
        docket_artifact: ActTwoCivicDocketArtifactId,
        docket_review_admitted: bool,
        docket_accountability_recorded: bool,
        public_notice_operation: ActTwoPublicNoticeOperationId,
        public_notice_artifact: ActTwoPublicNoticeArtifactId,
        review_notice_published: bool,
        accountability_index_published: bool,
        public_visibility_recorded: bool,
        civic_watch_operation: ActTwoCivicWatchOperationId,
        civic_watch_artifact: ActTwoCivicWatchArtifactId,
        review_watch_completed: bool,
        accountability_watch_completed: bool,
        civic_readership_visible: bool,
        annotation_actor: NamedActorId,
        annotation_operation: ActTwoPublicAnnotationOperationId,
        annotation_artifact: ActTwoPublicAnnotationArtifactId,
        review_annotation_completed: bool,
        accountability_annotation_completed: bool,
        cross_tendency_public_discourse_visible: bool,
        reasoning_actor: PostActOneActorId,
        reasoning_operation: ActTwoPublicReasoningOperationId,
        reasoning_artifact: ActTwoPublicReasoningArtifactId,
        review_contestability_acknowledged: bool,
        accountability_dissent_registered: bool,
        public_reasoning_visible: bool,
        response_actor: NamedActorId,
        answerability_operation: ActTwoPublicAnswerabilityOperationId,
        answerability_artifact: ActTwoPublicAnswerabilityArtifactId,
        review_answerability_replied: bool,
        dissent_civic_memory_recorded: bool,
        public_answerability_visible: bool,
        synthesis_actor: ActTwoActorId,
        operation: ActTwoCivicSynthesisOperationId,
        receipt: CampaignKnowledgeReceipt,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CampaignState {
    contract_state: ContractState,
    evidence_state: EvidenceState,
    factions: BTreeMap<FactionId, FactionStanding>,
    civic_cell_open: bool,
    mira_met: bool,
    registry_dialogue_resolved: bool,
    knowledge_gate_learning_sequence: Option<u64>,
    voluntary_contracts: BTreeMap<ActOneContractId, VoluntaryContractState>,
    branch: Option<ActOneBranchId>,
    unlock: Option<ArcUnlock>,
    post_act_one_entered: bool,
    phase_three_scope_resolved: bool,
    phase_three_resolution: Option<PhaseThreeResolutionId>,
    phase_three_relief_capacity: u8,
    phase_three_collective_action_window: u8,
    phase_three_exception_ticks: u8,
    act_two_entered: bool,
    act_two_alignment: Option<ActTwoAlignmentId>,
    act_two_review: Option<ActTwoReviewChoiceId>,
    act_two_knowledge_receipt: Option<CampaignKnowledgeReceipt>,
    act_two_institutional_choice: Option<ActTwoInstitutionalChoiceId>,
    act_two_appeal_scope: u8,
    act_two_voluntary_exit_guarantee: bool,
    act_two_emergency_authority_ticks: u8,
    act_two_handoff_disposition: Option<ActTwoHandoffDispositionId>,
    act_two_handoff_mechanism: Option<ActTwoHandoffMechanismId>,
    act_two_service_continuity: Option<ActTwoServiceContinuityId>,
    act_two_provider_exit_exercised: bool,
    act_two_hearing_remedy: Option<ActTwoHearingRemedyId>,
    act_two_aftermath_service: Option<ActTwoAftermathServiceId>,
    act_two_recovery_state: Option<ActTwoRecoveryStateId>,
    act_two_implementation_operation: Option<ActTwoImplementationOperationId>,
    act_two_implementation_artifact: Option<ActTwoImplementationArtifactId>,
    act_two_counterparty_capacity: u8,
    act_two_counterparty_response: Option<ActTwoCounterpartyResponseId>,
    act_two_counterparty_artifact: Option<ActTwoCounterpartyArtifactId>,
    act_two_counterparty_refusal_or_exit_observed: bool,
    act_two_harbor_coordination_capacity: u8,
    act_two_downstream_operation: Option<ActTwoDownstreamOperationId>,
    act_two_downstream_artifact: Option<ActTwoDownstreamArtifactId>,
    act_two_downstream_refusal_or_reroute_observed: bool,
    act_two_civic_consequence_operation: Option<ActTwoCivicConsequenceOperationId>,
    act_two_civic_consequence_artifact: Option<ActTwoCivicConsequenceArtifactId>,
    act_two_civic_nonfulfillment_or_nonservice_observed: bool,
    act_two_labor_settlement_operation: Option<ActTwoLaborSettlementOperationId>,
    act_two_labor_settlement_artifact: Option<ActTwoLaborSettlementArtifactId>,
    act_two_labor_duty_completed: bool,
    act_two_unresolved_load_observed: bool,
    act_two_public_resource_operation: Option<ActTwoPublicResourceOperationId>,
    act_two_public_resource_artifact: Option<ActTwoPublicResourceArtifactId>,
    act_two_public_resource_allocation_completed: bool,
    act_two_public_accountability_observed: bool,
    act_two_civic_docket_operation: Option<ActTwoCivicDocketOperationId>,
    act_two_civic_docket_artifact: Option<ActTwoCivicDocketArtifactId>,
    act_two_civic_docket_review_admitted: bool,
    act_two_civic_docket_accountability_recorded: bool,
    act_two_public_notice_operation: Option<ActTwoPublicNoticeOperationId>,
    act_two_public_notice_artifact: Option<ActTwoPublicNoticeArtifactId>,
    act_two_public_review_notice_published: bool,
    act_two_public_accountability_index_published: bool,
    act_two_public_visibility_recorded: bool,
    act_two_civic_watch_operation: Option<ActTwoCivicWatchOperationId>,
    act_two_civic_watch_artifact: Option<ActTwoCivicWatchArtifactId>,
    act_two_review_watch_completed: bool,
    act_two_accountability_watch_completed: bool,
    act_two_civic_readership_visible: bool,
    act_two_public_annotation_operation: Option<ActTwoPublicAnnotationOperationId>,
    act_two_public_annotation_artifact: Option<ActTwoPublicAnnotationArtifactId>,
    act_two_review_annotation_completed: bool,
    act_two_accountability_annotation_completed: bool,
    act_two_cross_tendency_public_discourse_visible: bool,
    act_two_public_reasoning_operation: Option<ActTwoPublicReasoningOperationId>,
    act_two_public_reasoning_artifact: Option<ActTwoPublicReasoningArtifactId>,
    act_two_review_contestability_acknowledged: bool,
    act_two_accountability_dissent_registered: bool,
    act_two_public_reasoning_visible: bool,
    act_two_public_answerability_operation: Option<ActTwoPublicAnswerabilityOperationId>,
    act_two_public_answerability_artifact: Option<ActTwoPublicAnswerabilityArtifactId>,
    act_two_review_answerability_replied: bool,
    act_two_dissent_civic_memory_recorded: bool,
    act_two_public_answerability_visible: bool,
    act_two_civic_synthesis_operation: Option<ActTwoCivicSynthesisOperationId>,
    act_two_civic_synthesis_artifact: Option<ActTwoCivicSynthesisArtifactId>,
    act_two_review_answerability_synthesized: bool,
    act_two_dissent_context_taught: bool,
    act_two_public_civic_synthesis_visible: bool,
    last_event_sequence: u64,
    events: Vec<CampaignEvent>,
}

impl CampaignState {
    pub fn starter() -> Self {
        Self {
            contract_state: ContractState::Unseen,
            evidence_state: EvidenceState::Unavailable,
            factions: BTreeMap::from([
                (
                    FactionId::HarborMutual,
                    FactionStanding {
                        trust_basis_points: 0,
                        coalition_member: false,
                        capacity: 0,
                    },
                ),
                (
                    FactionId::CharterLeague,
                    FactionStanding {
                        trust_basis_points: 0,
                        coalition_member: false,
                        capacity: 0,
                    },
                ),
                (
                    FactionId::ReviewBench,
                    FactionStanding {
                        trust_basis_points: 0,
                        coalition_member: false,
                        capacity: 0,
                    },
                ),
                (
                    FactionId::Meshwrights,
                    FactionStanding {
                        trust_basis_points: 0,
                        coalition_member: false,
                        capacity: 0,
                    },
                ),
            ]),
            civic_cell_open: false,
            mira_met: false,
            registry_dialogue_resolved: false,
            knowledge_gate_learning_sequence: None,
            voluntary_contracts: BTreeMap::from([
                (
                    ActOneContractId::NightLoopPass,
                    VoluntaryContractState::Unseen,
                ),
                (
                    ActOneContractId::MutualAppealCompact,
                    VoluntaryContractState::Unseen,
                ),
            ]),
            branch: None,
            unlock: None,
            post_act_one_entered: false,
            phase_three_scope_resolved: false,
            phase_three_resolution: None,
            phase_three_relief_capacity: 0,
            phase_three_collective_action_window: 0,
            phase_three_exception_ticks: 0,
            act_two_entered: false,
            act_two_alignment: None,
            act_two_review: None,
            act_two_knowledge_receipt: None,
            act_two_institutional_choice: None,
            act_two_appeal_scope: 0,
            act_two_voluntary_exit_guarantee: false,
            act_two_emergency_authority_ticks: 0,
            act_two_handoff_disposition: None,
            act_two_handoff_mechanism: None,
            act_two_service_continuity: None,
            act_two_provider_exit_exercised: false,
            act_two_hearing_remedy: None,
            act_two_aftermath_service: None,
            act_two_recovery_state: None,
            act_two_implementation_operation: None,
            act_two_implementation_artifact: None,
            act_two_counterparty_capacity: 1,
            act_two_counterparty_response: None,
            act_two_counterparty_artifact: None,
            act_two_counterparty_refusal_or_exit_observed: false,
            act_two_harbor_coordination_capacity: 1,
            act_two_downstream_operation: None,
            act_two_downstream_artifact: None,
            act_two_downstream_refusal_or_reroute_observed: false,
            act_two_civic_consequence_operation: None,
            act_two_civic_consequence_artifact: None,
            act_two_civic_nonfulfillment_or_nonservice_observed: false,
            act_two_labor_settlement_operation: None,
            act_two_labor_settlement_artifact: None,
            act_two_labor_duty_completed: false,
            act_two_unresolved_load_observed: false,
            act_two_public_resource_operation: None,
            act_two_public_resource_artifact: None,
            act_two_public_resource_allocation_completed: false,
            act_two_public_accountability_observed: false,
            act_two_civic_docket_operation: None,
            act_two_civic_docket_artifact: None,
            act_two_civic_docket_review_admitted: false,
            act_two_civic_docket_accountability_recorded: false,
            act_two_public_notice_operation: None,
            act_two_public_notice_artifact: None,
            act_two_public_review_notice_published: false,
            act_two_public_accountability_index_published: false,
            act_two_public_visibility_recorded: false,
            act_two_civic_watch_operation: None,
            act_two_civic_watch_artifact: None,
            act_two_review_watch_completed: false,
            act_two_accountability_watch_completed: false,
            act_two_civic_readership_visible: false,
            act_two_public_annotation_operation: None,
            act_two_public_annotation_artifact: None,
            act_two_review_annotation_completed: false,
            act_two_accountability_annotation_completed: false,
            act_two_cross_tendency_public_discourse_visible: false,
            act_two_public_reasoning_operation: None,
            act_two_public_reasoning_artifact: None,
            act_two_review_contestability_acknowledged: false,
            act_two_accountability_dissent_registered: false,
            act_two_public_reasoning_visible: false,
            act_two_public_answerability_operation: None,
            act_two_public_answerability_artifact: None,
            act_two_review_answerability_replied: false,
            act_two_dissent_civic_memory_recorded: false,
            act_two_public_answerability_visible: false,
            act_two_civic_synthesis_operation: None,
            act_two_civic_synthesis_artifact: None,
            act_two_review_answerability_synthesized: false,
            act_two_dissent_context_taught: false,
            act_two_public_civic_synthesis_visible: false,
            last_event_sequence: 0,
            events: Vec::new(),
        }
    }

    pub const fn contract_state(&self) -> ContractState {
        self.contract_state
    }

    pub const fn evidence_state(&self) -> EvidenceState {
        self.evidence_state
    }

    pub const fn civic_cell_open(&self) -> bool {
        self.civic_cell_open
    }

    pub const fn last_event_sequence(&self) -> u64 {
        self.last_event_sequence
    }

    pub fn events(&self) -> &[CampaignEvent] {
        &self.events
    }

    pub fn faction(&self, faction: FactionId) -> FactionStanding {
        self.factions
            .get(&faction)
            .copied()
            .expect("starter campaign contains every stable faction")
    }

    pub const fn mira_met(&self) -> bool {
        self.mira_met
    }

    pub const fn registry_dialogue_resolved(&self) -> bool {
        self.registry_dialogue_resolved
    }

    pub const fn knowledge_gate_learning_sequence(&self) -> Option<u64> {
        self.knowledge_gate_learning_sequence
    }

    pub fn voluntary_contract_state(&self, contract: ActOneContractId) -> VoluntaryContractState {
        self.voluntary_contracts
            .get(&contract)
            .copied()
            .expect("starter campaign contains every stable voluntary contract")
    }

    pub const fn branch(&self) -> Option<ActOneBranchId> {
        self.branch
    }

    pub const fn unlock(&self) -> Option<ArcUnlock> {
        self.unlock
    }

    pub const fn post_act_one_entered(&self) -> bool {
        self.post_act_one_entered
    }

    pub const fn phase_three_scope_resolved(&self) -> bool {
        self.phase_three_scope_resolved
    }

    pub const fn phase_three_resolution(&self) -> Option<PhaseThreeResolutionId> {
        self.phase_three_resolution
    }

    pub const fn phase_three_relief_capacity(&self) -> u8 {
        self.phase_three_relief_capacity
    }

    pub const fn phase_three_collective_action_window(&self) -> u8 {
        self.phase_three_collective_action_window
    }

    pub const fn phase_three_exception_ticks(&self) -> u8 {
        self.phase_three_exception_ticks
    }

    pub const fn act_two_entered(&self) -> bool {
        self.act_two_entered
    }

    pub const fn act_two_alignment(&self) -> Option<ActTwoAlignmentId> {
        self.act_two_alignment
    }

    pub const fn act_two_review(&self) -> Option<ActTwoReviewChoiceId> {
        self.act_two_review
    }

    pub const fn act_two_knowledge_receipt(&self) -> Option<CampaignKnowledgeReceipt> {
        self.act_two_knowledge_receipt
    }

    pub const fn act_two_institutional_choice(&self) -> Option<ActTwoInstitutionalChoiceId> {
        self.act_two_institutional_choice
    }

    pub const fn act_two_appeal_scope(&self) -> u8 {
        self.act_two_appeal_scope
    }

    pub const fn act_two_voluntary_exit_guarantee(&self) -> bool {
        self.act_two_voluntary_exit_guarantee
    }

    pub const fn act_two_emergency_authority_ticks(&self) -> u8 {
        self.act_two_emergency_authority_ticks
    }

    pub const fn act_two_handoff_disposition(&self) -> Option<ActTwoHandoffDispositionId> {
        self.act_two_handoff_disposition
    }

    pub const fn act_two_handoff_mechanism(&self) -> Option<ActTwoHandoffMechanismId> {
        self.act_two_handoff_mechanism
    }

    pub const fn act_two_service_continuity(&self) -> Option<ActTwoServiceContinuityId> {
        self.act_two_service_continuity
    }

    pub const fn act_two_provider_exit_exercised(&self) -> bool {
        self.act_two_provider_exit_exercised
    }

    pub const fn act_two_hearing_remedy(&self) -> Option<ActTwoHearingRemedyId> {
        self.act_two_hearing_remedy
    }

    pub const fn act_two_aftermath_service(&self) -> Option<ActTwoAftermathServiceId> {
        self.act_two_aftermath_service
    }

    pub const fn act_two_recovery_state(&self) -> Option<ActTwoRecoveryStateId> {
        self.act_two_recovery_state
    }

    pub const fn act_two_implementation_operation(
        &self,
    ) -> Option<ActTwoImplementationOperationId> {
        self.act_two_implementation_operation
    }

    pub const fn act_two_implementation_artifact(&self) -> Option<ActTwoImplementationArtifactId> {
        self.act_two_implementation_artifact
    }

    pub const fn act_two_counterparty_capacity(&self) -> u8 {
        self.act_two_counterparty_capacity
    }

    pub const fn act_two_counterparty_response(&self) -> Option<ActTwoCounterpartyResponseId> {
        self.act_two_counterparty_response
    }

    pub const fn act_two_counterparty_artifact(&self) -> Option<ActTwoCounterpartyArtifactId> {
        self.act_two_counterparty_artifact
    }

    pub const fn act_two_counterparty_refusal_or_exit_observed(&self) -> bool {
        self.act_two_counterparty_refusal_or_exit_observed
    }

    pub const fn act_two_harbor_coordination_capacity(&self) -> u8 {
        self.act_two_harbor_coordination_capacity
    }

    pub const fn act_two_downstream_operation(&self) -> Option<ActTwoDownstreamOperationId> {
        self.act_two_downstream_operation
    }

    pub const fn act_two_downstream_artifact(&self) -> Option<ActTwoDownstreamArtifactId> {
        self.act_two_downstream_artifact
    }

    pub const fn act_two_downstream_refusal_or_reroute_observed(&self) -> bool {
        self.act_two_downstream_refusal_or_reroute_observed
    }

    pub const fn act_two_civic_consequence_operation(
        &self,
    ) -> Option<ActTwoCivicConsequenceOperationId> {
        self.act_two_civic_consequence_operation
    }

    pub const fn act_two_civic_consequence_artifact(
        &self,
    ) -> Option<ActTwoCivicConsequenceArtifactId> {
        self.act_two_civic_consequence_artifact
    }

    pub const fn act_two_civic_nonfulfillment_or_nonservice_observed(&self) -> bool {
        self.act_two_civic_nonfulfillment_or_nonservice_observed
    }

    pub const fn act_two_labor_settlement_operation(
        &self,
    ) -> Option<ActTwoLaborSettlementOperationId> {
        self.act_two_labor_settlement_operation
    }

    pub const fn act_two_labor_settlement_artifact(
        &self,
    ) -> Option<ActTwoLaborSettlementArtifactId> {
        self.act_two_labor_settlement_artifact
    }

    pub const fn act_two_labor_duty_completed(&self) -> bool {
        self.act_two_labor_duty_completed
    }

    pub const fn act_two_unresolved_load_observed(&self) -> bool {
        self.act_two_unresolved_load_observed
    }

    pub const fn act_two_public_resource_operation(
        &self,
    ) -> Option<ActTwoPublicResourceOperationId> {
        self.act_two_public_resource_operation
    }

    pub const fn act_two_public_resource_artifact(&self) -> Option<ActTwoPublicResourceArtifactId> {
        self.act_two_public_resource_artifact
    }

    pub const fn act_two_public_resource_allocation_completed(&self) -> bool {
        self.act_two_public_resource_allocation_completed
    }

    pub const fn act_two_public_accountability_observed(&self) -> bool {
        self.act_two_public_accountability_observed
    }

    pub const fn act_two_civic_docket_operation(&self) -> Option<ActTwoCivicDocketOperationId> {
        self.act_two_civic_docket_operation
    }

    pub const fn act_two_civic_docket_artifact(&self) -> Option<ActTwoCivicDocketArtifactId> {
        self.act_two_civic_docket_artifact
    }

    pub const fn act_two_civic_docket_review_admitted(&self) -> bool {
        self.act_two_civic_docket_review_admitted
    }

    pub const fn act_two_civic_docket_accountability_recorded(&self) -> bool {
        self.act_two_civic_docket_accountability_recorded
    }

    pub const fn act_two_public_notice_operation(&self) -> Option<ActTwoPublicNoticeOperationId> {
        self.act_two_public_notice_operation
    }

    pub const fn act_two_public_notice_artifact(&self) -> Option<ActTwoPublicNoticeArtifactId> {
        self.act_two_public_notice_artifact
    }

    pub const fn act_two_public_review_notice_published(&self) -> bool {
        self.act_two_public_review_notice_published
    }

    pub const fn act_two_public_accountability_index_published(&self) -> bool {
        self.act_two_public_accountability_index_published
    }

    pub const fn act_two_public_visibility_recorded(&self) -> bool {
        self.act_two_public_visibility_recorded
    }

    pub const fn act_two_civic_watch_operation(&self) -> Option<ActTwoCivicWatchOperationId> {
        self.act_two_civic_watch_operation
    }

    pub const fn act_two_civic_watch_artifact(&self) -> Option<ActTwoCivicWatchArtifactId> {
        self.act_two_civic_watch_artifact
    }

    pub const fn act_two_review_watch_completed(&self) -> bool {
        self.act_two_review_watch_completed
    }

    pub const fn act_two_accountability_watch_completed(&self) -> bool {
        self.act_two_accountability_watch_completed
    }

    pub const fn act_two_civic_readership_visible(&self) -> bool {
        self.act_two_civic_readership_visible
    }

    pub const fn act_two_public_annotation_operation(
        &self,
    ) -> Option<ActTwoPublicAnnotationOperationId> {
        self.act_two_public_annotation_operation
    }

    pub const fn act_two_public_annotation_artifact(
        &self,
    ) -> Option<ActTwoPublicAnnotationArtifactId> {
        self.act_two_public_annotation_artifact
    }

    pub const fn act_two_review_annotation_completed(&self) -> bool {
        self.act_two_review_annotation_completed
    }

    pub const fn act_two_accountability_annotation_completed(&self) -> bool {
        self.act_two_accountability_annotation_completed
    }

    pub const fn act_two_cross_tendency_public_discourse_visible(&self) -> bool {
        self.act_two_cross_tendency_public_discourse_visible
    }

    pub const fn act_two_public_reasoning_operation(
        &self,
    ) -> Option<ActTwoPublicReasoningOperationId> {
        self.act_two_public_reasoning_operation
    }

    pub const fn act_two_public_reasoning_artifact(
        &self,
    ) -> Option<ActTwoPublicReasoningArtifactId> {
        self.act_two_public_reasoning_artifact
    }

    pub const fn act_two_review_contestability_acknowledged(&self) -> bool {
        self.act_two_review_contestability_acknowledged
    }

    pub const fn act_two_accountability_dissent_registered(&self) -> bool {
        self.act_two_accountability_dissent_registered
    }

    pub const fn act_two_public_reasoning_visible(&self) -> bool {
        self.act_two_public_reasoning_visible
    }

    pub const fn act_two_public_answerability_operation(
        &self,
    ) -> Option<ActTwoPublicAnswerabilityOperationId> {
        self.act_two_public_answerability_operation
    }

    pub const fn act_two_public_answerability_artifact(
        &self,
    ) -> Option<ActTwoPublicAnswerabilityArtifactId> {
        self.act_two_public_answerability_artifact
    }

    pub const fn act_two_review_answerability_replied(&self) -> bool {
        self.act_two_review_answerability_replied
    }

    pub const fn act_two_dissent_civic_memory_recorded(&self) -> bool {
        self.act_two_dissent_civic_memory_recorded
    }

    pub const fn act_two_public_answerability_visible(&self) -> bool {
        self.act_two_public_answerability_visible
    }

    pub const fn act_two_civic_synthesis_operation(
        &self,
    ) -> Option<ActTwoCivicSynthesisOperationId> {
        self.act_two_civic_synthesis_operation
    }

    pub const fn act_two_civic_synthesis_artifact(&self) -> Option<ActTwoCivicSynthesisArtifactId> {
        self.act_two_civic_synthesis_artifact
    }

    pub const fn act_two_review_answerability_synthesized(&self) -> bool {
        self.act_two_review_answerability_synthesized
    }

    pub const fn act_two_dissent_context_taught(&self) -> bool {
        self.act_two_dissent_context_taught
    }

    pub const fn act_two_public_civic_synthesis_visible(&self) -> bool {
        self.act_two_public_civic_synthesis_visible
    }

    fn phase13_authority_input(&self) -> Result<ActTwoPhase13AuthorityInput, CampaignError> {
        Ok(ActTwoPhase13AuthorityInput {
            institutional_choice: self.act_two_institutional_choice.ok_or(
                CampaignError::State(
                    "Breakwater public-resource consequence requires the authoritative Phase-6 institutional choice",
                ),
            )?,
            handoff_disposition: self.act_two_handoff_disposition.ok_or(CampaignError::State(
                "Breakwater public-resource consequence requires the authoritative Phase-7 disposition",
            ))?,
            handoff_mechanism: self.act_two_handoff_mechanism.ok_or(CampaignError::State(
                "Breakwater public-resource consequence requires the authoritative Phase-7 mechanism",
            ))?,
            historical_service_state: self.act_two_service_continuity.ok_or(
                CampaignError::State(
                    "Breakwater public-resource consequence requires the authoritative historical Phase-7 service state",
                ),
            )?,
            hearing_remedy: self.act_two_hearing_remedy.ok_or(CampaignError::State(
                "Breakwater public-resource consequence requires the authoritative Phase-8 hearing remedy",
            ))?,
            aftermath_service_state: self.act_two_aftermath_service.ok_or(
                CampaignError::State(
                    "Breakwater public-resource consequence requires the authoritative Phase-8 aftermath service",
                ),
            )?,
            recovery_state: self.act_two_recovery_state.ok_or(CampaignError::State(
                "Breakwater public-resource consequence requires the authoritative Phase-8 recovery state",
            ))?,
            implementation_operation: self.act_two_implementation_operation.ok_or(
                CampaignError::State(
                    "Breakwater public-resource consequence requires the authoritative Phase-9 operation",
                ),
            )?,
            implementation_artifact: self.act_two_implementation_artifact.ok_or(
                CampaignError::State(
                    "Breakwater public-resource consequence requires the authoritative Phase-9 artifact",
                ),
            )?,
            counterparty_response: self.act_two_counterparty_response.ok_or(
                CampaignError::State(
                    "Breakwater public-resource consequence requires the authoritative Phase-10 response",
                ),
            )?,
            counterparty_artifact: self.act_two_counterparty_artifact.ok_or(
                CampaignError::State(
                    "Breakwater public-resource consequence requires the authoritative Phase-10 artifact",
                ),
            )?,
            downstream_operation: self.act_two_downstream_operation.ok_or(CampaignError::State(
                "Breakwater public-resource consequence requires the authoritative Phase-11 operation",
            ))?,
            downstream_artifact: self.act_two_downstream_artifact.ok_or(CampaignError::State(
                "Breakwater public-resource consequence requires the authoritative Phase-11 artifact",
            ))?,
            civic_operation: self.act_two_civic_consequence_operation.ok_or(
                CampaignError::State(
                    "Breakwater public-resource consequence requires the authoritative Phase-12 operation",
                ),
            )?,
            civic_artifact: self.act_two_civic_consequence_artifact.ok_or(
                CampaignError::State(
                    "Breakwater public-resource consequence requires the authoritative Phase-12 artifact",
                ),
            )?,
            labor_operation: self.act_two_labor_settlement_operation.ok_or(
                CampaignError::State(
                    "Breakwater public-resource consequence is unreachable before act2.relay-labor-settlement-complete",
                ),
            )?,
            labor_artifact: self.act_two_labor_settlement_artifact.ok_or(CampaignError::State(
                "Breakwater public-resource consequence requires the authoritative Phase-13 labor artifact",
            ))?,
            labor_duty_completed: self.act_two_labor_duty_completed,
            unresolved_load_observed: self.act_two_unresolved_load_observed,
            receipt: self.act_two_knowledge_receipt.ok_or(CampaignError::LearningReceipt(
                "Breakwater public-resource consequence requires the canonical institutional reasoning receipt",
            ))?,
        })
    }

    fn phase20_authority_input(&self) -> Result<ActTwoPhase20AuthorityInput, CampaignError> {
        Ok(ActTwoPhase20AuthorityInput {
            phase19: self.phase19_authority_input()?,
            answerability_operation: self.act_two_public_answerability_operation.ok_or(
                CampaignError::State(
                    "Breakwater civic synthesis is unreachable before act2.relay-public-answerability-complete",
                ),
            )?,
            answerability_artifact: self.act_two_public_answerability_artifact.ok_or(
                CampaignError::State(
                    "Breakwater civic synthesis requires the authoritative Phase-20 Harbor public-answerability artifact",
                ),
            )?,
            review_answerability_replied: self.act_two_review_answerability_replied,
            dissent_civic_memory_recorded: self.act_two_dissent_civic_memory_recorded,
            public_answerability_visible: self.act_two_public_answerability_visible,
        })
    }

    fn phase19_authority_input(&self) -> Result<ActTwoPhase19AuthorityInput, CampaignError> {
        Ok(ActTwoPhase19AuthorityInput {
            phase18: self.phase18_authority_input()?,
            reasoning_operation: self.act_two_public_reasoning_operation.ok_or(
                CampaignError::State(
                    "Harbor public answerability is unreachable before act2.relay-public-reasoning-acknowledgment-complete",
                ),
            )?,
            reasoning_artifact: self.act_two_public_reasoning_artifact.ok_or(
                CampaignError::State(
                    "Harbor public answerability requires the authoritative Phase-19 Tidegate public-reasoning artifact",
                ),
            )?,
            review_contestability_acknowledged: self.act_two_review_contestability_acknowledged,
            accountability_dissent_registered: self.act_two_accountability_dissent_registered,
            public_reasoning_visible: self.act_two_public_reasoning_visible,
        })
    }

    fn phase18_authority_input(&self) -> Result<ActTwoPhase18AuthorityInput, CampaignError> {
        Ok(ActTwoPhase18AuthorityInput {
            phase17: self.phase17_authority_input()?,
            annotation_operation: self.act_two_public_annotation_operation.ok_or(
                CampaignError::State(
                    "Tidegate public reasoning is unreachable before act2.relay-cross-tendency-annotation-complete",
                ),
            )?,
            annotation_artifact: self.act_two_public_annotation_artifact.ok_or(
                CampaignError::State(
                    "Tidegate public reasoning requires the authoritative Phase-18 Charter public-annotation artifact",
                ),
            )?,
            review_annotation_completed: self.act_two_review_annotation_completed,
            accountability_annotation_completed: self.act_two_accountability_annotation_completed,
            cross_tendency_public_discourse_visible: self
                .act_two_cross_tendency_public_discourse_visible,
        })
    }

    fn phase17_authority_input(&self) -> Result<ActTwoPhase17AuthorityInput, CampaignError> {
        Ok(ActTwoPhase17AuthorityInput {
            phase16: self.phase16_authority_input()?,
            civic_watch_operation: self.act_two_civic_watch_operation.ok_or(
                CampaignError::State(
                    "Charter public annotation is unreachable before act2.relay-civic-watch-complete",
                ),
            )?,
            civic_watch_artifact: self.act_two_civic_watch_artifact.ok_or(
                CampaignError::State(
                    "Charter public annotation requires the authoritative Phase-17 civic-watch artifact",
                ),
            )?,
            review_watch_completed: self.act_two_review_watch_completed,
            accountability_watch_completed: self.act_two_accountability_watch_completed,
            civic_readership_visible: self.act_two_civic_readership_visible,
        })
    }

    fn phase16_authority_input(&self) -> Result<ActTwoPhase16AuthorityInput, CampaignError> {
        Ok(ActTwoPhase16AuthorityInput {
            phase15: self.phase15_authority_input()?,
            public_notice_operation: self.act_two_public_notice_operation.ok_or(
                CampaignError::State(
                    "Harbor civic watch is unreachable before act2.relay-public-notice-complete",
                ),
            )?,
            public_notice_artifact: self.act_two_public_notice_artifact.ok_or(
                CampaignError::State(
                    "Harbor civic watch requires the authoritative Phase-16 public-notice artifact",
                ),
            )?,
            review_notice_published: self.act_two_public_review_notice_published,
            accountability_index_published: self.act_two_public_accountability_index_published,
            public_visibility_recorded: self.act_two_public_visibility_recorded,
        })
    }

    fn phase15_authority_input(&self) -> Result<ActTwoPhase15AuthorityInput, CampaignError> {
        Ok(ActTwoPhase15AuthorityInput {
            phase14: self.phase14_authority_input()?,
            docket_operation: self.act_two_civic_docket_operation.ok_or(CampaignError::State(
                "Public Key Lab publication is unreachable before act2.relay-civic-docket-complete",
            ))?,
            docket_artifact: self.act_two_civic_docket_artifact.ok_or(CampaignError::State(
                "Public Key Lab publication requires the authoritative Phase-15 civic-docket artifact",
            ))?,
            docket_review_admitted: self.act_two_civic_docket_review_admitted,
            docket_accountability_recorded: self.act_two_civic_docket_accountability_recorded,
        })
    }

    fn phase14_authority_input(&self) -> Result<ActTwoPhase14AuthorityInput, CampaignError> {
        Ok(ActTwoPhase14AuthorityInput {
            phase13: self.phase13_authority_input()?,
            public_operation: self.act_two_public_resource_operation.ok_or(
                CampaignError::State(
                    "Registry civic docket is unreachable before act2.relay-public-resource-complete",
                ),
            )?,
            public_artifact: self.act_two_public_resource_artifact.ok_or(CampaignError::State(
                "Registry civic docket requires the authoritative Phase-14 public-resource artifact",
            ))?,
            public_allocation_completed: self.act_two_public_resource_allocation_completed,
            public_accountability_observed: self.act_two_public_accountability_observed,
        })
    }

    pub fn branch_contract_state(&self) -> Option<VoluntaryContractState> {
        self.branch
            .map(|branch| self.voluntary_contract_state(branch_definition(branch).contract))
    }

    pub fn current_objective(&self) -> CampaignObjectiveId {
        if self.contract_state == ContractState::Unseen {
            return CampaignObjectiveId::ReachRegistry;
        }
        if self.contract_state == ContractState::Inspected {
            return CampaignObjectiveId::SignContract;
        }
        if self.contract_state == ContractState::SignedUnderConstraint {
            return CampaignObjectiveId::ChallengeConsentInference;
        }
        if self.evidence_state == EvidenceState::HeldUnverified {
            return CampaignObjectiveId::VerifyExceptionNotice;
        }
        if self.evidence_state == EvidenceState::Verified && !self.civic_cell_open {
            return CampaignObjectiveId::PresentEvidenceToCell;
        }
        if self.evidence_state != EvidenceState::Presented || !self.civic_cell_open {
            return CampaignObjectiveId::InspectContract;
        }
        if self.branch.is_some() {
            if !self.post_act_one_entered {
                // Preserve the exact qualified Phase-2 end-state until the
                // player explicitly enters the Tidegate segment.
                return CampaignObjectiveId::ActOneComplete;
            }
            if !self.phase_three_scope_resolved {
                return CampaignObjectiveId::ChallengeEmergencyScope;
            }
            if self.phase_three_resolution.is_none() {
                return CampaignObjectiveId::ResolveTidegateBargain;
            }
            if !self.act_two_entered {
                // Preserve the exact qualified Phase-3 end-state until the
                // player explicitly enters the Breakwater consequence segment.
                return CampaignObjectiveId::TidegateDisputeComplete;
            }
            if self.act_two_review.is_none() {
                return CampaignObjectiveId::ResolveBreakwaterReview;
            }
            if self.act_two_civic_synthesis_operation.is_some() {
                return CampaignObjectiveId::RelayCivicSynthesisComplete;
            }
            if self.act_two_public_answerability_operation.is_some() {
                return CampaignObjectiveId::RelayPublicAnswerabilityComplete;
            }
            if self.act_two_public_reasoning_operation.is_some() {
                return CampaignObjectiveId::RelayPublicReasoningAcknowledgmentComplete;
            }
            if self.act_two_public_annotation_operation.is_some() {
                return CampaignObjectiveId::RelayCrossTendencyAnnotationComplete;
            }
            if self.act_two_civic_watch_operation.is_some() {
                return CampaignObjectiveId::RelayCivicWatchComplete;
            }
            if self.act_two_public_notice_operation.is_some() {
                return CampaignObjectiveId::RelayPublicNoticeComplete;
            }
            if self.act_two_civic_docket_operation.is_some() {
                return CampaignObjectiveId::RelayCivicDocketComplete;
            }
            if self.act_two_public_resource_operation.is_some() {
                return CampaignObjectiveId::RelayPublicResourceComplete;
            }
            if self.act_two_labor_settlement_operation.is_some() {
                return CampaignObjectiveId::RelayLaborSettlementComplete;
            }
            if self.act_two_civic_consequence_operation.is_some() {
                return CampaignObjectiveId::RelayCivicSettlementComplete;
            }
            if self.act_two_downstream_operation.is_some() {
                return CampaignObjectiveId::RelayDownstreamObligationComplete;
            }
            if self.act_two_counterparty_response.is_some() {
                return CampaignObjectiveId::RelayCounterpartyRelianceComplete;
            }
            if self.act_two_implementation_operation.is_some() {
                return CampaignObjectiveId::RelayImplementationComplete;
            }
            if self.act_two_hearing_remedy.is_some() {
                return CampaignObjectiveId::RelayAccountabilityComplete;
            }
            if self.act_two_handoff_disposition.is_some() {
                return CampaignObjectiveId::CredentialHandoffComplete;
            }
            if self.act_two_institutional_choice.is_some() {
                return CampaignObjectiveId::InstitutionalBranchComplete;
            }
            if self.act_two_knowledge_receipt.is_some() {
                return CampaignObjectiveId::LaterActTwoBranchReady;
            }
            return CampaignObjectiveId::BreakwaterReviewComplete;
        }
        if !self.mira_met {
            // Preserve the qualified Phase-1 end-state label until the player
            // actually enters the second segment by meeting Mira Voss.
            return CampaignObjectiveId::FirstContestComplete;
        }
        if !self.registry_dialogue_resolved {
            return CampaignObjectiveId::ChallengeRegistryScope;
        }
        if self.knowledge_gate_learning_sequence.is_none() {
            return CampaignObjectiveId::CompleteKnowledgeCircuit;
        }
        if !self
            .voluntary_contracts
            .values()
            .copied()
            .any(VoluntaryContractState::decided)
        {
            return CampaignObjectiveId::DecideCounterContract;
        }
        CampaignObjectiveId::CommitBranch
    }

    pub fn summary(&self) -> String {
        let branch = self.branch.map(ActOneBranchId::key).unwrap_or("none");
        let unlock = self.unlock.map(ArcUnlock::key).unwrap_or("none");
        let next = match self.current_objective() {
            CampaignObjectiveId::FirstContestComplete => " | next=talk npc.mira-voss at 40,4",
            CampaignObjectiveId::ActOneComplete => " | next=talk npc.rafi-soren at 32,11",
            CampaignObjectiveId::TidegateDisputeComplete => " | next=talk npc.mara-keene at 24,14",
            CampaignObjectiveId::ResolveBreakwaterReview => " | next=mandate breakwater audit|exit",
            CampaignObjectiveId::BreakwaterReviewComplete => {
                " | next=complete quest institutional at Public Key Lab; later Act-II branch requires its canonical receipt"
            }
            CampaignObjectiveId::LaterActTwoBranchReady => {
                " | next=talk npc.mira-voss at 40,4 then institution registry appeal|exit; institutional receipt prerequisite=ready"
            }
            CampaignObjectiveId::InstitutionalBranchComplete => "",
            CampaignObjectiveId::CredentialHandoffComplete => {
                " | next=talk npc.mara-keene at 24,14 then hearing reviewed|recovery"
            }
            CampaignObjectiveId::RelayAccountabilityComplete => match self.act_two_aftermath_service {
                Some(ActTwoAftermathServiceId::ReviewedContinuity)
                | Some(ActTwoAftermathServiceId::ReenteredFreshTerms) => {
                    " | next=talk npc.imani-cross at 18,10 then relay fulfill"
                }
                Some(ActTwoAftermathServiceId::PausedWithRecovery)
                | Some(ActTwoAftermathServiceId::ClosedWithRecovery)
                | Some(ActTwoAftermathServiceId::DurableClosure) => {
                    " | next=talk npc.mira-voss at 40,4 then relay recover"
                }
                Some(ActTwoAftermathServiceId::AuthorizedReciprocalService) => {
                    " | next=relay fulfill at Imani 18,10 or relay recover at Mira 40,4"
                }
                None => "",
            },
            CampaignObjectiveId::RelayImplementationComplete => {
                " | next=talk npc.sable-quine at 28,10 then counterparty rely|decline as available"
            }
            CampaignObjectiveId::RelayCounterpartyRelianceComplete => {
                " | next=talk npc.imani-cross at 18,10 then harbor coordinate|reroute as available"
            }
            CampaignObjectiveId::RelayDownstreamObligationComplete => {
                " | next=talk npc.nia-calder at 32,11 then interop route|record as available"
            }
            CampaignObjectiveId::RelayCivicSettlementComplete => {
                " | next=talk npc.tamsin-vale at 32,11 then labor staff|record as available"
            }
            CampaignObjectiveId::RelayLaborSettlementComplete => {
                " | next=talk npc.mara-keene at 24,14 then public allocate|record as available"
            }
            CampaignObjectiveId::RelayPublicResourceComplete => {
                " | next=talk npc.mira-voss at 40,4 then docket admit|record as available"
            }
            CampaignObjectiveId::RelayCivicDocketComplete => {
                " | next=talk npc.jun-park at 36,16 then notice review|index as available"
            }
            CampaignObjectiveId::RelayPublicNoticeComplete => {
                " | next=talk npc.imani-cross at 18,10 then watch review|index as available"
            }
            CampaignObjectiveId::RelayCivicWatchComplete => {
                " | next=talk npc.sable-quine at 28,10 then annotate review|index as available"
            }
            CampaignObjectiveId::RelayCrossTendencyAnnotationComplete => {
                " | next=talk npc.rafi-soren at 32,11 then acknowledge review|dissent as available"
            }
            CampaignObjectiveId::RelayPublicReasoningAcknowledgmentComplete => {
                " | next=talk npc.imani-cross at 18,10 then answerability review|dissent as available"
            }
            CampaignObjectiveId::RelayPublicAnswerabilityComplete => {
                " | next=talk npc.mara-keene at 24,14 then synthesize review|dissent as available"
            }
            CampaignObjectiveId::RelayCivicSynthesisComplete => "",
            _ => "",
        };
        let phase_three = self
            .phase_three_resolution
            .map(PhaseThreeResolutionId::key)
            .unwrap_or("none");
        let breakwater = self
            .act_two_review
            .map(ActTwoReviewChoiceId::key)
            .unwrap_or("none");
        let institutional_receipt = self
            .act_two_knowledge_receipt
            .map(|receipt| receipt.id.key())
            .unwrap_or("none");
        let phase_six = self
            .act_two_institutional_choice
            .map(|choice| {
                format!(
                    " institutional-branch={} appeal-scope={} exit-guarantee={} emergency-authority-ticks={}",
                    choice.key(),
                    self.act_two_appeal_scope,
                    self.act_two_voluntary_exit_guarantee,
                    self.act_two_emergency_authority_ticks,
                )
            })
            .unwrap_or_default();
        let phase_seven = match (
            self.act_two_handoff_disposition,
            self.act_two_handoff_mechanism,
            self.act_two_service_continuity,
        ) {
            (Some(disposition), Some(mechanism), Some(service)) => format!(
                " handoff-case={} handoff-disposition={} handoff-mechanism={} service-state={} provider-exit-exercised={}",
                ACT_TWO_CREDENTIAL_HANDOFF_CASE_ID,
                disposition.key(),
                mechanism.key(),
                service.key(),
                self.act_two_provider_exit_exercised,
            ),
            _ => String::new(),
        };
        let phase_eight = match (
            self.act_two_hearing_remedy,
            self.act_two_aftermath_service,
            self.act_two_recovery_state,
        ) {
            (Some(remedy), Some(service), Some(recovery)) => format!(
                " accountability-hearing={} hearing-remedy={} aftermath-service={} recovery-state={}",
                ACT_TWO_ACCOUNTABILITY_HEARING_ID,
                remedy.key(),
                service.key(),
                recovery.key(),
            ),
            _ => String::new(),
        };
        let phase_nine = match (
            self.act_two_implementation_operation,
            self.act_two_implementation_artifact,
        ) {
            (Some(operation), Some(artifact)) => format!(
                " implementation-day={} implementation-operation={} implementation-artifact={}",
                ACT_TWO_IMPLEMENTATION_DAY_CASE_ID,
                operation.key(),
                artifact.key(),
            ),
            _ => String::new(),
        };
        let phase_ten = match (
            self.act_two_counterparty_response,
            self.act_two_counterparty_artifact,
        ) {
            (Some(response), Some(artifact)) => format!(
                " counterparty-case={} counterparty-response={} counterparty-artifact={} counterparty-capacity={} counterparty-refusal-or-exit-observed={}",
                ACT_TWO_COUNTERPARTY_RELIANCE_CASE_ID,
                response.key(),
                artifact.key(),
                self.act_two_counterparty_capacity,
                self.act_two_counterparty_refusal_or_exit_observed,
            ),
            _ => String::new(),
        };
        let phase_eleven = match (
            self.act_two_downstream_operation,
            self.act_two_downstream_artifact,
        ) {
            (Some(operation), Some(artifact)) => format!(
                " downstream-case={} downstream-operation={} downstream-artifact={} harbor-coordination-capacity={} downstream-refusal-or-reroute-observed={}",
                ACT_TWO_DOWNSTREAM_OBLIGATION_CASE_ID,
                operation.key(),
                artifact.key(),
                self.act_two_harbor_coordination_capacity,
                self.act_two_downstream_refusal_or_reroute_observed,
            ),
            _ => String::new(),
        };
        let phase_twelve = match (
            self.act_two_civic_consequence_operation,
            self.act_two_civic_consequence_artifact,
        ) {
            (Some(operation), Some(artifact)) => format!(
                " civic-settlement-case={} civic-settlement-operation={} civic-settlement-artifact={} meshwright-capacity={} civic-nonfulfillment-or-nonservice-observed={}",
                ACT_TWO_CIVIC_CONSEQUENCE_CASE_ID,
                operation.key(),
                artifact.key(),
                self.faction(FactionId::Meshwrights).capacity,
                self.act_two_civic_nonfulfillment_or_nonservice_observed,
            ),
            _ => String::new(),
        };
        let phase_thirteen = match (
            self.act_two_labor_settlement_operation,
            self.act_two_labor_settlement_artifact,
        ) {
            (Some(operation), Some(artifact)) => format!(
                " labor-settlement-case={} labor-operation={} labor-artifact={} relief-capacity={} labor-duty-completed={} unresolved-load-observed={}",
                ACT_TWO_LABOR_SETTLEMENT_CASE_ID,
                operation.key(),
                artifact.key(),
                self.phase_three_relief_capacity,
                self.act_two_labor_duty_completed,
                self.act_two_unresolved_load_observed,
            ),
            _ => String::new(),
        };
        let phase_fourteen = match (
            self.act_two_public_resource_operation,
            self.act_two_public_resource_artifact,
        ) {
            (Some(operation), Some(artifact)) => format!(
                " public-resource-case={} public-resource-operation={} public-resource-artifact={} review-bench-capacity={} public-allocation-completed={} public-accountability-observed={}",
                ACT_TWO_PUBLIC_RESOURCE_CASE_ID,
                operation.key(),
                artifact.key(),
                self.faction(FactionId::ReviewBench).capacity,
                self.act_two_public_resource_allocation_completed,
                self.act_two_public_accountability_observed,
            ),
            _ => String::new(),
        };
        let phase_fifteen = match (
            self.act_two_civic_docket_operation,
            self.act_two_civic_docket_artifact,
        ) {
            (Some(operation), Some(artifact)) => format!(
                " civic-docket-case={} civic-docket-operation={} civic-docket-artifact={} civic-docket-review-admitted={} civic-docket-accountability-recorded={}",
                ACT_TWO_CIVIC_DOCKET_CASE_ID,
                operation.key(),
                artifact.key(),
                self.act_two_civic_docket_review_admitted,
                self.act_two_civic_docket_accountability_recorded,
            ),
            _ => String::new(),
        };
        let phase_sixteen = match (
            self.act_two_public_notice_operation,
            self.act_two_public_notice_artifact,
        ) {
            (Some(operation), Some(artifact)) => format!(
                " public-notice-case={} public-notice-operation={} public-notice-artifact={} public-review-notice-published={} public-accountability-index-published={} public-visibility-recorded={}",
                ACT_TWO_PUBLIC_NOTICE_CASE_ID,
                operation.key(),
                artifact.key(),
                self.act_two_public_review_notice_published,
                self.act_two_public_accountability_index_published,
                self.act_two_public_visibility_recorded,
            ),
            _ => String::new(),
        };
        let phase_seventeen = match (
            self.act_two_civic_watch_operation,
            self.act_two_civic_watch_artifact,
        ) {
            (Some(operation), Some(artifact)) => format!(
                " civic-watch-case={} civic-watch-operation={} civic-watch-artifact={} review-watch-completed={} accountability-watch-completed={} civic-readership-visible={}",
                ACT_TWO_CIVIC_WATCH_CASE_ID,
                operation.key(),
                artifact.key(),
                self.act_two_review_watch_completed,
                self.act_two_accountability_watch_completed,
                self.act_two_civic_readership_visible,
            ),
            _ => String::new(),
        };
        let phase_eighteen = match (
            self.act_two_public_annotation_operation,
            self.act_two_public_annotation_artifact,
        ) {
            (Some(operation), Some(artifact)) => format!(
                " public-annotation-case={} public-annotation-operation={} public-annotation-artifact={} review-annotation-completed={} accountability-annotation-completed={} cross-tendency-public-discourse-visible={}",
                ACT_TWO_PUBLIC_ANNOTATION_CASE_ID,
                operation.key(),
                artifact.key(),
                self.act_two_review_annotation_completed,
                self.act_two_accountability_annotation_completed,
                self.act_two_cross_tendency_public_discourse_visible,
            ),
            _ => String::new(),
        };
        let phase_nineteen = match (
            self.act_two_public_reasoning_operation,
            self.act_two_public_reasoning_artifact,
        ) {
            (Some(operation), Some(artifact)) => format!(
                " public-reasoning-case={} public-reasoning-operation={} public-reasoning-artifact={} review-contestability-acknowledged={} accountability-dissent-registered={} public-reasoning-visible={}",
                ACT_TWO_PUBLIC_REASONING_CASE_ID,
                operation.key(),
                artifact.key(),
                self.act_two_review_contestability_acknowledged,
                self.act_two_accountability_dissent_registered,
                self.act_two_public_reasoning_visible,
            ),
            _ => String::new(),
        };
        let phase_twenty = match (
            self.act_two_public_answerability_operation,
            self.act_two_public_answerability_artifact,
        ) {
            (Some(operation), Some(artifact)) => format!(
                " public-answerability-case={} public-answerability-operation={} public-answerability-artifact={} review-answerability-replied={} dissent-civic-memory-recorded={} public-answerability-visible={}",
                ACT_TWO_PUBLIC_ANSWERABILITY_CASE_ID,
                operation.key(),
                artifact.key(),
                self.act_two_review_answerability_replied,
                self.act_two_dissent_civic_memory_recorded,
                self.act_two_public_answerability_visible,
            ),
            _ => String::new(),
        };
        let phase_twenty_one = match (
            self.act_two_civic_synthesis_operation,
            self.act_two_civic_synthesis_artifact,
        ) {
            (Some(operation), Some(artifact)) => format!(
                " civic-synthesis-case={} civic-synthesis-operation={} civic-synthesis-artifact={} review-answerability-synthesized={} dissent-context-taught={} public-civic-synthesis-visible={}",
                ACT_TWO_CIVIC_SYNTHESIS_CASE_ID,
                operation.key(),
                artifact.key(),
                self.act_two_review_answerability_synthesized,
                self.act_two_dissent_context_taught,
                self.act_two_public_civic_synthesis_visible,
            ),
            _ => String::new(),
        };
        format!(
            "MAIN STORY: act={} Contract City objective={} events={} contract={} evidence={} civic-cell={} branch={} unlock={} tidegate-entered={} tidegate-resolution={} relief-capacity={} action-window={} exception-ticks={} breakwater-entered={} breakwater-review={} institutional-receipt={}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{} | story sites|people|compacts",
            if self.post_act_one_entered { "II" } else { "I" },
            self.current_objective().key(),
            self.events.len(),
            self.contract_state.label(),
            self.evidence_state.label(),
            if self.civic_cell_open { "open" } else { "closed" },
            branch,
            unlock,
            self.post_act_one_entered,
            phase_three,
            self.phase_three_relief_capacity,
            self.phase_three_collective_action_window,
            self.phase_three_exception_ticks,
            self.act_two_entered,
            breakwater,
            institutional_receipt,
            phase_six,
            phase_seven,
            phase_eight,
            phase_nine,
            phase_ten,
            phase_eleven,
            phase_twelve,
            phase_thirteen,
            phase_fourteen,
            phase_fifteen,
            phase_sixteen,
            phase_seventeen,
            phase_eighteen,
            phase_nineteen,
            phase_twenty,
            phase_twenty_one,
            next,
        )
    }

    pub fn institutional_design_summary(&self) -> String {
        let choices = ACT_TWO_INSTITUTIONAL_CHOICES
            .iter()
            .map(|choice| format!("{}={}", choice.id.key(), choice.label))
            .collect::<Vec<_>>()
            .join(" | ");
        format!(
            "INSTITUTIONAL DESIGN @ site.registry-annex: {} // choices: {}",
            ACT_TWO_INSTITUTIONAL_CONFLICT, choices,
        )
    }

    pub fn credential_handoff_case_summary(&self) -> String {
        let Some(choice) = self.act_two_institutional_choice else {
            return format!(
                "CREDENTIAL HANDOFF LOCKED: {} requires act2.institutional-branch-complete",
                ACT_TWO_CREDENTIAL_HANDOFF_CASE_ID
            );
        };
        let continuity =
            act_two_handoff_decision(choice, ActTwoHandoffDispositionId::ContinuityFirst);
        let boundary =
            act_two_handoff_decision(choice, ActTwoHandoffDispositionId::AuthorityBoundaryFirst);
        format!(
            "CREDENTIAL HANDOFF {} @ Public Key Lab: {} // institutional-design={} // continuity={} via {} // boundary={} via {} // handoff continuity|boundary",
            ACT_TWO_CREDENTIAL_HANDOFF_CASE_ID,
            ACT_TWO_CREDENTIAL_HANDOFF_CASE,
            choice.key(),
            continuity.consequence,
            continuity.mechanism.key(),
            boundary.consequence,
            boundary.mechanism.key(),
        )
    }

    pub fn credential_handoff_result_summary(&self) -> Option<String> {
        Some(format!(
            "HANDOFF RESULT: case={} disposition={} mechanism={} service-state={} provider-exit-exercised={} appeal-scope-remaining={} emergency-authority-ticks={}",
            ACT_TWO_CREDENTIAL_HANDOFF_CASE_ID,
            self.act_two_handoff_disposition?.key(),
            self.act_two_handoff_mechanism?.key(),
            self.act_two_service_continuity?.key(),
            self.act_two_provider_exit_exercised,
            self.act_two_appeal_scope,
            self.act_two_emergency_authority_ticks,
        ))
    }

    pub fn public_reasoning_summary(&self) -> String {
        let Some(annotation_artifact) = self.act_two_public_annotation_artifact else {
            return format!(
                "TIDEGATE PUBLIC REASONING LOCKED: {} requires act2.relay-cross-tendency-annotation-complete",
                ACT_TWO_PUBLIC_REASONING_CASE_ID
            );
        };
        let rafi = post_act_one_actor_definition(PostActOneActorId::RafiSoren);
        let options = ActTwoPublicReasoningOperationId::ALL
            .iter()
            .filter_map(|operation| {
                act_two_public_reasoning_decision(annotation_artifact, *operation).map(|decision| {
                    format!(
                        "{} -> {} // {}",
                        operation.key(),
                        decision.local_artifact.key(),
                        decision.consequence,
                    )
                })
            })
            .collect::<Vec<_>>()
            .join(" | ");
        format!(
            "RELAY-17 TIDEGATE PUBLIC REASONING {} @ {} {},{}: {} // exact-phase18-input={} + {} + review-annotation-completed={} + accountability-annotation-completed={} + cross-tendency-public-discourse-visible={} // review-bench-capacity={} meshwright-capacity={} charter-capacity={} harbor-coordination-capacity={} emergency-authority-ticks={} // available: {} // acknowledge review|dissent",
            ACT_TWO_PUBLIC_REASONING_CASE_ID,
            rafi.name,
            TIDEGATE_SWITCHYARD.coord.x,
            TIDEGATE_SWITCHYARD.coord.y,
            ACT_TWO_PUBLIC_REASONING_CASE,
            self.act_two_public_annotation_operation
                .map(ActTwoPublicAnnotationOperationId::key)
                .unwrap_or("none"),
            annotation_artifact.key(),
            self.act_two_review_annotation_completed,
            self.act_two_accountability_annotation_completed,
            self.act_two_cross_tendency_public_discourse_visible,
            self.faction(FactionId::ReviewBench).capacity,
            self.faction(FactionId::Meshwrights).capacity,
            self.faction(FactionId::CharterLeague).capacity,
            self.act_two_harbor_coordination_capacity,
            self.act_two_emergency_authority_ticks,
            options,
        )
    }

    pub fn public_reasoning_result_summary(&self) -> Option<String> {
        Some(format!(
            "TIDEGATE PUBLIC REASONING RESULT: case={} operation={} reasoning-actor=npc.rafi-soren phase18-operation={} phase18-artifact={} local-artifact={} review-contestability-acknowledged={} accountability-dissent-registered={} public-reasoning-visible={} review-annotation-completed={} accountability-annotation-completed={} cross-tendency-public-discourse-visible={} civic-review-admitted={} civic-accountability-recorded={} review-bench-capacity-remaining={} meshwright-capacity-remaining={} charter-capacity-remaining={} harbor-coordination-capacity-remaining={} emergency-authority-ticks={}",
            ACT_TWO_PUBLIC_REASONING_CASE_ID,
            self.act_two_public_reasoning_operation?.key(),
            self.act_two_public_annotation_operation?.key(),
            self.act_two_public_annotation_artifact?.key(),
            self.act_two_public_reasoning_artifact?.key(),
            self.act_two_review_contestability_acknowledged,
            self.act_two_accountability_dissent_registered,
            self.act_two_public_reasoning_visible,
            self.act_two_review_annotation_completed,
            self.act_two_accountability_annotation_completed,
            self.act_two_cross_tendency_public_discourse_visible,
            self.act_two_civic_docket_review_admitted,
            self.act_two_civic_docket_accountability_recorded,
            self.faction(FactionId::ReviewBench).capacity,
            self.faction(FactionId::Meshwrights).capacity,
            self.faction(FactionId::CharterLeague).capacity,
            self.act_two_harbor_coordination_capacity,
            self.act_two_emergency_authority_ticks,
        ))
    }

    pub fn public_answerability_summary(&self) -> String {
        let Some(reasoning_artifact) = self.act_two_public_reasoning_artifact else {
            return format!(
                "HARBOR PUBLIC ANSWERABILITY LOCKED: {} requires act2.relay-public-reasoning-acknowledgment-complete",
                ACT_TWO_PUBLIC_ANSWERABILITY_CASE_ID
            );
        };
        let imani = actor_definition(NamedActorId::ImaniCross);
        let options = ActTwoPublicAnswerabilityOperationId::ALL
            .iter()
            .filter_map(|operation| {
                act_two_public_answerability_decision(reasoning_artifact, *operation).map(
                    |decision| {
                        format!(
                            "{} -> {} // {}",
                            operation.key(),
                            decision.local_artifact.key(),
                            decision.consequence,
                        )
                    },
                )
            })
            .collect::<Vec<_>>()
            .join(" | ");
        format!(
            "RELAY-17 HARBOR PUBLIC ANSWERABILITY {} @ {} {},{}: {} // exact-phase19-input={} + {} + review-contestability-acknowledged={} + accountability-dissent-registered={} + public-reasoning-visible={} // harbor-capacity={} harbor-coordination-capacity={} review-bench-capacity={} meshwright-capacity={} charter-capacity={} emergency-authority-ticks={} // available: {} // answerability review|dissent",
            ACT_TWO_PUBLIC_ANSWERABILITY_CASE_ID,
            imani.name,
            imani.location.coord().x,
            imani.location.coord().y,
            ACT_TWO_PUBLIC_ANSWERABILITY_CASE,
            self.act_two_public_reasoning_operation
                .map(ActTwoPublicReasoningOperationId::key)
                .unwrap_or("none"),
            reasoning_artifact.key(),
            self.act_two_review_contestability_acknowledged,
            self.act_two_accountability_dissent_registered,
            self.act_two_public_reasoning_visible,
            self.faction(FactionId::HarborMutual).capacity,
            self.act_two_harbor_coordination_capacity,
            self.faction(FactionId::ReviewBench).capacity,
            self.faction(FactionId::Meshwrights).capacity,
            self.faction(FactionId::CharterLeague).capacity,
            self.act_two_emergency_authority_ticks,
            options,
        )
    }

    pub fn public_answerability_result_summary(&self) -> Option<String> {
        Some(format!(
            "HARBOR PUBLIC ANSWERABILITY RESULT: case={} operation={} response-actor=npc.imani-cross phase19-operation={} phase19-artifact={} local-artifact={} review-answerability-replied={} dissent-civic-memory-recorded={} public-answerability-visible={} review-contestability-acknowledged={} accountability-dissent-registered={} public-reasoning-visible={} civic-review-admitted={} civic-accountability-recorded={} harbor-capacity-remaining={} harbor-coordination-capacity-remaining={} review-bench-capacity-remaining={} meshwright-capacity-remaining={} charter-capacity-remaining={} emergency-authority-ticks={}",
            ACT_TWO_PUBLIC_ANSWERABILITY_CASE_ID,
            self.act_two_public_answerability_operation?.key(),
            self.act_two_public_reasoning_operation?.key(),
            self.act_two_public_reasoning_artifact?.key(),
            self.act_two_public_answerability_artifact?.key(),
            self.act_two_review_answerability_replied,
            self.act_two_dissent_civic_memory_recorded,
            self.act_two_public_answerability_visible,
            self.act_two_review_contestability_acknowledged,
            self.act_two_accountability_dissent_registered,
            self.act_two_public_reasoning_visible,
            self.act_two_civic_docket_review_admitted,
            self.act_two_civic_docket_accountability_recorded,
            self.faction(FactionId::HarborMutual).capacity,
            self.act_two_harbor_coordination_capacity,
            self.faction(FactionId::ReviewBench).capacity,
            self.faction(FactionId::Meshwrights).capacity,
            self.faction(FactionId::CharterLeague).capacity,
            self.act_two_emergency_authority_ticks,
        ))
    }

    pub fn civic_synthesis_summary(&self) -> String {
        let Some(answerability_artifact) = self.act_two_public_answerability_artifact else {
            return format!(
                "BREAKWATER CIVIC SYNTHESIS LOCKED: {} requires act2.relay-public-answerability-complete",
                ACT_TWO_CIVIC_SYNTHESIS_CASE_ID
            );
        };
        let mara = act_two_actor_definition(ActTwoActorId::MaraKeene);
        let options = ActTwoCivicSynthesisOperationId::ALL
            .iter()
            .filter_map(|operation| {
                act_two_civic_synthesis_decision(answerability_artifact, *operation).map(
                    |decision| {
                        format!(
                            "{} -> {} // {}",
                            operation.key(),
                            decision.local_artifact.key(),
                            decision.consequence,
                        )
                    },
                )
            })
            .collect::<Vec<_>>()
            .join(" | ");
        format!(
            "RELAY-17 BREAKWATER CIVIC SYNTHESIS {} @ {} {},{}: {} // exact-phase20-input={} + {} + review-answerability-replied={} + dissent-civic-memory-recorded={} + public-answerability-visible={} // review-bench-capacity={} meshwright-capacity={} charter-capacity={} harbor-capacity={} harbor-coordination-capacity={} emergency-authority-ticks={} // available: {} // synthesize review|dissent",
            ACT_TWO_CIVIC_SYNTHESIS_CASE_ID,
            mara.name,
            BREAKWATER_FORUM.coord.x,
            BREAKWATER_FORUM.coord.y,
            ACT_TWO_CIVIC_SYNTHESIS_CASE,
            self.act_two_public_answerability_operation
                .map(ActTwoPublicAnswerabilityOperationId::key)
                .unwrap_or("none"),
            answerability_artifact.key(),
            self.act_two_review_answerability_replied,
            self.act_two_dissent_civic_memory_recorded,
            self.act_two_public_answerability_visible,
            self.faction(FactionId::ReviewBench).capacity,
            self.faction(FactionId::Meshwrights).capacity,
            self.faction(FactionId::CharterLeague).capacity,
            self.faction(FactionId::HarborMutual).capacity,
            self.act_two_harbor_coordination_capacity,
            self.act_two_emergency_authority_ticks,
            options,
        )
    }

    pub fn civic_synthesis_result_summary(&self) -> Option<String> {
        Some(format!(
            "BREAKWATER CIVIC SYNTHESIS RESULT: case={} operation={} synthesis-actor=npc.mara-keene phase20-operation={} phase20-artifact={} local-artifact={} review-answerability-synthesized={} dissent-context-taught={} public-civic-synthesis-visible={} review-answerability-replied={} dissent-civic-memory-recorded={} public-answerability-visible={} civic-review-admitted={} civic-accountability-recorded={} review-bench-capacity-remaining={} meshwright-capacity-remaining={} charter-capacity-remaining={} harbor-capacity-remaining={} harbor-coordination-capacity-remaining={} emergency-authority-ticks={}",
            ACT_TWO_CIVIC_SYNTHESIS_CASE_ID,
            self.act_two_civic_synthesis_operation?.key(),
            self.act_two_public_answerability_operation?.key(),
            self.act_two_public_answerability_artifact?.key(),
            self.act_two_civic_synthesis_artifact?.key(),
            self.act_two_review_answerability_synthesized,
            self.act_two_dissent_context_taught,
            self.act_two_public_civic_synthesis_visible,
            self.act_two_review_answerability_replied,
            self.act_two_dissent_civic_memory_recorded,
            self.act_two_public_answerability_visible,
            self.act_two_civic_docket_review_admitted,
            self.act_two_civic_docket_accountability_recorded,
            self.faction(FactionId::ReviewBench).capacity,
            self.faction(FactionId::Meshwrights).capacity,
            self.faction(FactionId::CharterLeague).capacity,
            self.faction(FactionId::HarborMutual).capacity,
            self.act_two_harbor_coordination_capacity,
            self.act_two_emergency_authority_ticks,
        ))
    }

    pub fn public_notice_summary(&self) -> String {
        let Some(docket_artifact) = self.act_two_civic_docket_artifact else {
            return format!(
                "PUBLIC KEY LAB CIVIC NOTICE LOCKED: {} requires act2.relay-civic-docket-complete",
                ACT_TWO_PUBLIC_NOTICE_CASE_ID
            );
        };
        let jun = actor_definition(NamedActorId::JunPark);
        let options = ActTwoPublicNoticeOperationId::ALL
            .iter()
            .filter_map(|operation| {
                act_two_public_notice_decision(docket_artifact, *operation).map(|decision| {
                    format!(
                        "{} -> {} // {}",
                        operation.key(),
                        decision.local_artifact.key(),
                        decision.consequence,
                    )
                })
            })
            .collect::<Vec<_>>()
            .join(" | ");
        format!(
            "RELAY-17 PUBLIC KEY LAB CIVIC NOTICE {} @ {} {},{}: {} // exact-phase15-input={} + {} + civic-review-admitted={} + civic-accountability-recorded={} // review-bench-capacity={} meshwright-capacity={} emergency-authority-ticks={} // available: {} // notice review|index",
            ACT_TWO_PUBLIC_NOTICE_CASE_ID,
            jun.name,
            jun.location.coord().x,
            jun.location.coord().y,
            ACT_TWO_PUBLIC_NOTICE_CASE,
            self.act_two_civic_docket_operation
                .map(ActTwoCivicDocketOperationId::key)
                .unwrap_or("none"),
            docket_artifact.key(),
            self.act_two_civic_docket_review_admitted,
            self.act_two_civic_docket_accountability_recorded,
            self.faction(FactionId::ReviewBench).capacity,
            self.faction(FactionId::Meshwrights).capacity,
            self.act_two_emergency_authority_ticks,
            options,
        )
    }

    pub fn public_notice_result_summary(&self) -> Option<String> {
        Some(format!(
            "PUBLIC KEY LAB CIVIC NOTICE RESULT: case={} operation={} phase15-operation={} phase15-artifact={} local-artifact={} review-bench-capacity-remaining={} meshwright-capacity-remaining={} civic-review-admitted={} civic-accountability-recorded={} review-notice-published={} accountability-index-published={} public-visibility-recorded={} emergency-authority-ticks={}",
            ACT_TWO_PUBLIC_NOTICE_CASE_ID,
            self.act_two_public_notice_operation?.key(),
            self.act_two_civic_docket_operation?.key(),
            self.act_two_civic_docket_artifact?.key(),
            self.act_two_public_notice_artifact?.key(),
            self.faction(FactionId::ReviewBench).capacity,
            self.faction(FactionId::Meshwrights).capacity,
            self.act_two_civic_docket_review_admitted,
            self.act_two_civic_docket_accountability_recorded,
            self.act_two_public_review_notice_published,
            self.act_two_public_accountability_index_published,
            self.act_two_public_visibility_recorded,
            self.act_two_emergency_authority_ticks,
        ))
    }

    pub fn civic_watch_summary(&self) -> String {
        let Some(notice_artifact) = self.act_two_public_notice_artifact else {
            return format!(
                "HARBOR CIVIC WATCH LOCKED: {} requires act2.relay-public-notice-complete",
                ACT_TWO_CIVIC_WATCH_CASE_ID
            );
        };
        let imani = actor_definition(NamedActorId::ImaniCross);
        let options = ActTwoCivicWatchOperationId::ALL
            .iter()
            .filter_map(|operation| {
                act_two_civic_watch_decision(notice_artifact, *operation).map(|decision| {
                    format!(
                        "{} -> {} // {}",
                        operation.key(),
                        decision.local_artifact.key(),
                        decision.consequence,
                    )
                })
            })
            .collect::<Vec<_>>()
            .join(" | ");
        format!(
            "RELAY-17 HARBOR CIVIC WATCH {} @ {} {},{}: {} // exact-phase16-input={} + {} + review-notice-published={} + accountability-index-published={} + public-visibility-recorded={} // review-bench-capacity={} meshwright-capacity={} harbor-coordination-capacity={} emergency-authority-ticks={} // available: {} // watch review|index",
            ACT_TWO_CIVIC_WATCH_CASE_ID,
            imani.name,
            imani.location.coord().x,
            imani.location.coord().y,
            ACT_TWO_CIVIC_WATCH_CASE,
            self.act_two_public_notice_operation
                .map(ActTwoPublicNoticeOperationId::key)
                .unwrap_or("none"),
            notice_artifact.key(),
            self.act_two_public_review_notice_published,
            self.act_two_public_accountability_index_published,
            self.act_two_public_visibility_recorded,
            self.faction(FactionId::ReviewBench).capacity,
            self.faction(FactionId::Meshwrights).capacity,
            self.act_two_harbor_coordination_capacity,
            self.act_two_emergency_authority_ticks,
            options,
        )
    }

    pub fn civic_watch_result_summary(&self) -> Option<String> {
        Some(format!(
            "HARBOR CIVIC WATCH RESULT: case={} operation={} phase16-operation={} phase16-artifact={} local-artifact={} review-watch-completed={} accountability-watch-completed={} civic-readership-visible={} civic-review-admitted={} civic-accountability-recorded={} review-notice-published={} accountability-index-published={} public-visibility-recorded={} review-bench-capacity-remaining={} meshwright-capacity-remaining={} harbor-coordination-capacity-remaining={} emergency-authority-ticks={}",
            ACT_TWO_CIVIC_WATCH_CASE_ID,
            self.act_two_civic_watch_operation?.key(),
            self.act_two_public_notice_operation?.key(),
            self.act_two_public_notice_artifact?.key(),
            self.act_two_civic_watch_artifact?.key(),
            self.act_two_review_watch_completed,
            self.act_two_accountability_watch_completed,
            self.act_two_civic_readership_visible,
            self.act_two_civic_docket_review_admitted,
            self.act_two_civic_docket_accountability_recorded,
            self.act_two_public_review_notice_published,
            self.act_two_public_accountability_index_published,
            self.act_two_public_visibility_recorded,
            self.faction(FactionId::ReviewBench).capacity,
            self.faction(FactionId::Meshwrights).capacity,
            self.act_two_harbor_coordination_capacity,
            self.act_two_emergency_authority_ticks,
        ))
    }

    pub fn public_annotation_summary(&self) -> String {
        let Some(watch_artifact) = self.act_two_civic_watch_artifact else {
            return format!(
                "CHARTER PUBLIC ANNOTATION LOCKED: {} requires act2.relay-civic-watch-complete",
                ACT_TWO_PUBLIC_ANNOTATION_CASE_ID
            );
        };
        let sable = actor_definition(NamedActorId::SableQuine);
        let options = ActTwoPublicAnnotationOperationId::ALL
            .iter()
            .filter_map(|operation| {
                act_two_public_annotation_decision(watch_artifact, *operation).map(|decision| {
                    format!(
                        "{} -> {} // {}",
                        operation.key(),
                        decision.local_artifact.key(),
                        decision.consequence,
                    )
                })
            })
            .collect::<Vec<_>>()
            .join(" | ");
        format!(
            "RELAY-17 CHARTER PUBLIC ANNOTATION {} @ {} {},{}: {} // exact-phase17-input={} + {} + review-watch-completed={} + accountability-watch-completed={} + civic-readership-visible={} // review-bench-capacity={} meshwright-capacity={} harbor-coordination-capacity={} emergency-authority-ticks={} // available: {} // annotate review|index",
            ACT_TWO_PUBLIC_ANNOTATION_CASE_ID,
            sable.name,
            sable.location.coord().x,
            sable.location.coord().y,
            ACT_TWO_PUBLIC_ANNOTATION_CASE,
            self.act_two_civic_watch_operation
                .map(ActTwoCivicWatchOperationId::key)
                .unwrap_or("none"),
            watch_artifact.key(),
            self.act_two_review_watch_completed,
            self.act_two_accountability_watch_completed,
            self.act_two_civic_readership_visible,
            self.faction(FactionId::ReviewBench).capacity,
            self.faction(FactionId::Meshwrights).capacity,
            self.act_two_harbor_coordination_capacity,
            self.act_two_emergency_authority_ticks,
            options,
        )
    }

    pub fn public_annotation_result_summary(&self) -> Option<String> {
        Some(format!(
            "CHARTER PUBLIC ANNOTATION RESULT: case={} operation={} annotation-actor=npc.sable-quine phase17-operation={} phase17-artifact={} local-artifact={} review-annotation-completed={} accountability-annotation-completed={} cross-tendency-public-discourse-visible={} review-watch-completed={} accountability-watch-completed={} civic-readership-visible={} civic-review-admitted={} civic-accountability-recorded={} review-bench-capacity-remaining={} meshwright-capacity-remaining={} harbor-coordination-capacity-remaining={} emergency-authority-ticks={}",
            ACT_TWO_PUBLIC_ANNOTATION_CASE_ID,
            self.act_two_public_annotation_operation?.key(),
            self.act_two_civic_watch_operation?.key(),
            self.act_two_civic_watch_artifact?.key(),
            self.act_two_public_annotation_artifact?.key(),
            self.act_two_review_annotation_completed,
            self.act_two_accountability_annotation_completed,
            self.act_two_cross_tendency_public_discourse_visible,
            self.act_two_review_watch_completed,
            self.act_two_accountability_watch_completed,
            self.act_two_civic_readership_visible,
            self.act_two_civic_docket_review_admitted,
            self.act_two_civic_docket_accountability_recorded,
            self.faction(FactionId::ReviewBench).capacity,
            self.faction(FactionId::Meshwrights).capacity,
            self.act_two_harbor_coordination_capacity,
            self.act_two_emergency_authority_ticks,
        ))
    }

    pub fn civic_docket_summary(&self) -> String {
        let Some(public_artifact) = self.act_two_public_resource_artifact else {
            return format!(
                "REGISTRY CIVIC DOCKET LOCKED: {} requires act2.relay-public-resource-complete",
                ACT_TWO_CIVIC_DOCKET_CASE_ID
            );
        };
        let mira = actor_definition(NamedActorId::MiraVoss);
        let options = ActTwoCivicDocketOperationId::ALL
            .iter()
            .filter_map(|operation| {
                act_two_civic_docket_decision(public_artifact, *operation).map(|decision| {
                    format!(
                        "{} -> {} // {}",
                        operation.key(),
                        decision.local_artifact.key(),
                        decision.consequence,
                    )
                })
            })
            .collect::<Vec<_>>()
            .join(" | ");
        format!(
            "RELAY-17 REGISTRY CIVIC DOCKET {} @ {} {},{}: {} // exact-phase14-input={} + {} + public-allocation-completed={} + public-accountability-observed={} // review-bench-capacity={} emergency-authority-ticks={} // available: {} // docket admit|record",
            ACT_TWO_CIVIC_DOCKET_CASE_ID,
            mira.name,
            mira.location.coord().x,
            mira.location.coord().y,
            ACT_TWO_CIVIC_DOCKET_CASE,
            self.act_two_public_resource_operation
                .map(ActTwoPublicResourceOperationId::key)
                .unwrap_or("none"),
            public_artifact.key(),
            self.act_two_public_resource_allocation_completed,
            self.act_two_public_accountability_observed,
            self.faction(FactionId::ReviewBench).capacity,
            self.act_two_emergency_authority_ticks,
            options,
        )
    }

    pub fn civic_docket_result_summary(&self) -> Option<String> {
        Some(format!(
            "REGISTRY CIVIC DOCKET RESULT: case={} operation={} phase14-operation={} phase14-artifact={} local-artifact={} review-bench-capacity-remaining={} civic-review-admitted={} civic-accountability-recorded={} public-allocation-completed={} public-accountability-observed={} emergency-authority-ticks={}",
            ACT_TWO_CIVIC_DOCKET_CASE_ID,
            self.act_two_civic_docket_operation?.key(),
            self.act_two_public_resource_operation?.key(),
            self.act_two_public_resource_artifact?.key(),
            self.act_two_civic_docket_artifact?.key(),
            self.faction(FactionId::ReviewBench).capacity,
            self.act_two_civic_docket_review_admitted,
            self.act_two_civic_docket_accountability_recorded,
            self.act_two_public_resource_allocation_completed,
            self.act_two_public_accountability_observed,
            self.act_two_emergency_authority_ticks,
        ))
    }

    pub fn accountability_hearing_summary(&self) -> String {
        let (Some(choice), Some(disposition), Some(mechanism), Some(service)) = (
            self.act_two_institutional_choice,
            self.act_two_handoff_disposition,
            self.act_two_handoff_mechanism,
            self.act_two_service_continuity,
        ) else {
            return format!(
                "ACCOUNTABILITY HEARING LOCKED: {} requires act2.credential-handoff-complete",
                ACT_TWO_ACCOUNTABILITY_HEARING_ID
            );
        };
        let reviewed = act_two_hearing_decision(service, ActTwoHearingRemedyId::ReviewedContinuity);
        let recovery = act_two_hearing_decision(service, ActTwoHearingRemedyId::RecoveryAndClose);
        format!(
            "ACCOUNTABILITY HEARING {} @ {}: {} // authoritative-handoff={} + {} + {} + {} // reviewed={} -> {} / {} // recovery={} -> {} / {} // hearing reviewed|recovery",
            ACT_TWO_ACCOUNTABILITY_HEARING_ID,
            BREAKWATER_FORUM.label,
            ACT_TWO_ACCOUNTABILITY_HEARING,
            choice.key(),
            disposition.key(),
            mechanism.key(),
            service.key(),
            reviewed.consequence,
            reviewed.aftermath_service_state.key(),
            reviewed.recovery_state.key(),
            recovery.consequence,
            recovery.aftermath_service_state.key(),
            recovery.recovery_state.key(),
        )
    }

    pub fn accountability_hearing_result_summary(&self) -> Option<String> {
        Some(format!(
            "ACCOUNTABILITY RESULT: hearing={} remedy={} prior-service={} aftermath-service={} recovery-state={} appeal-scope-remaining={} emergency-authority-ticks={}",
            ACT_TWO_ACCOUNTABILITY_HEARING_ID,
            self.act_two_hearing_remedy?.key(),
            self.act_two_service_continuity?.key(),
            self.act_two_aftermath_service?.key(),
            self.act_two_recovery_state?.key(),
            self.act_two_appeal_scope,
            self.act_two_emergency_authority_ticks,
        ))
    }

    pub fn implementation_day_summary(&self) -> String {
        let (
            Some(choice),
            Some(disposition),
            Some(mechanism),
            Some(historical_service),
            Some(remedy),
            Some(aftermath_service),
            Some(recovery_state),
        ) = (
            self.act_two_institutional_choice,
            self.act_two_handoff_disposition,
            self.act_two_handoff_mechanism,
            self.act_two_service_continuity,
            self.act_two_hearing_remedy,
            self.act_two_aftermath_service,
            self.act_two_recovery_state,
        )
        else {
            return format!(
                "IMPLEMENTATION DAY LOCKED: {} requires act2.relay-accountability-complete",
                ACT_TWO_IMPLEMENTATION_DAY_CASE_ID
            );
        };
        let options = ActTwoImplementationOperationId::ALL
            .iter()
            .filter_map(|operation| {
                act_two_implementation_decision(aftermath_service, *operation).map(|decision| {
                    format!(
                        "{}@{}:{},{} -> {} // {}",
                        operation.key(),
                        decision.route_label,
                        decision.location.coord().x,
                        decision.location.coord().y,
                        decision.artifact.key(),
                        decision.consequence,
                    )
                })
            })
            .collect::<Vec<_>>()
            .join(" | ");
        format!(
            "RELAY-17 IMPLEMENTATION DAY {}: {} // authoritative-input={} + {} + {} + historical:{} + {} + {} + {} // available: {} // relay fulfill|recover",
            ACT_TWO_IMPLEMENTATION_DAY_CASE_ID,
            ACT_TWO_IMPLEMENTATION_DAY_CASE,
            choice.key(),
            disposition.key(),
            mechanism.key(),
            historical_service.key(),
            remedy.key(),
            aftermath_service.key(),
            recovery_state.key(),
            options,
        )
    }

    pub fn implementation_day_result_summary(&self) -> Option<String> {
        Some(format!(
            "IMPLEMENTATION RESULT: case={} operation={} artifact={} historical-service={} aftermath-service={} recovery-state={} appeal-scope-remaining={} emergency-authority-ticks={}",
            ACT_TWO_IMPLEMENTATION_DAY_CASE_ID,
            self.act_two_implementation_operation?.key(),
            self.act_two_implementation_artifact?.key(),
            self.act_two_service_continuity?.key(),
            self.act_two_aftermath_service?.key(),
            self.act_two_recovery_state?.key(),
            self.act_two_appeal_scope,
            self.act_two_emergency_authority_ticks,
        ))
    }

    pub fn counterparty_reliance_summary(&self) -> String {
        let (
            Some(choice),
            Some(disposition),
            Some(mechanism),
            Some(historical_service),
            Some(remedy),
            Some(aftermath_service),
            Some(recovery_state),
            Some(implementation_operation),
            Some(implementation_artifact),
        ) = (
            self.act_two_institutional_choice,
            self.act_two_handoff_disposition,
            self.act_two_handoff_mechanism,
            self.act_two_service_continuity,
            self.act_two_hearing_remedy,
            self.act_two_aftermath_service,
            self.act_two_recovery_state,
            self.act_two_implementation_operation,
            self.act_two_implementation_artifact,
        )
        else {
            return format!(
                "COUNTERPARTY RELIANCE LOCKED: {} requires act2.relay-implementation-complete",
                ACT_TWO_COUNTERPARTY_RELIANCE_CASE_ID
            );
        };
        let sable = actor_definition(NamedActorId::SableQuine);
        let options = ActTwoCounterpartyResponseId::ALL
            .iter()
            .filter_map(|response| {
                act_two_counterparty_decision(implementation_artifact, *response).map(|decision| {
                    format!(
                        "{} -> {} // {}",
                        response.key(),
                        decision.acknowledgment_artifact.key(),
                        decision.consequence,
                    )
                })
            })
            .collect::<Vec<_>>()
            .join(" | ");
        format!(
            "RELAY-17 COUNTERPARTY RELIANCE {} @ {} {},{}: {} // exact-phase9-input={} + {} + {} + historical:{} + {} + {} + {} + {} + {} // counterparty-capacity={} emergency-authority-ticks={} // available: {} // counterparty rely|decline",
            ACT_TWO_COUNTERPARTY_RELIANCE_CASE_ID,
            sable.name,
            sable.location.coord().x,
            sable.location.coord().y,
            ACT_TWO_COUNTERPARTY_RELIANCE_CASE,
            choice.key(),
            disposition.key(),
            mechanism.key(),
            historical_service.key(),
            remedy.key(),
            aftermath_service.key(),
            recovery_state.key(),
            implementation_operation.key(),
            implementation_artifact.key(),
            self.act_two_counterparty_capacity,
            self.act_two_emergency_authority_ticks,
            options,
        )
    }

    pub fn counterparty_reliance_result_summary(&self) -> Option<String> {
        Some(format!(
            "COUNTERPARTY RESULT: case={} response={} phase9-artifact={} acknowledgment-artifact={} aftermath-service={} recovery-state={} counterparty-capacity-remaining={} refusal-or-exit-observed={} emergency-authority-ticks={}",
            ACT_TWO_COUNTERPARTY_RELIANCE_CASE_ID,
            self.act_two_counterparty_response?.key(),
            self.act_two_implementation_artifact?.key(),
            self.act_two_counterparty_artifact?.key(),
            self.act_two_aftermath_service?.key(),
            self.act_two_recovery_state?.key(),
            self.act_two_counterparty_capacity,
            self.act_two_counterparty_refusal_or_exit_observed,
            self.act_two_emergency_authority_ticks,
        ))
    }

    pub fn downstream_obligation_summary(&self) -> String {
        let (
            Some(choice),
            Some(disposition),
            Some(mechanism),
            Some(historical_service),
            Some(remedy),
            Some(aftermath_service),
            Some(recovery_state),
            Some(implementation_operation),
            Some(implementation_artifact),
            Some(counterparty_response),
            Some(counterparty_artifact),
        ) = (
            self.act_two_institutional_choice,
            self.act_two_handoff_disposition,
            self.act_two_handoff_mechanism,
            self.act_two_service_continuity,
            self.act_two_hearing_remedy,
            self.act_two_aftermath_service,
            self.act_two_recovery_state,
            self.act_two_implementation_operation,
            self.act_two_implementation_artifact,
            self.act_two_counterparty_response,
            self.act_two_counterparty_artifact,
        )
        else {
            return format!(
                "HARBOR DOWNSTREAM OBLIGATION LOCKED: {} requires act2.relay-counterparty-reliance-complete",
                ACT_TWO_DOWNSTREAM_OBLIGATION_CASE_ID
            );
        };
        let imani = actor_definition(NamedActorId::ImaniCross);
        let options = ActTwoDownstreamOperationId::ALL
            .iter()
            .filter_map(|operation| {
                act_two_downstream_decision(counterparty_artifact, *operation).map(|decision| {
                    format!(
                        "{} -> {} // {}",
                        operation.key(),
                        decision.local_artifact.key(),
                        decision.consequence,
                    )
                })
            })
            .collect::<Vec<_>>()
            .join(" | ");
        format!(
            "RELAY-17 HARBOR DOWNSTREAM OBLIGATION {} @ {} {},{}: {} // exact-phase10-input={} + {} + {} + historical:{} + {} + {} + {} + {} + {} + {} + {} // harbor-coordination-capacity={} emergency-authority-ticks={} // available: {} // harbor coordinate|reroute",
            ACT_TWO_DOWNSTREAM_OBLIGATION_CASE_ID,
            imani.name,
            imani.location.coord().x,
            imani.location.coord().y,
            ACT_TWO_DOWNSTREAM_OBLIGATION_CASE,
            choice.key(),
            disposition.key(),
            mechanism.key(),
            historical_service.key(),
            remedy.key(),
            aftermath_service.key(),
            recovery_state.key(),
            implementation_operation.key(),
            implementation_artifact.key(),
            counterparty_response.key(),
            counterparty_artifact.key(),
            self.act_two_harbor_coordination_capacity,
            self.act_two_emergency_authority_ticks,
            options,
        )
    }

    pub fn downstream_obligation_result_summary(&self) -> Option<String> {
        Some(format!(
            "HARBOR DOWNSTREAM RESULT: case={} operation={} phase10-response={} phase10-artifact={} local-artifact={} aftermath-service={} recovery-state={} harbor-coordination-capacity-remaining={} refusal-or-reroute-observed={} emergency-authority-ticks={}",
            ACT_TWO_DOWNSTREAM_OBLIGATION_CASE_ID,
            self.act_two_downstream_operation?.key(),
            self.act_two_counterparty_response?.key(),
            self.act_two_counterparty_artifact?.key(),
            self.act_two_downstream_artifact?.key(),
            self.act_two_aftermath_service?.key(),
            self.act_two_recovery_state?.key(),
            self.act_two_harbor_coordination_capacity,
            self.act_two_downstream_refusal_or_reroute_observed,
            self.act_two_emergency_authority_ticks,
        ))
    }

    pub fn civic_consequence_summary(&self) -> String {
        let (
            Some(choice),
            Some(disposition),
            Some(mechanism),
            Some(historical_service),
            Some(remedy),
            Some(aftermath_service),
            Some(recovery_state),
            Some(implementation_operation),
            Some(implementation_artifact),
            Some(counterparty_response),
            Some(counterparty_artifact),
            Some(downstream_operation),
            Some(downstream_artifact),
        ) = (
            self.act_two_institutional_choice,
            self.act_two_handoff_disposition,
            self.act_two_handoff_mechanism,
            self.act_two_service_continuity,
            self.act_two_hearing_remedy,
            self.act_two_aftermath_service,
            self.act_two_recovery_state,
            self.act_two_implementation_operation,
            self.act_two_implementation_artifact,
            self.act_two_counterparty_response,
            self.act_two_counterparty_artifact,
            self.act_two_downstream_operation,
            self.act_two_downstream_artifact,
        )
        else {
            return format!(
                "TIDEGATE CIVIC SETTLEMENT LOCKED: {} requires act2.relay-downstream-obligation-complete",
                ACT_TWO_CIVIC_CONSEQUENCE_CASE_ID
            );
        };
        let nia = post_act_one_actor_definition(PostActOneActorId::NiaCalder);
        let options = ActTwoCivicConsequenceOperationId::ALL
            .iter()
            .filter_map(|operation| {
                act_two_civic_consequence_decision(downstream_artifact, *operation).map(
                    |decision| {
                        format!(
                            "{} -> {} cost={} // {}",
                            operation.key(),
                            decision.local_artifact.key(),
                            decision.meshwright_capacity_cost,
                            decision.consequence,
                        )
                    },
                )
            })
            .collect::<Vec<_>>()
            .join(" | ");
        format!(
            "RELAY-17 TIDEGATE CIVIC SETTLEMENT {} @ {} {},{}: {} // exact-phase11-input={} + {} + {} + historical:{} + {} + {} + {} + {} + {} + {} + {} + {} + {} // meshwright-capacity={} emergency-authority-ticks={} // available: {} // interop route|record",
            ACT_TWO_CIVIC_CONSEQUENCE_CASE_ID,
            nia.name,
            TIDEGATE_SWITCHYARD.coord.x,
            TIDEGATE_SWITCHYARD.coord.y,
            ACT_TWO_CIVIC_CONSEQUENCE_CASE,
            choice.key(),
            disposition.key(),
            mechanism.key(),
            historical_service.key(),
            remedy.key(),
            aftermath_service.key(),
            recovery_state.key(),
            implementation_operation.key(),
            implementation_artifact.key(),
            counterparty_response.key(),
            counterparty_artifact.key(),
            downstream_operation.key(),
            downstream_artifact.key(),
            self.faction(FactionId::Meshwrights).capacity,
            self.act_two_emergency_authority_ticks,
            options,
        )
    }

    pub fn civic_consequence_result_summary(&self) -> Option<String> {
        Some(format!(
            "TIDEGATE CIVIC RESULT: case={} operation={} phase11-operation={} phase11-artifact={} local-artifact={} aftermath-service={} recovery-state={} meshwright-capacity-remaining={} nonfulfillment-or-nonservice-observed={} emergency-authority-ticks={}",
            ACT_TWO_CIVIC_CONSEQUENCE_CASE_ID,
            self.act_two_civic_consequence_operation?.key(),
            self.act_two_downstream_operation?.key(),
            self.act_two_downstream_artifact?.key(),
            self.act_two_civic_consequence_artifact?.key(),
            self.act_two_aftermath_service?.key(),
            self.act_two_recovery_state?.key(),
            self.faction(FactionId::Meshwrights).capacity,
            self.act_two_civic_nonfulfillment_or_nonservice_observed,
            self.act_two_emergency_authority_ticks,
        ))
    }

    pub fn labor_settlement_summary(&self) -> String {
        let (
            Some(choice),
            Some(disposition),
            Some(mechanism),
            Some(historical_service),
            Some(remedy),
            Some(aftermath_service),
            Some(recovery_state),
            Some(implementation_operation),
            Some(implementation_artifact),
            Some(counterparty_response),
            Some(counterparty_artifact),
            Some(downstream_operation),
            Some(downstream_artifact),
            Some(civic_operation),
            Some(civic_artifact),
        ) = (
            self.act_two_institutional_choice,
            self.act_two_handoff_disposition,
            self.act_two_handoff_mechanism,
            self.act_two_service_continuity,
            self.act_two_hearing_remedy,
            self.act_two_aftermath_service,
            self.act_two_recovery_state,
            self.act_two_implementation_operation,
            self.act_two_implementation_artifact,
            self.act_two_counterparty_response,
            self.act_two_counterparty_artifact,
            self.act_two_downstream_operation,
            self.act_two_downstream_artifact,
            self.act_two_civic_consequence_operation,
            self.act_two_civic_consequence_artifact,
        )
        else {
            return format!(
                "TIDEGATE LABOR SETTLEMENT LOCKED: {} requires act2.relay-civic-settlement-complete",
                ACT_TWO_LABOR_SETTLEMENT_CASE_ID
            );
        };
        let tamsin = post_act_one_actor_definition(PostActOneActorId::TamsinVale);
        let options = ActTwoLaborSettlementOperationId::ALL
            .iter()
            .filter_map(|operation| {
                act_two_labor_settlement_decision(civic_artifact, *operation).map(|decision| {
                    format!(
                        "{} -> {} cost={} // {}",
                        operation.key(),
                        decision.local_artifact.key(),
                        decision.relief_capacity_cost,
                        decision.consequence,
                    )
                })
            })
            .collect::<Vec<_>>()
            .join(" | ");
        format!(
            "RELAY-17 TIDEGATE LABOR SETTLEMENT {} @ {} {},{}: {} // exact-phase12-input={} + {} + {} + historical:{} + {} + {} + {} + {} + {} + {} + {} + {} + {} + {} + {} // relief-loading-capacity={} emergency-authority-ticks={} // available: {} // labor staff|record",
            ACT_TWO_LABOR_SETTLEMENT_CASE_ID,
            tamsin.name,
            TIDEGATE_SWITCHYARD.coord.x,
            TIDEGATE_SWITCHYARD.coord.y,
            ACT_TWO_LABOR_SETTLEMENT_CASE,
            choice.key(),
            disposition.key(),
            mechanism.key(),
            historical_service.key(),
            remedy.key(),
            aftermath_service.key(),
            recovery_state.key(),
            implementation_operation.key(),
            implementation_artifact.key(),
            counterparty_response.key(),
            counterparty_artifact.key(),
            downstream_operation.key(),
            downstream_artifact.key(),
            civic_operation.key(),
            civic_artifact.key(),
            self.phase_three_relief_capacity,
            self.act_two_emergency_authority_ticks,
            options,
        )
    }

    pub fn labor_settlement_result_summary(&self) -> Option<String> {
        Some(format!(
            "TIDEGATE LABOR RESULT: case={} operation={} phase12-operation={} phase12-artifact={} local-artifact={} relief-loading-capacity-remaining={} labor-duty-completed={} unresolved-load-observed={} emergency-authority-ticks={}",
            ACT_TWO_LABOR_SETTLEMENT_CASE_ID,
            self.act_two_labor_settlement_operation?.key(),
            self.act_two_civic_consequence_operation?.key(),
            self.act_two_civic_consequence_artifact?.key(),
            self.act_two_labor_settlement_artifact?.key(),
            self.phase_three_relief_capacity,
            self.act_two_labor_duty_completed,
            self.act_two_unresolved_load_observed,
            self.act_two_emergency_authority_ticks,
        ))
    }

    pub fn public_resource_summary(&self) -> String {
        let (Some(labor_operation), Some(labor_artifact)) = (
            self.act_two_labor_settlement_operation,
            self.act_two_labor_settlement_artifact,
        ) else {
            return format!(
                "BREAKWATER PUBLIC RESOURCE LOCKED: {} requires act2.relay-labor-settlement-complete",
                ACT_TWO_PUBLIC_RESOURCE_CASE_ID
            );
        };
        let mara = act_two_actor_definition(ActTwoActorId::MaraKeene);
        let options = ActTwoPublicResourceOperationId::ALL
            .iter()
            .filter_map(|operation| {
                act_two_public_resource_decision(labor_artifact, *operation).map(|decision| {
                    format!(
                        "{} -> {} cost={} // {}",
                        operation.key(),
                        decision.local_artifact.key(),
                        decision.review_capacity_cost,
                        decision.consequence,
                    )
                })
            })
            .collect::<Vec<_>>()
            .join(" | ");
        format!(
            "RELAY-17 BREAKWATER PUBLIC RESOURCE {} @ {} {},{}: {} // exact-phase13-input={} + {} + labor-duty-completed={} + unresolved-load-observed={} // review-bench-capacity={} emergency-authority-ticks={} // available: {} // public allocate|record",
            ACT_TWO_PUBLIC_RESOURCE_CASE_ID,
            mara.name,
            BREAKWATER_FORUM.coord.x,
            BREAKWATER_FORUM.coord.y,
            ACT_TWO_PUBLIC_RESOURCE_CASE,
            labor_operation.key(),
            labor_artifact.key(),
            self.act_two_labor_duty_completed,
            self.act_two_unresolved_load_observed,
            self.faction(FactionId::ReviewBench).capacity,
            self.act_two_emergency_authority_ticks,
            options,
        )
    }

    pub fn public_resource_result_summary(&self) -> Option<String> {
        Some(format!(
            "BREAKWATER PUBLIC RESOURCE RESULT: case={} operation={} phase13-operation={} phase13-artifact={} local-artifact={} review-bench-capacity-remaining={} public-allocation-completed={} public-accountability-observed={} labor-duty-completed={} unresolved-load-observed={} emergency-authority-ticks={}",
            ACT_TWO_PUBLIC_RESOURCE_CASE_ID,
            self.act_two_public_resource_operation?.key(),
            self.act_two_labor_settlement_operation?.key(),
            self.act_two_labor_settlement_artifact?.key(),
            self.act_two_public_resource_artifact?.key(),
            self.faction(FactionId::ReviewBench).capacity,
            self.act_two_public_resource_allocation_completed,
            self.act_two_public_accountability_observed,
            self.act_two_labor_duty_completed,
            self.act_two_unresolved_load_observed,
            self.act_two_emergency_authority_ticks,
        ))
    }

    pub fn breakwater_actor_reaction(&self) -> &'static str {
        match (self.act_two_alignment, self.phase_three_resolution) {
            (
                Some(ActTwoAlignmentId::HarborLed),
                Some(PhaseThreeResolutionId::MutualCapacityReserve),
            ) => "Harbor's accumulated trust made worker-controlled capacity politically credible; Tidegate used that leverage without dissolving the emergency lane, so Mara asks whether the public ledger can audit both bargaining power and the lane's remaining obligations.",
            (
                Some(ActTwoAlignmentId::HarborLed),
                Some(PhaseThreeResolutionId::SunsetInteroperableWaiver),
            ) => "Harbor still carries the stronger civic mandate, but Tidegate spent Meshwright capacity on a temporary interoperability exception; Mara treats the mismatch as evidence that popular legitimacy and technical necessity can point through different institutions.",
            (
                Some(ActTwoAlignmentId::CharterLed),
                Some(PhaseThreeResolutionId::MutualCapacityReserve),
            ) => "Charter's accumulated trust came from an exercised refusal path, yet Tidegate later spent coalition capacity on a shared reserve; Mara asks whether voluntary exit remains meaningful when emergency interdependence requires collective infrastructure.",
            (
                Some(ActTwoAlignmentId::CharterLed),
                Some(PhaseThreeResolutionId::SunsetInteroperableWaiver),
            ) => "Charter's exercised refusal and Tidegate's temporary interoperable waiver point in the same plural-provider direction; Mara therefore focuses on the harder consequence: whether a successful exception will really sunset once it becomes convenient.",
            _ => "Breakwater has no complete downstream record yet; finish one Tidegate settlement before drawing Act-II consequences.",
        }
    }

    pub fn sites_summary(&self) -> String {
        let registry = campaign_location(CampaignLocationId::ContractRegistry);
        let cell = campaign_location(CampaignLocationId::HarborStudyCell);
        let annex = ACT_ONE_SITES[0];
        let freehouse = ACT_ONE_SITES[1];
        format!(
            "STORY SITES: {}@{},{} | Public Key Lab@{},{} | {}@{},{} | {}@{},{} | {}@{},{} | {}@{},{} | {}@{},{}",
            registry.id.key(),
            registry.coord.x,
            registry.coord.y,
            PUBLIC_KEY_LAB_COORD.x,
            PUBLIC_KEY_LAB_COORD.y,
            cell.id.key(),
            cell.coord.x,
            cell.coord.y,
            annex.id.key(),
            annex.coord.x,
            annex.coord.y,
            freehouse.id.key(),
            freehouse.coord.x,
            freehouse.coord.y,
            TIDEGATE_SWITCHYARD.id.key(),
            TIDEGATE_SWITCHYARD.coord.x,
            TIDEGATE_SWITCHYARD.coord.y,
            BREAKWATER_FORUM.id.key(),
            BREAKWATER_FORUM.coord.x,
            BREAKWATER_FORUM.coord.y,
        )
    }

    pub fn people_summary(&self) -> String {
        let mut people = NAMED_ACTORS
            .iter()
            .map(|actor| {
                format!(
                    "{} [{}] @{},{} affiliation={} role={}",
                    actor.id.key(),
                    actor.name,
                    actor.location.coord().x,
                    actor.location.coord().y,
                    actor.affiliation.key(),
                    actor.role,
                )
            })
            .collect::<Vec<_>>();
        people.extend(POST_ACT_ONE_ACTORS.iter().map(|actor| {
            format!(
                "{} [{}] @{},{} affiliation={} role={}",
                actor.id.key(),
                actor.name,
                TIDEGATE_SWITCHYARD.coord.x,
                TIDEGATE_SWITCHYARD.coord.y,
                actor.affiliation.key(),
                actor.role,
            )
        }));
        people.extend(ACT_TWO_ACTORS.iter().map(|actor| {
            format!(
                "{} [{}] @{},{} affiliation={} role={}",
                actor.id.key(),
                actor.name,
                BREAKWATER_FORUM.coord.x,
                BREAKWATER_FORUM.coord.y,
                actor.affiliation.key(),
                actor.role,
            )
        }));
        people.join(" | ")
    }

    pub fn breakwater_consequence_summary(&self) -> String {
        let branch = self.branch.map(ActOneBranchId::key).unwrap_or("none");
        let alignment = self
            .act_two_alignment
            .map(ActTwoAlignmentId::key)
            .unwrap_or("not-recorded");
        let compact = self
            .branch_contract_state()
            .map(VoluntaryContractState::label)
            .unwrap_or("not-decided");
        let tidegate = self
            .phase_three_resolution
            .map(PhaseThreeResolutionId::key)
            .unwrap_or("none");
        format!(
            "BREAKWATER CONSEQUENCE: registry-scope=credential-authenticity-not-eligibility branch={} civic-alignment={} branch-compact={} tidegate={} relief-capacity={} action-window={} exception-ticks={}",
            branch,
            alignment,
            compact,
            tidegate,
            self.phase_three_relief_capacity,
            self.phase_three_collective_action_window,
            self.phase_three_exception_ticks,
        )
    }

    pub fn breakwater_review_summary(&self) -> String {
        let choices = ACT_TWO_REVIEW_CHOICES
            .iter()
            .map(|choice| format!("{}={}", choice.id.key(), choice.label))
            .collect::<Vec<_>>()
            .join(" | ");
        format!(
            "ORDINARY REVIEW @ {}: prior branch, exercised compact decision, civic tendency, and Tidegate settlement remain evidence rather than a morality score // choices: {}",
            BREAKWATER_FORUM.id.key(),
            choices,
        )
    }

    pub fn voluntary_contract_summary(&self) -> String {
        VOLUNTARY_CONTRACTS
            .iter()
            .map(|contract| {
                format!(
                    "{}={} benefit={} refusal={:?}",
                    contract.id.key(),
                    self.voluntary_contract_state(contract.id).label(),
                    contract.service_or_benefit,
                    contract.refusal,
                )
            })
            .collect::<Vec<_>>()
            .join(" | ")
    }

    pub fn dialogue_summary(&self) -> String {
        let choices = REGISTRY_DIALOGUE
            .choices
            .iter()
            .map(|choice| format!("{}={}", choice.id.key(), choice.label))
            .collect::<Vec<_>>()
            .join(" | ");
        format!(
            "ARGUMENT NODE {} speaker={} claim={} // {} // choices: {}",
            REGISTRY_DIALOGUE.id.key(),
            REGISTRY_DIALOGUE.speaker.key(),
            REGISTRY_DIALOGUE.claim,
            REGISTRY_DIALOGUE.prompt,
            choices,
        )
    }

    pub fn phase_three_scope_dialogue_summary(&self) -> String {
        let choices = PHASE_THREE_SCOPE_DIALOGUE
            .choices
            .iter()
            .map(|choice| format!("{}={}", choice.id.key(), choice.label))
            .collect::<Vec<_>>()
            .join(" | ");
        format!(
            "ARGUMENT NODE {} speaker={} claim={} // premises=[{}] // evidence=[{}] // {} // choices: {}",
            PHASE_THREE_SCOPE_DIALOGUE.id,
            PHASE_THREE_SCOPE_DIALOGUE.speaker.key(),
            PHASE_THREE_SCOPE_DIALOGUE.claim,
            PHASE_THREE_SCOPE_DIALOGUE.premises.join("; "),
            PHASE_THREE_SCOPE_DIALOGUE
                .evidence
                .iter()
                .map(|evidence| evidence.key())
                .collect::<Vec<_>>()
                .join(","),
            PHASE_THREE_SCOPE_DIALOGUE.prompt,
            choices,
        )
    }

    pub fn phase_three_bargain_dialogue_summary(&self) -> String {
        let choices = PHASE_THREE_BARGAIN_DIALOGUE
            .choices
            .iter()
            .map(|choice| format!("{}={}", choice.id.key(), choice.label))
            .collect::<Vec<_>>()
            .join(" | ");
        format!(
            "BARGAIN NODE {} speaker={} claim={} // premises=[{}] // evidence=[{}] // {} // choices: {}",
            PHASE_THREE_BARGAIN_DIALOGUE.id,
            PHASE_THREE_BARGAIN_DIALOGUE.speaker.key(),
            PHASE_THREE_BARGAIN_DIALOGUE.claim,
            PHASE_THREE_BARGAIN_DIALOGUE.premises.join("; "),
            PHASE_THREE_BARGAIN_DIALOGUE
                .evidence
                .iter()
                .map(|evidence| evidence.key())
                .collect::<Vec<_>>()
                .join(","),
            PHASE_THREE_BARGAIN_DIALOGUE.prompt,
            choices,
        )
    }

    pub fn contract_detail(&self, contract: CampaignContractId) -> String {
        let definition = match contract {
            CampaignContractId::BasicAccess => BASIC_ACCESS_CONTRACT,
        };
        format!(
            "CONTRACT {} [{}]: issuer={} // terms={} // context={} // state={}",
            definition.id.key(),
            definition.title,
            definition.issuer,
            definition.terms,
            definition.policy_context,
            self.contract_state.label()
        )
    }

    pub fn evidence_summary(&self) -> String {
        format!(
            "EVIDENCE BOARD: {}={} signer={} fingerprint={} // authenticity can be verified; legitimacy remains a separate question",
            EXCEPTION_NOTICE_07.id.key(),
            self.evidence_state.label(),
            EXCEPTION_NOTICE_07.signer,
            EXCEPTION_NOTICE_07.fingerprint
        )
    }

    pub fn faction_summary(&self) -> String {
        let standings = FactionId::ALL
            .iter()
            .map(|faction| {
                let standing = self.faction(*faction);
                format!(
                    "{} trust={} coalition={} capacity={}",
                    faction.key(),
                    standing.trust_basis_points,
                    standing.coalition_member,
                    standing.capacity,
                )
            })
            .collect::<Vec<_>>()
            .join(" | ");
        let motives = FactionId::ALL
            .iter()
            .map(|faction| format!("{}={}", faction.label(), faction.motive()))
            .collect::<Vec<_>>()
            .join("; ");
        format!("{standings} || MOTIVES: {motives}")
    }

    pub fn inspect_contract(
        &mut self,
        actor: &str,
        coord: Coord,
        contract: CampaignContractId,
    ) -> Result<bool, CampaignError> {
        ensure_location(coord, CampaignLocationId::ContractRegistry)?;
        if self.contract_state != ContractState::Unseen {
            return Ok(false);
        }
        self.commit(
            actor,
            coord,
            CampaignEventKind::ContractInspected { contract },
        )?;
        Ok(true)
    }

    pub fn sign_contract(
        &mut self,
        actor: &str,
        coord: Coord,
        contract: CampaignContractId,
    ) -> Result<(), CampaignError> {
        self.commit(actor, coord, CampaignEventKind::ContractSigned { contract })
    }

    pub fn classify_inference(
        &mut self,
        actor: &str,
        coord: Coord,
        argument: ArgumentId,
        verdict: InferenceVerdict,
    ) -> Result<(), CampaignError> {
        if verdict != InferenceVerdict::Invalid {
            return Err(CampaignError::IncorrectVerdict { argument, verdict });
        }
        self.commit(
            actor,
            coord,
            CampaignEventKind::InferenceClassified { argument, verdict },
        )
    }

    pub fn verify_evidence(
        &mut self,
        actor: &str,
        coord: Coord,
        evidence: EvidenceId,
    ) -> Result<(), CampaignError> {
        self.commit(
            actor,
            coord,
            CampaignEventKind::EvidenceVerified { evidence },
        )
    }

    pub fn present_evidence(
        &mut self,
        actor: &str,
        coord: Coord,
        evidence: EvidenceId,
    ) -> Result<(), CampaignError> {
        self.commit(
            actor,
            coord,
            CampaignEventKind::EvidencePresented {
                evidence,
                faction: FactionId::HarborMutual,
            },
        )
    }

    pub fn meet_actor(
        &mut self,
        actor_id: NamedActorId,
        actor: &str,
        coord: Coord,
    ) -> Result<bool, CampaignError> {
        if actor_id != NamedActorId::MiraVoss {
            return Err(CampaignError::State(
                "only Mira Voss opens the second campaign segment; other actors become actionable later",
            ));
        }
        if self.mira_met {
            return Ok(false);
        }
        self.commit(
            actor,
            coord,
            CampaignEventKind::ActorMet { actor: actor_id },
        )?;
        Ok(true)
    }

    pub fn resolve_registry_dialogue(
        &mut self,
        actor: &str,
        coord: Coord,
        choice: DialogueChoiceId,
    ) -> Result<(), CampaignError> {
        if !dialogue_choice(choice).advances {
            return Err(CampaignError::IncorrectDialogueChoice(choice));
        }
        self.commit(
            actor,
            coord,
            CampaignEventKind::DialogueResolved {
                node: DialogueNodeId::RegistryEfficiencyScope,
                choice,
            },
        )
    }

    pub fn record_knowledge_gate(
        &mut self,
        actor: &str,
        coord: Coord,
        learning_event_sequence: u64,
    ) -> Result<(), CampaignError> {
        self.commit(
            actor,
            coord,
            CampaignEventKind::KnowledgeGateRecorded {
                actor: NamedActorId::JunPark,
                learning_event_sequence,
            },
        )
    }

    pub fn inspect_voluntary_contract(
        &mut self,
        actor: &str,
        coord: Coord,
        contract: ActOneContractId,
    ) -> Result<bool, CampaignError> {
        if self.voluntary_contract_state(contract) != VoluntaryContractState::Unseen {
            return Ok(false);
        }
        self.commit(
            actor,
            coord,
            CampaignEventKind::VoluntaryContractInspected { contract },
        )?;
        Ok(true)
    }

    pub fn decide_voluntary_contract(
        &mut self,
        actor: &str,
        coord: Coord,
        contract: ActOneContractId,
        decision: VoluntaryContractDecision,
    ) -> Result<(), CampaignError> {
        self.commit(
            actor,
            coord,
            CampaignEventKind::VoluntaryContractDecided { contract, decision },
        )
    }

    pub fn commit_branch(
        &mut self,
        actor: &str,
        coord: Coord,
        branch: ActOneBranchId,
    ) -> Result<RewardDef, CampaignError> {
        self.commit(actor, coord, CampaignEventKind::BranchCommitted { branch })?;
        Ok(branch_definition(branch).reward)
    }

    pub fn enter_post_act_one(
        &mut self,
        actor_id: PostActOneActorId,
        actor: &str,
        coord: Coord,
    ) -> Result<bool, CampaignError> {
        if actor_id != PostActOneActorId::RafiSoren {
            return Err(CampaignError::State(
                "Rafi Soren opens the Tidegate emergency-scope dispute",
            ));
        }
        if self.post_act_one_entered {
            return Ok(false);
        }
        self.commit(
            actor,
            coord,
            CampaignEventKind::PostActOneEntered { actor: actor_id },
        )?;
        Ok(true)
    }

    pub fn resolve_phase_three_scope(
        &mut self,
        actor: &str,
        coord: Coord,
        choice: PhaseThreeScopeChoiceId,
    ) -> Result<(), CampaignError> {
        if !phase_three_scope_choice(choice).advances {
            return Err(CampaignError::IncorrectPhaseThreeScopeChoice(choice));
        }
        self.commit(
            actor,
            coord,
            CampaignEventKind::PostActOneScopeResolved { choice },
        )
    }

    pub fn resolve_phase_three_bargain(
        &mut self,
        actor: &str,
        coord: Coord,
        choice: PhaseThreeBargainChoiceId,
    ) -> Result<PhaseThreeResolutionId, CampaignError> {
        let resolution = phase_three_bargain_choice(choice)
            .resolution
            .ok_or(CampaignError::IncorrectPhaseThreeBargainChoice(choice))?;
        self.commit(
            actor,
            coord,
            CampaignEventKind::PostActOneResolutionCommitted { resolution },
        )?;
        Ok(resolution)
    }

    pub fn enter_act_two(
        &mut self,
        actor_id: ActTwoActorId,
        actor: &str,
        coord: Coord,
    ) -> Result<bool, CampaignError> {
        if actor_id != ActTwoActorId::MaraKeene {
            return Err(CampaignError::State(
                "Mara Keene opens the Breakwater ordinary-review segment",
            ));
        }
        if self.act_two_entered {
            return Ok(false);
        }
        self.commit(
            actor,
            coord,
            CampaignEventKind::ActTwoEntered { actor: actor_id },
        )?;
        Ok(true)
    }

    pub fn commit_act_two_review(
        &mut self,
        actor: &str,
        coord: Coord,
        choice: ActTwoReviewChoiceId,
    ) -> Result<(), CampaignError> {
        self.commit(
            actor,
            coord,
            CampaignEventKind::ActTwoReviewCommitted { choice },
        )
    }

    pub fn record_act_two_knowledge_receipt(
        &mut self,
        actor: &str,
        coord: Coord,
        learning_events: &[LearningEvent],
    ) -> Result<CampaignKnowledgeReceipt, CampaignError> {
        let final_event = learning_events
            .last()
            .ok_or(CampaignError::LearningReceipt(
                "institutional receipt requires retained canonical learning provenance",
            ))?;
        let receipt = CampaignKnowledgeReceipt {
            id: CampaignKnowledgeReceiptId::InstitutionalReasoning,
            learning_event_sequence: final_event.event_sequence,
            mastery_node: INSTITUTIONAL_REASONED_AUTHORITY,
        };
        let event = CampaignEvent {
            event_sequence: self.last_event_sequence.saturating_add(1),
            actor: actor.to_string(),
            actor_coord: coord,
            kind: CampaignEventKind::ActTwoKnowledgeReceiptRecorded { receipt },
        };
        self.apply_event_with_learning(&event, learning_events)?;
        Ok(receipt)
    }

    pub fn commit_act_two_institutional_decision(
        &mut self,
        actor: &str,
        coord: Coord,
        choice: ActTwoInstitutionalChoiceId,
        learning_events: &[LearningEvent],
    ) -> Result<(), CampaignError> {
        let receipt = self
            .act_two_knowledge_receipt
            .ok_or(CampaignError::LearningReceipt(
                "later institutional branch requires the canonical institutional reasoning receipt",
            ))?;
        let event = CampaignEvent {
            event_sequence: self.last_event_sequence.saturating_add(1),
            actor: actor.to_string(),
            actor_coord: coord,
            kind: CampaignEventKind::ActTwoInstitutionalDecisionCommitted { choice, receipt },
        };
        self.apply_event_with_learning(&event, learning_events)
    }

    pub fn complete_act_two_public_reasoning(
        &mut self,
        actor: &str,
        coord: Coord,
        operation: ActTwoPublicReasoningOperationId,
        learning_events: &[LearningEvent],
    ) -> Result<(), CampaignError> {
        let input = self.phase18_authority_input()?;
        let phase13 = input.phase17.phase16.phase15.phase14.phase13;
        let phase14 = input.phase17.phase16.phase15.phase14;
        let phase15 = input.phase17.phase16.phase15;
        let phase16 = input.phase17.phase16;
        let phase17 = input.phase17;
        let event = CampaignEvent {
            event_sequence: self.last_event_sequence.saturating_add(1),
            actor: actor.to_string(),
            actor_coord: coord,
            kind: CampaignEventKind::ActTwoPublicReasoningAcknowledged {
                institutional_choice: phase13.institutional_choice,
                handoff_disposition: phase13.handoff_disposition,
                handoff_mechanism: phase13.handoff_mechanism,
                historical_service_state: phase13.historical_service_state,
                hearing_remedy: phase13.hearing_remedy,
                aftermath_service_state: phase13.aftermath_service_state,
                recovery_state: phase13.recovery_state,
                implementation_operation: phase13.implementation_operation,
                implementation_artifact: phase13.implementation_artifact,
                counterparty_response: phase13.counterparty_response,
                counterparty_artifact: phase13.counterparty_artifact,
                downstream_operation: phase13.downstream_operation,
                downstream_artifact: phase13.downstream_artifact,
                civic_operation: phase13.civic_operation,
                civic_artifact: phase13.civic_artifact,
                labor_operation: phase13.labor_operation,
                labor_artifact: phase13.labor_artifact,
                labor_duty_completed: phase13.labor_duty_completed,
                unresolved_load_observed: phase13.unresolved_load_observed,
                public_operation: phase14.public_operation,
                public_artifact: phase14.public_artifact,
                public_allocation_completed: phase14.public_allocation_completed,
                public_accountability_observed: phase14.public_accountability_observed,
                docket_operation: phase15.docket_operation,
                docket_artifact: phase15.docket_artifact,
                docket_review_admitted: phase15.docket_review_admitted,
                docket_accountability_recorded: phase15.docket_accountability_recorded,
                public_notice_operation: phase16.public_notice_operation,
                public_notice_artifact: phase16.public_notice_artifact,
                review_notice_published: phase16.review_notice_published,
                accountability_index_published: phase16.accountability_index_published,
                public_visibility_recorded: phase16.public_visibility_recorded,
                civic_watch_operation: phase17.civic_watch_operation,
                civic_watch_artifact: phase17.civic_watch_artifact,
                review_watch_completed: phase17.review_watch_completed,
                accountability_watch_completed: phase17.accountability_watch_completed,
                civic_readership_visible: phase17.civic_readership_visible,
                annotation_actor: NamedActorId::SableQuine,
                annotation_operation: input.annotation_operation,
                annotation_artifact: input.annotation_artifact,
                review_annotation_completed: input.review_annotation_completed,
                accountability_annotation_completed: input.accountability_annotation_completed,
                cross_tendency_public_discourse_visible: input
                    .cross_tendency_public_discourse_visible,
                reasoning_actor: PostActOneActorId::RafiSoren,
                operation,
                receipt: phase13.receipt,
            },
        };
        self.apply_event_with_learning(&event, learning_events)
    }

    pub fn complete_act_two_public_answerability(
        &mut self,
        actor: &str,
        coord: Coord,
        operation: ActTwoPublicAnswerabilityOperationId,
        learning_events: &[LearningEvent],
    ) -> Result<(), CampaignError> {
        let input = self.phase19_authority_input()?;
        let phase18 = input.phase18;
        let phase17 = phase18.phase17;
        let phase16 = phase17.phase16;
        let phase15 = phase16.phase15;
        let phase14 = phase15.phase14;
        let phase13 = phase14.phase13;
        let event = CampaignEvent {
            event_sequence: self.last_event_sequence.saturating_add(1),
            actor: actor.to_string(),
            actor_coord: coord,
            kind: CampaignEventKind::ActTwoPublicAnswerabilityResponded {
                institutional_choice: phase13.institutional_choice,
                handoff_disposition: phase13.handoff_disposition,
                handoff_mechanism: phase13.handoff_mechanism,
                historical_service_state: phase13.historical_service_state,
                hearing_remedy: phase13.hearing_remedy,
                aftermath_service_state: phase13.aftermath_service_state,
                recovery_state: phase13.recovery_state,
                implementation_operation: phase13.implementation_operation,
                implementation_artifact: phase13.implementation_artifact,
                counterparty_response: phase13.counterparty_response,
                counterparty_artifact: phase13.counterparty_artifact,
                downstream_operation: phase13.downstream_operation,
                downstream_artifact: phase13.downstream_artifact,
                civic_operation: phase13.civic_operation,
                civic_artifact: phase13.civic_artifact,
                labor_operation: phase13.labor_operation,
                labor_artifact: phase13.labor_artifact,
                labor_duty_completed: phase13.labor_duty_completed,
                unresolved_load_observed: phase13.unresolved_load_observed,
                public_operation: phase14.public_operation,
                public_artifact: phase14.public_artifact,
                public_allocation_completed: phase14.public_allocation_completed,
                public_accountability_observed: phase14.public_accountability_observed,
                docket_operation: phase15.docket_operation,
                docket_artifact: phase15.docket_artifact,
                docket_review_admitted: phase15.docket_review_admitted,
                docket_accountability_recorded: phase15.docket_accountability_recorded,
                public_notice_operation: phase16.public_notice_operation,
                public_notice_artifact: phase16.public_notice_artifact,
                review_notice_published: phase16.review_notice_published,
                accountability_index_published: phase16.accountability_index_published,
                public_visibility_recorded: phase16.public_visibility_recorded,
                civic_watch_operation: phase17.civic_watch_operation,
                civic_watch_artifact: phase17.civic_watch_artifact,
                review_watch_completed: phase17.review_watch_completed,
                accountability_watch_completed: phase17.accountability_watch_completed,
                civic_readership_visible: phase17.civic_readership_visible,
                annotation_actor: NamedActorId::SableQuine,
                annotation_operation: phase18.annotation_operation,
                annotation_artifact: phase18.annotation_artifact,
                review_annotation_completed: phase18.review_annotation_completed,
                accountability_annotation_completed: phase18.accountability_annotation_completed,
                cross_tendency_public_discourse_visible: phase18
                    .cross_tendency_public_discourse_visible,
                reasoning_actor: PostActOneActorId::RafiSoren,
                reasoning_operation: input.reasoning_operation,
                reasoning_artifact: input.reasoning_artifact,
                review_contestability_acknowledged: input.review_contestability_acknowledged,
                accountability_dissent_registered: input.accountability_dissent_registered,
                public_reasoning_visible: input.public_reasoning_visible,
                response_actor: NamedActorId::ImaniCross,
                operation,
                receipt: phase13.receipt,
            },
        };
        self.apply_event_with_learning(&event, learning_events)
    }

    pub fn complete_act_two_civic_synthesis(
        &mut self,
        actor: &str,
        coord: Coord,
        operation: ActTwoCivicSynthesisOperationId,
        learning_events: &[LearningEvent],
    ) -> Result<(), CampaignError> {
        let input = self.phase20_authority_input()?;
        let phase19 = input.phase19;
        let phase18 = phase19.phase18;
        let phase17 = phase18.phase17;
        let phase16 = phase17.phase16;
        let phase15 = phase16.phase15;
        let phase14 = phase15.phase14;
        let phase13 = phase14.phase13;
        let event = CampaignEvent {
            event_sequence: self.last_event_sequence.saturating_add(1),
            actor: actor.to_string(),
            actor_coord: coord,
            kind: CampaignEventKind::ActTwoCivicSynthesisRecorded {
                institutional_choice: phase13.institutional_choice,
                handoff_disposition: phase13.handoff_disposition,
                handoff_mechanism: phase13.handoff_mechanism,
                historical_service_state: phase13.historical_service_state,
                hearing_remedy: phase13.hearing_remedy,
                aftermath_service_state: phase13.aftermath_service_state,
                recovery_state: phase13.recovery_state,
                implementation_operation: phase13.implementation_operation,
                implementation_artifact: phase13.implementation_artifact,
                counterparty_response: phase13.counterparty_response,
                counterparty_artifact: phase13.counterparty_artifact,
                downstream_operation: phase13.downstream_operation,
                downstream_artifact: phase13.downstream_artifact,
                civic_operation: phase13.civic_operation,
                civic_artifact: phase13.civic_artifact,
                labor_operation: phase13.labor_operation,
                labor_artifact: phase13.labor_artifact,
                labor_duty_completed: phase13.labor_duty_completed,
                unresolved_load_observed: phase13.unresolved_load_observed,
                public_operation: phase14.public_operation,
                public_artifact: phase14.public_artifact,
                public_allocation_completed: phase14.public_allocation_completed,
                public_accountability_observed: phase14.public_accountability_observed,
                docket_operation: phase15.docket_operation,
                docket_artifact: phase15.docket_artifact,
                docket_review_admitted: phase15.docket_review_admitted,
                docket_accountability_recorded: phase15.docket_accountability_recorded,
                public_notice_operation: phase16.public_notice_operation,
                public_notice_artifact: phase16.public_notice_artifact,
                review_notice_published: phase16.review_notice_published,
                accountability_index_published: phase16.accountability_index_published,
                public_visibility_recorded: phase16.public_visibility_recorded,
                civic_watch_operation: phase17.civic_watch_operation,
                civic_watch_artifact: phase17.civic_watch_artifact,
                review_watch_completed: phase17.review_watch_completed,
                accountability_watch_completed: phase17.accountability_watch_completed,
                civic_readership_visible: phase17.civic_readership_visible,
                annotation_actor: NamedActorId::SableQuine,
                annotation_operation: phase18.annotation_operation,
                annotation_artifact: phase18.annotation_artifact,
                review_annotation_completed: phase18.review_annotation_completed,
                accountability_annotation_completed: phase18.accountability_annotation_completed,
                cross_tendency_public_discourse_visible: phase18
                    .cross_tendency_public_discourse_visible,
                reasoning_actor: PostActOneActorId::RafiSoren,
                reasoning_operation: phase19.reasoning_operation,
                reasoning_artifact: phase19.reasoning_artifact,
                review_contestability_acknowledged: phase19.review_contestability_acknowledged,
                accountability_dissent_registered: phase19.accountability_dissent_registered,
                public_reasoning_visible: phase19.public_reasoning_visible,
                response_actor: NamedActorId::ImaniCross,
                answerability_operation: input.answerability_operation,
                answerability_artifact: input.answerability_artifact,
                review_answerability_replied: input.review_answerability_replied,
                dissent_civic_memory_recorded: input.dissent_civic_memory_recorded,
                public_answerability_visible: input.public_answerability_visible,
                synthesis_actor: ActTwoActorId::MaraKeene,
                operation,
                receipt: phase13.receipt,
            },
        };
        self.apply_event_with_learning(&event, learning_events)
    }

    pub fn complete_act_two_public_notice_consequence(
        &mut self,
        actor: &str,
        coord: Coord,
        operation: ActTwoPublicNoticeOperationId,
        learning_events: &[LearningEvent],
    ) -> Result<(), CampaignError> {
        let input = self.phase15_authority_input()?;
        let phase13 = input.phase14.phase13;
        let event = CampaignEvent {
            event_sequence: self.last_event_sequence.saturating_add(1),
            actor: actor.to_string(),
            actor_coord: coord,
            kind: CampaignEventKind::ActTwoPublicNoticeConsequenceCompleted {
                institutional_choice: phase13.institutional_choice,
                handoff_disposition: phase13.handoff_disposition,
                handoff_mechanism: phase13.handoff_mechanism,
                historical_service_state: phase13.historical_service_state,
                hearing_remedy: phase13.hearing_remedy,
                aftermath_service_state: phase13.aftermath_service_state,
                recovery_state: phase13.recovery_state,
                implementation_operation: phase13.implementation_operation,
                implementation_artifact: phase13.implementation_artifact,
                counterparty_response: phase13.counterparty_response,
                counterparty_artifact: phase13.counterparty_artifact,
                downstream_operation: phase13.downstream_operation,
                downstream_artifact: phase13.downstream_artifact,
                civic_operation: phase13.civic_operation,
                civic_artifact: phase13.civic_artifact,
                labor_operation: phase13.labor_operation,
                labor_artifact: phase13.labor_artifact,
                labor_duty_completed: phase13.labor_duty_completed,
                unresolved_load_observed: phase13.unresolved_load_observed,
                public_operation: input.phase14.public_operation,
                public_artifact: input.phase14.public_artifact,
                public_allocation_completed: input.phase14.public_allocation_completed,
                public_accountability_observed: input.phase14.public_accountability_observed,
                docket_operation: input.docket_operation,
                docket_artifact: input.docket_artifact,
                docket_review_admitted: input.docket_review_admitted,
                docket_accountability_recorded: input.docket_accountability_recorded,
                public_actor: NamedActorId::JunPark,
                operation,
                receipt: phase13.receipt,
            },
        };
        self.apply_event_with_learning(&event, learning_events)
    }

    pub fn complete_act_two_civic_watch_bulletin(
        &mut self,
        actor: &str,
        coord: Coord,
        operation: ActTwoCivicWatchOperationId,
        learning_events: &[LearningEvent],
    ) -> Result<(), CampaignError> {
        let input = self.phase16_authority_input()?;
        let phase13 = input.phase15.phase14.phase13;
        let event = CampaignEvent {
            event_sequence: self.last_event_sequence.saturating_add(1),
            actor: actor.to_string(),
            actor_coord: coord,
            kind: CampaignEventKind::ActTwoCivicWatchBulletinCompleted {
                institutional_choice: phase13.institutional_choice,
                handoff_disposition: phase13.handoff_disposition,
                handoff_mechanism: phase13.handoff_mechanism,
                historical_service_state: phase13.historical_service_state,
                hearing_remedy: phase13.hearing_remedy,
                aftermath_service_state: phase13.aftermath_service_state,
                recovery_state: phase13.recovery_state,
                implementation_operation: phase13.implementation_operation,
                implementation_artifact: phase13.implementation_artifact,
                counterparty_response: phase13.counterparty_response,
                counterparty_artifact: phase13.counterparty_artifact,
                downstream_operation: phase13.downstream_operation,
                downstream_artifact: phase13.downstream_artifact,
                civic_operation: phase13.civic_operation,
                civic_artifact: phase13.civic_artifact,
                labor_operation: phase13.labor_operation,
                labor_artifact: phase13.labor_artifact,
                labor_duty_completed: phase13.labor_duty_completed,
                unresolved_load_observed: phase13.unresolved_load_observed,
                public_operation: input.phase15.phase14.public_operation,
                public_artifact: input.phase15.phase14.public_artifact,
                public_allocation_completed: input.phase15.phase14.public_allocation_completed,
                public_accountability_observed: input
                    .phase15
                    .phase14
                    .public_accountability_observed,
                docket_operation: input.phase15.docket_operation,
                docket_artifact: input.phase15.docket_artifact,
                docket_review_admitted: input.phase15.docket_review_admitted,
                docket_accountability_recorded: input.phase15.docket_accountability_recorded,
                public_notice_operation: input.public_notice_operation,
                public_notice_artifact: input.public_notice_artifact,
                review_notice_published: input.review_notice_published,
                accountability_index_published: input.accountability_index_published,
                public_visibility_recorded: input.public_visibility_recorded,
                civic_actor: NamedActorId::ImaniCross,
                operation,
                receipt: phase13.receipt,
            },
        };
        self.apply_event_with_learning(&event, learning_events)
    }

    pub fn complete_act_two_public_annotation(
        &mut self,
        actor: &str,
        coord: Coord,
        operation: ActTwoPublicAnnotationOperationId,
        learning_events: &[LearningEvent],
    ) -> Result<(), CampaignError> {
        let input = self.phase17_authority_input()?;
        let phase13 = input.phase16.phase15.phase14.phase13;
        let event = CampaignEvent {
            event_sequence: self.last_event_sequence.saturating_add(1),
            actor: actor.to_string(),
            actor_coord: coord,
            kind: CampaignEventKind::ActTwoPublicAnnotationCompleted {
                institutional_choice: phase13.institutional_choice,
                handoff_disposition: phase13.handoff_disposition,
                handoff_mechanism: phase13.handoff_mechanism,
                historical_service_state: phase13.historical_service_state,
                hearing_remedy: phase13.hearing_remedy,
                aftermath_service_state: phase13.aftermath_service_state,
                recovery_state: phase13.recovery_state,
                implementation_operation: phase13.implementation_operation,
                implementation_artifact: phase13.implementation_artifact,
                counterparty_response: phase13.counterparty_response,
                counterparty_artifact: phase13.counterparty_artifact,
                downstream_operation: phase13.downstream_operation,
                downstream_artifact: phase13.downstream_artifact,
                civic_operation: phase13.civic_operation,
                civic_artifact: phase13.civic_artifact,
                labor_operation: phase13.labor_operation,
                labor_artifact: phase13.labor_artifact,
                labor_duty_completed: phase13.labor_duty_completed,
                unresolved_load_observed: phase13.unresolved_load_observed,
                public_operation: input.phase16.phase15.phase14.public_operation,
                public_artifact: input.phase16.phase15.phase14.public_artifact,
                public_allocation_completed: input
                    .phase16
                    .phase15
                    .phase14
                    .public_allocation_completed,
                public_accountability_observed: input
                    .phase16
                    .phase15
                    .phase14
                    .public_accountability_observed,
                docket_operation: input.phase16.phase15.docket_operation,
                docket_artifact: input.phase16.phase15.docket_artifact,
                docket_review_admitted: input.phase16.phase15.docket_review_admitted,
                docket_accountability_recorded: input
                    .phase16
                    .phase15
                    .docket_accountability_recorded,
                public_notice_operation: input.phase16.public_notice_operation,
                public_notice_artifact: input.phase16.public_notice_artifact,
                review_notice_published: input.phase16.review_notice_published,
                accountability_index_published: input.phase16.accountability_index_published,
                public_visibility_recorded: input.phase16.public_visibility_recorded,
                civic_watch_operation: input.civic_watch_operation,
                civic_watch_artifact: input.civic_watch_artifact,
                review_watch_completed: input.review_watch_completed,
                accountability_watch_completed: input.accountability_watch_completed,
                civic_readership_visible: input.civic_readership_visible,
                annotation_actor: NamedActorId::SableQuine,
                operation,
                receipt: phase13.receipt,
            },
        };
        self.apply_event_with_learning(&event, learning_events)
    }

    pub fn complete_act_two_civic_docket_consequence(
        &mut self,
        actor: &str,
        coord: Coord,
        operation: ActTwoCivicDocketOperationId,
        learning_events: &[LearningEvent],
    ) -> Result<(), CampaignError> {
        let input = self.phase14_authority_input()?;
        let event = CampaignEvent {
            event_sequence: self.last_event_sequence.saturating_add(1),
            actor: actor.to_string(),
            actor_coord: coord,
            kind: CampaignEventKind::ActTwoCivicDocketConsequenceCompleted {
                institutional_choice: input.phase13.institutional_choice,
                handoff_disposition: input.phase13.handoff_disposition,
                handoff_mechanism: input.phase13.handoff_mechanism,
                historical_service_state: input.phase13.historical_service_state,
                hearing_remedy: input.phase13.hearing_remedy,
                aftermath_service_state: input.phase13.aftermath_service_state,
                recovery_state: input.phase13.recovery_state,
                implementation_operation: input.phase13.implementation_operation,
                implementation_artifact: input.phase13.implementation_artifact,
                counterparty_response: input.phase13.counterparty_response,
                counterparty_artifact: input.phase13.counterparty_artifact,
                downstream_operation: input.phase13.downstream_operation,
                downstream_artifact: input.phase13.downstream_artifact,
                civic_operation: input.phase13.civic_operation,
                civic_artifact: input.phase13.civic_artifact,
                labor_operation: input.phase13.labor_operation,
                labor_artifact: input.phase13.labor_artifact,
                labor_duty_completed: input.phase13.labor_duty_completed,
                unresolved_load_observed: input.phase13.unresolved_load_observed,
                public_operation: input.public_operation,
                public_artifact: input.public_artifact,
                public_allocation_completed: input.public_allocation_completed,
                public_accountability_observed: input.public_accountability_observed,
                registry_actor: NamedActorId::MiraVoss,
                operation,
                receipt: input.phase13.receipt,
            },
        };
        self.apply_event_with_learning(&event, learning_events)
    }

    pub fn resolve_act_two_credential_handoff(
        &mut self,
        actor: &str,
        coord: Coord,
        disposition: ActTwoHandoffDispositionId,
        learning_events: &[LearningEvent],
    ) -> Result<(), CampaignError> {
        let institutional_choice =
            self.act_two_institutional_choice
                .ok_or(CampaignError::State(
                    "credential handoff is unreachable before act2.institutional-branch-complete",
                ))?;
        let receipt = self
            .act_two_knowledge_receipt
            .ok_or(CampaignError::LearningReceipt(
                "credential handoff requires the canonical institutional reasoning receipt",
            ))?;
        let decision = act_two_handoff_decision(institutional_choice, disposition);
        let event = CampaignEvent {
            event_sequence: self.last_event_sequence.saturating_add(1),
            actor: actor.to_string(),
            actor_coord: coord,
            kind: CampaignEventKind::ActTwoCredentialHandoffResolved {
                institutional_choice,
                disposition,
                mechanism: decision.mechanism,
                receipt,
            },
        };
        self.apply_event_with_learning(&event, learning_events)
    }

    pub fn resolve_act_two_accountability_hearing(
        &mut self,
        actor: &str,
        coord: Coord,
        remedy: ActTwoHearingRemedyId,
        learning_events: &[LearningEvent],
    ) -> Result<(), CampaignError> {
        let institutional_choice =
            self.act_two_institutional_choice
                .ok_or(CampaignError::State(
                "Relay-17 accountability is unreachable before act2.credential-handoff-complete",
            ))?;
        let handoff_disposition = self
            .act_two_handoff_disposition
            .ok_or(CampaignError::State(
                "Relay-17 accountability requires the authoritative Phase-7 disposition",
            ))?;
        let handoff_mechanism = self.act_two_handoff_mechanism.ok_or(CampaignError::State(
            "Relay-17 accountability requires the authoritative Phase-7 mechanism",
        ))?;
        let prior_service_state = self.act_two_service_continuity.ok_or(CampaignError::State(
            "Relay-17 accountability requires the authoritative Phase-7 service state",
        ))?;
        let receipt = self
            .act_two_knowledge_receipt
            .ok_or(CampaignError::LearningReceipt(
                "Relay-17 accountability requires the canonical institutional reasoning receipt",
            ))?;
        let event = CampaignEvent {
            event_sequence: self.last_event_sequence.saturating_add(1),
            actor: actor.to_string(),
            actor_coord: coord,
            kind: CampaignEventKind::ActTwoAccountabilityHearingResolved {
                institutional_choice,
                handoff_disposition,
                handoff_mechanism,
                prior_service_state,
                remedy,
                receipt,
            },
        };
        self.apply_event_with_learning(&event, learning_events)
    }

    pub fn complete_act_two_implementation_day(
        &mut self,
        actor: &str,
        coord: Coord,
        operation: ActTwoImplementationOperationId,
        learning_events: &[LearningEvent],
    ) -> Result<(), CampaignError> {
        let institutional_choice =
            self.act_two_institutional_choice
                .ok_or(CampaignError::State(
                "Relay-17 implementation is unreachable before act2.relay-accountability-complete",
            ))?;
        let handoff_disposition = self
            .act_two_handoff_disposition
            .ok_or(CampaignError::State(
                "Relay-17 implementation requires the authoritative Phase-7 disposition",
            ))?;
        let handoff_mechanism = self.act_two_handoff_mechanism.ok_or(CampaignError::State(
            "Relay-17 implementation requires the authoritative Phase-7 mechanism",
        ))?;
        let historical_service_state = self
            .act_two_service_continuity
            .ok_or(CampaignError::State(
            "Relay-17 implementation requires the authoritative historical Phase-7 service state",
        ))?;
        let hearing_remedy = self.act_two_hearing_remedy.ok_or(CampaignError::State(
            "Relay-17 implementation requires the authoritative Phase-8 hearing remedy",
        ))?;
        let aftermath_service_state =
            self.act_two_aftermath_service.ok_or(CampaignError::State(
                "Relay-17 implementation requires the authoritative Phase-8 aftermath service",
            ))?;
        let recovery_state = self.act_two_recovery_state.ok_or(CampaignError::State(
            "Relay-17 implementation requires the authoritative Phase-8 recovery state",
        ))?;
        let receipt = self
            .act_two_knowledge_receipt
            .ok_or(CampaignError::LearningReceipt(
                "Relay-17 implementation requires the canonical institutional reasoning receipt",
            ))?;
        let event = CampaignEvent {
            event_sequence: self.last_event_sequence.saturating_add(1),
            actor: actor.to_string(),
            actor_coord: coord,
            kind: CampaignEventKind::ActTwoImplementationDayCompleted {
                institutional_choice,
                handoff_disposition,
                handoff_mechanism,
                historical_service_state,
                hearing_remedy,
                aftermath_service_state,
                recovery_state,
                operation,
                receipt,
            },
        };
        self.apply_event_with_learning(&event, learning_events)
    }

    pub fn resolve_act_two_counterparty_reliance(
        &mut self,
        actor: &str,
        coord: Coord,
        response: ActTwoCounterpartyResponseId,
        learning_events: &[LearningEvent],
    ) -> Result<(), CampaignError> {
        let institutional_choice =
            self.act_two_institutional_choice
                .ok_or(CampaignError::State(
                "counterparty reliance is unreachable before act2.relay-implementation-complete",
            ))?;
        let handoff_disposition = self
            .act_two_handoff_disposition
            .ok_or(CampaignError::State(
                "counterparty reliance requires the authoritative Phase-7 disposition",
            ))?;
        let handoff_mechanism = self.act_two_handoff_mechanism.ok_or(CampaignError::State(
            "counterparty reliance requires the authoritative Phase-7 mechanism",
        ))?;
        let historical_service_state =
            self.act_two_service_continuity.ok_or(CampaignError::State(
                "counterparty reliance requires the authoritative historical Phase-7 service state",
            ))?;
        let hearing_remedy = self.act_two_hearing_remedy.ok_or(CampaignError::State(
            "counterparty reliance requires the authoritative Phase-8 hearing remedy",
        ))?;
        let aftermath_service_state =
            self.act_two_aftermath_service.ok_or(CampaignError::State(
                "counterparty reliance requires the authoritative Phase-8 aftermath service",
            ))?;
        let recovery_state = self.act_two_recovery_state.ok_or(CampaignError::State(
            "counterparty reliance requires the authoritative Phase-8 recovery state",
        ))?;
        let implementation_operation =
            self.act_two_implementation_operation
                .ok_or(CampaignError::State(
                    "counterparty reliance requires the authoritative Phase-9 operation",
                ))?;
        let implementation_artifact =
            self.act_two_implementation_artifact
                .ok_or(CampaignError::State(
                    "counterparty reliance requires the authoritative Phase-9 artifact",
                ))?;
        let receipt = self
            .act_two_knowledge_receipt
            .ok_or(CampaignError::LearningReceipt(
                "counterparty reliance requires the canonical institutional reasoning receipt",
            ))?;
        let event = CampaignEvent {
            event_sequence: self.last_event_sequence.saturating_add(1),
            actor: actor.to_string(),
            actor_coord: coord,
            kind: CampaignEventKind::ActTwoCounterpartyRelianceResolved {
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
            },
        };
        self.apply_event_with_learning(&event, learning_events)
    }

    pub fn complete_act_two_downstream_obligation(
        &mut self,
        actor: &str,
        coord: Coord,
        operation: ActTwoDownstreamOperationId,
        learning_events: &[LearningEvent],
    ) -> Result<(), CampaignError> {
        let institutional_choice =
            self.act_two_institutional_choice
                .ok_or(CampaignError::State(
                    "Harbor downstream obligation is unreachable before act2.relay-counterparty-reliance-complete",
                ))?;
        let handoff_disposition = self
            .act_two_handoff_disposition
            .ok_or(CampaignError::State(
                "Harbor downstream obligation requires the authoritative Phase-7 disposition",
            ))?;
        let handoff_mechanism = self.act_two_handoff_mechanism.ok_or(CampaignError::State(
            "Harbor downstream obligation requires the authoritative Phase-7 mechanism",
        ))?;
        let historical_service_state =
            self.act_two_service_continuity.ok_or(CampaignError::State(
                "Harbor downstream obligation requires the authoritative historical Phase-7 service state",
            ))?;
        let hearing_remedy = self.act_two_hearing_remedy.ok_or(CampaignError::State(
            "Harbor downstream obligation requires the authoritative Phase-8 hearing remedy",
        ))?;
        let aftermath_service_state =
            self.act_two_aftermath_service.ok_or(CampaignError::State(
                "Harbor downstream obligation requires the authoritative Phase-8 aftermath service",
            ))?;
        let recovery_state = self.act_two_recovery_state.ok_or(CampaignError::State(
            "Harbor downstream obligation requires the authoritative Phase-8 recovery state",
        ))?;
        let implementation_operation =
            self.act_two_implementation_operation
                .ok_or(CampaignError::State(
                    "Harbor downstream obligation requires the authoritative Phase-9 operation",
                ))?;
        let implementation_artifact =
            self.act_two_implementation_artifact
                .ok_or(CampaignError::State(
                    "Harbor downstream obligation requires the authoritative Phase-9 artifact",
                ))?;
        let counterparty_response =
            self.act_two_counterparty_response
                .ok_or(CampaignError::State(
                    "Harbor downstream obligation requires the authoritative Phase-10 response",
                ))?;
        let counterparty_artifact =
            self.act_two_counterparty_artifact
                .ok_or(CampaignError::State(
                "Harbor downstream obligation requires the authoritative Phase-10 local artifact",
            ))?;
        let receipt = self
            .act_two_knowledge_receipt
            .ok_or(CampaignError::LearningReceipt(
            "Harbor downstream obligation requires the canonical institutional reasoning receipt",
        ))?;
        let event = CampaignEvent {
            event_sequence: self.last_event_sequence.saturating_add(1),
            actor: actor.to_string(),
            actor_coord: coord,
            kind: CampaignEventKind::ActTwoDownstreamObligationCompleted {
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
                operation,
                receipt,
            },
        };
        self.apply_event_with_learning(&event, learning_events)
    }

    pub fn complete_act_two_civic_consequence(
        &mut self,
        actor: &str,
        coord: Coord,
        operation: ActTwoCivicConsequenceOperationId,
        learning_events: &[LearningEvent],
    ) -> Result<(), CampaignError> {
        let institutional_choice =
            self.act_two_institutional_choice
                .ok_or(CampaignError::State(
                    "Tidegate civic settlement is unreachable before act2.relay-downstream-obligation-complete",
                ))?;
        let handoff_disposition = self
            .act_two_handoff_disposition
            .ok_or(CampaignError::State(
                "Tidegate civic settlement requires the authoritative Phase-7 disposition",
            ))?;
        let handoff_mechanism = self.act_two_handoff_mechanism.ok_or(CampaignError::State(
            "Tidegate civic settlement requires the authoritative Phase-7 mechanism",
        ))?;
        let historical_service_state = self
            .act_two_service_continuity
            .ok_or(CampaignError::State(
            "Tidegate civic settlement requires the authoritative historical Phase-7 service state",
        ))?;
        let hearing_remedy = self.act_two_hearing_remedy.ok_or(CampaignError::State(
            "Tidegate civic settlement requires the authoritative Phase-8 hearing remedy",
        ))?;
        let aftermath_service_state =
            self.act_two_aftermath_service.ok_or(CampaignError::State(
                "Tidegate civic settlement requires the authoritative Phase-8 aftermath service",
            ))?;
        let recovery_state = self.act_two_recovery_state.ok_or(CampaignError::State(
            "Tidegate civic settlement requires the authoritative Phase-8 recovery state",
        ))?;
        let implementation_operation =
            self.act_two_implementation_operation
                .ok_or(CampaignError::State(
                    "Tidegate civic settlement requires the authoritative Phase-9 operation",
                ))?;
        let implementation_artifact =
            self.act_two_implementation_artifact
                .ok_or(CampaignError::State(
                    "Tidegate civic settlement requires the authoritative Phase-9 artifact",
                ))?;
        let counterparty_response =
            self.act_two_counterparty_response
                .ok_or(CampaignError::State(
                    "Tidegate civic settlement requires the authoritative Phase-10 response",
                ))?;
        let counterparty_artifact =
            self.act_two_counterparty_artifact
                .ok_or(CampaignError::State(
                    "Tidegate civic settlement requires the authoritative Phase-10 local artifact",
                ))?;
        let downstream_operation =
            self.act_two_downstream_operation
                .ok_or(CampaignError::State(
                    "Tidegate civic settlement requires the authoritative Phase-11 operation",
                ))?;
        let downstream_artifact = self
            .act_two_downstream_artifact
            .ok_or(CampaignError::State(
                "Tidegate civic settlement requires the authoritative Phase-11 local artifact",
            ))?;
        let receipt = self
            .act_two_knowledge_receipt
            .ok_or(CampaignError::LearningReceipt(
                "Tidegate civic settlement requires the canonical institutional reasoning receipt",
            ))?;
        let event = CampaignEvent {
            event_sequence: self.last_event_sequence.saturating_add(1),
            actor: actor.to_string(),
            actor_coord: coord,
            kind: CampaignEventKind::ActTwoCivicSettlementCompleted {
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
            },
        };
        self.apply_event_with_learning(&event, learning_events)
    }

    pub fn complete_act_two_labor_settlement(
        &mut self,
        actor: &str,
        coord: Coord,
        operation: ActTwoLaborSettlementOperationId,
        learning_events: &[LearningEvent],
    ) -> Result<(), CampaignError> {
        let institutional_choice = self
            .act_two_institutional_choice
            .ok_or(CampaignError::State(
            "Tidegate labor settlement is unreachable before act2.relay-civic-settlement-complete",
        ))?;
        let handoff_disposition = self
            .act_two_handoff_disposition
            .ok_or(CampaignError::State(
                "Tidegate labor settlement requires the authoritative Phase-7 disposition",
            ))?;
        let handoff_mechanism = self.act_two_handoff_mechanism.ok_or(CampaignError::State(
            "Tidegate labor settlement requires the authoritative Phase-7 mechanism",
        ))?;
        let historical_service_state = self
            .act_two_service_continuity
            .ok_or(CampaignError::State(
            "Tidegate labor settlement requires the authoritative historical Phase-7 service state",
        ))?;
        let hearing_remedy = self.act_two_hearing_remedy.ok_or(CampaignError::State(
            "Tidegate labor settlement requires the authoritative Phase-8 hearing remedy",
        ))?;
        let aftermath_service_state =
            self.act_two_aftermath_service.ok_or(CampaignError::State(
                "Tidegate labor settlement requires the authoritative Phase-8 aftermath service",
            ))?;
        let recovery_state = self.act_two_recovery_state.ok_or(CampaignError::State(
            "Tidegate labor settlement requires the authoritative Phase-8 recovery state",
        ))?;
        let implementation_operation =
            self.act_two_implementation_operation
                .ok_or(CampaignError::State(
                    "Tidegate labor settlement requires the authoritative Phase-9 operation",
                ))?;
        let implementation_artifact =
            self.act_two_implementation_artifact
                .ok_or(CampaignError::State(
                    "Tidegate labor settlement requires the authoritative Phase-9 artifact",
                ))?;
        let counterparty_response =
            self.act_two_counterparty_response
                .ok_or(CampaignError::State(
                    "Tidegate labor settlement requires the authoritative Phase-10 response",
                ))?;
        let counterparty_artifact =
            self.act_two_counterparty_artifact
                .ok_or(CampaignError::State(
                    "Tidegate labor settlement requires the authoritative Phase-10 local artifact",
                ))?;
        let downstream_operation =
            self.act_two_downstream_operation
                .ok_or(CampaignError::State(
                    "Tidegate labor settlement requires the authoritative Phase-11 operation",
                ))?;
        let downstream_artifact = self
            .act_two_downstream_artifact
            .ok_or(CampaignError::State(
                "Tidegate labor settlement requires the authoritative Phase-11 local artifact",
            ))?;
        let civic_operation =
            self.act_two_civic_consequence_operation
                .ok_or(CampaignError::State(
                    "Tidegate labor settlement requires the authoritative Phase-12 operation",
                ))?;
        let civic_artifact =
            self.act_two_civic_consequence_artifact
                .ok_or(CampaignError::State(
                    "Tidegate labor settlement requires the authoritative Phase-12 local artifact",
                ))?;
        let receipt = self
            .act_two_knowledge_receipt
            .ok_or(CampaignError::LearningReceipt(
                "Tidegate labor settlement requires the canonical institutional reasoning receipt",
            ))?;
        let event = CampaignEvent {
            event_sequence: self.last_event_sequence.saturating_add(1),
            actor: actor.to_string(),
            actor_coord: coord,
            kind: CampaignEventKind::ActTwoLaborSettlementCompleted {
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
                civic_operation,
                civic_artifact,
                operation,
                receipt,
            },
        };
        self.apply_event_with_learning(&event, learning_events)
    }

    pub fn complete_act_two_public_resource_consequence(
        &mut self,
        actor: &str,
        coord: Coord,
        operation: ActTwoPublicResourceOperationId,
        learning_events: &[LearningEvent],
    ) -> Result<(), CampaignError> {
        let input = self.phase13_authority_input()?;
        let event = CampaignEvent {
            event_sequence: self.last_event_sequence.saturating_add(1),
            actor: actor.to_string(),
            actor_coord: coord,
            kind: CampaignEventKind::ActTwoPublicResourceConsequenceCompleted {
                institutional_choice: input.institutional_choice,
                handoff_disposition: input.handoff_disposition,
                handoff_mechanism: input.handoff_mechanism,
                historical_service_state: input.historical_service_state,
                hearing_remedy: input.hearing_remedy,
                aftermath_service_state: input.aftermath_service_state,
                recovery_state: input.recovery_state,
                implementation_operation: input.implementation_operation,
                implementation_artifact: input.implementation_artifact,
                counterparty_response: input.counterparty_response,
                counterparty_artifact: input.counterparty_artifact,
                downstream_operation: input.downstream_operation,
                downstream_artifact: input.downstream_artifact,
                civic_operation: input.civic_operation,
                civic_artifact: input.civic_artifact,
                labor_operation: input.labor_operation,
                labor_artifact: input.labor_artifact,
                labor_duty_completed: input.labor_duty_completed,
                unresolved_load_observed: input.unresolved_load_observed,
                civic_actor: ActTwoActorId::MaraKeene,
                operation,
                receipt: input.receipt,
            },
        };
        self.apply_event_with_learning(&event, learning_events)
    }

    pub fn replay(events: &[CampaignEvent]) -> Result<Self, CampaignError> {
        let mut state = Self::starter();
        for event in events {
            state.apply_event(event)?;
        }
        Ok(state)
    }

    pub fn replay_with_learning(
        events: &[CampaignEvent],
        learning_events: &[LearningEvent],
    ) -> Result<Self, CampaignError> {
        let mut state = Self::starter();
        for event in events {
            state.apply_event_with_learning(event, learning_events)?;
        }
        Ok(state)
    }

    pub fn apply_event(&mut self, event: &CampaignEvent) -> Result<(), CampaignError> {
        self.apply_event_with_learning_authority(event, None)
    }

    pub fn apply_event_with_learning(
        &mut self,
        event: &CampaignEvent,
        learning_events: &[LearningEvent],
    ) -> Result<(), CampaignError> {
        self.apply_event_with_learning_authority(event, Some(learning_events))
    }

    fn apply_event_with_learning_authority(
        &mut self,
        event: &CampaignEvent,
        learning_events: Option<&[LearningEvent]>,
    ) -> Result<(), CampaignError> {
        validate_actor(&event.actor)?;
        let expected = self.last_event_sequence.saturating_add(1);
        if event.event_sequence != expected {
            return Err(CampaignError::Sequence {
                expected,
                incoming: event.event_sequence,
            });
        }
        if self.events.len() >= MAX_CAMPAIGN_EVENTS {
            return Err(CampaignError::EventCapacity(MAX_CAMPAIGN_EVENTS));
        }

        let mut next = self.clone();
        match event.kind {
            CampaignEventKind::ContractInspected { contract } => {
                ensure_contract(contract)?;
                ensure_location(event.actor_coord, CampaignLocationId::ContractRegistry)?;
                if next.contract_state != ContractState::Unseen {
                    return Err(CampaignError::State("contract inspection must be first"));
                }
                next.contract_state = ContractState::Inspected;
            }
            CampaignEventKind::ContractSigned { contract } => {
                ensure_contract(contract)?;
                ensure_location(event.actor_coord, CampaignLocationId::ContractRegistry)?;
                if next.contract_state != ContractState::Inspected {
                    return Err(CampaignError::State(
                        "inspect the access contract before signing",
                    ));
                }
                next.contract_state = ContractState::SignedUnderConstraint;
            }
            CampaignEventKind::InferenceClassified { argument, verdict } => {
                ensure_argument(argument)?;
                ensure_location(event.actor_coord, CampaignLocationId::ContractRegistry)?;
                if next.contract_state != ContractState::SignedUnderConstraint {
                    return Err(CampaignError::State(
                        "sign the access contract before challenging its consent claim",
                    ));
                }
                if verdict != InferenceVerdict::Invalid {
                    return Err(CampaignError::IncorrectVerdict { argument, verdict });
                }
                next.contract_state = ContractState::Challenged;
                next.evidence_state = EvidenceState::HeldUnverified;
            }
            CampaignEventKind::EvidenceVerified { evidence } => {
                ensure_evidence(evidence)?;
                ensure_point_radius(event.actor_coord, PUBLIC_KEY_LAB_COORD, "Public Key Lab")?;
                if next.evidence_state != EvidenceState::HeldUnverified {
                    return Err(CampaignError::State(
                        "obtain the exception notice before verification",
                    ));
                }
                next.evidence_state = EvidenceState::Verified;
            }
            CampaignEventKind::EvidencePresented { evidence, faction } => {
                ensure_evidence(evidence)?;
                if faction != FactionId::HarborMutual {
                    return Err(CampaignError::State(
                        "Phase 1 evidence is presented to Harbor Mutual",
                    ));
                }
                ensure_location(event.actor_coord, CampaignLocationId::HarborStudyCell)?;
                if next.evidence_state != EvidenceState::Verified {
                    return Err(CampaignError::State(
                        "verify the exception notice before presenting it",
                    ));
                }
                next.evidence_state = EvidenceState::Presented;
                next.civic_cell_open = true;
                let standing = next
                    .factions
                    .get_mut(&FactionId::HarborMutual)
                    .expect("stable Harbor Mutual standing");
                standing.trust_basis_points = 1_500;
                standing.coalition_member = true;
            }
            CampaignEventKind::ActorMet { actor } => {
                if next.current_objective() != CampaignObjectiveId::FirstContestComplete {
                    return Err(CampaignError::State(
                        "complete the first public contest before opening Registry review",
                    ));
                }
                if actor != NamedActorId::MiraVoss {
                    return Err(CampaignError::State("Mira Voss opens Registry review"));
                }
                let definition = actor_definition(actor);
                ensure_content_location(event.actor_coord, definition.location, definition.name)?;
                next.mira_met = true;
            }
            CampaignEventKind::DialogueResolved { node, choice } => {
                if node != DialogueNodeId::RegistryEfficiencyScope {
                    return Err(CampaignError::State("unknown campaign dialogue node"));
                }
                if !next.mira_met || next.registry_dialogue_resolved {
                    return Err(CampaignError::State(
                        "meet Mira before resolving the Registry scope argument",
                    ));
                }
                if !dialogue_choice(choice).advances {
                    return Err(CampaignError::IncorrectDialogueChoice(choice));
                }
                let definition = actor_definition(NamedActorId::MiraVoss);
                ensure_content_location(event.actor_coord, definition.location, definition.name)?;
                next.registry_dialogue_resolved = true;
            }
            CampaignEventKind::KnowledgeGateRecorded {
                actor,
                learning_event_sequence,
            } => {
                if actor != NamedActorId::JunPark {
                    return Err(CampaignError::State(
                        "Jun Park records the crypto circuit receipt",
                    ));
                }
                if !next.registry_dialogue_resolved
                    || next.knowledge_gate_learning_sequence.is_some()
                {
                    return Err(CampaignError::State(
                        "resolve Registry scope before recording the crypto circuit",
                    ));
                }
                if learning_event_sequence == 0 {
                    return Err(CampaignError::State(
                        "crypto circuit receipt requires a nonzero learning event cursor",
                    ));
                }
                let definition = actor_definition(actor);
                ensure_content_location(event.actor_coord, definition.location, definition.name)?;
                next.knowledge_gate_learning_sequence = Some(learning_event_sequence);
            }
            CampaignEventKind::VoluntaryContractInspected { contract } => {
                if next.knowledge_gate_learning_sequence.is_none() {
                    return Err(CampaignError::State(
                        "complete the RSA/ElGamal/mastery circuit before counter-contract review",
                    ));
                }
                let definition = contract_definition(contract);
                ensure_content_location(
                    event.actor_coord,
                    definition.offered_at,
                    definition.title,
                )?;
                if next.voluntary_contract_state(contract) != VoluntaryContractState::Unseen {
                    return Err(CampaignError::State("voluntary contract already inspected"));
                }
                next.voluntary_contracts
                    .insert(contract, VoluntaryContractState::Inspected);
            }
            CampaignEventKind::VoluntaryContractDecided { contract, decision } => {
                let definition = contract_definition(contract);
                ensure_content_location(
                    event.actor_coord,
                    definition.offered_at,
                    definition.title,
                )?;
                if next.voluntary_contract_state(contract) != VoluntaryContractState::Inspected {
                    return Err(CampaignError::State(
                        "inspect the voluntary contract before accepting or refusing it",
                    ));
                }
                let state = match decision {
                    VoluntaryContractDecision::Accept => VoluntaryContractState::Accepted,
                    VoluntaryContractDecision::Refuse => VoluntaryContractState::Refused,
                };
                next.voluntary_contracts.insert(contract, state);
            }
            CampaignEventKind::BranchCommitted { branch } => {
                if next.branch.is_some() {
                    return Err(CampaignError::State("Act I branch is already committed"));
                }
                let definition = branch_definition(branch);
                ensure_content_location(
                    event.actor_coord,
                    definition.location,
                    definition.id.key(),
                )?;
                if !next.voluntary_contract_state(definition.contract).decided() {
                    return Err(CampaignError::State(
                        "decide the selected branch's voluntary compact before committing",
                    ));
                }
                for effect in definition.effects {
                    let faction = effect.tendency.campaign_faction();
                    let standing = next
                        .factions
                        .get_mut(&faction)
                        .expect("stable Act-I faction standing");
                    standing.trust_basis_points =
                        apply_signed_u16(standing.trust_basis_points, effect.trust_delta, 10_000);
                    standing.capacity = apply_signed_u8(standing.capacity, effect.capacity_delta);
                }
                let coalition = match branch {
                    ActOneBranchId::HarborPublicLedger => FactionId::HarborMutual,
                    ActOneBranchId::CharterCounterCompact => FactionId::CharterLeague,
                };
                next.factions
                    .get_mut(&coalition)
                    .expect("stable branch faction")
                    .coalition_member = true;
                next.branch = Some(branch);
                next.unlock = Some(definition.unlock);
            }
            CampaignEventKind::PostActOneEntered { actor } => {
                if next.branch.is_none() || next.post_act_one_entered {
                    return Err(CampaignError::State(
                        "complete exactly one Act-I branch before entering Tidegate",
                    ));
                }
                if actor != PostActOneActorId::RafiSoren {
                    return Err(CampaignError::State(
                        "Rafi Soren opens the Tidegate emergency-scope dispute",
                    ));
                }
                let definition = post_act_one_actor_definition(actor);
                ensure_point_radius(
                    event.actor_coord,
                    TIDEGATE_SWITCHYARD.coord,
                    definition.name,
                )?;
                next.post_act_one_entered = true;
            }
            CampaignEventKind::PostActOneScopeResolved { choice } => {
                if !next.post_act_one_entered || next.phase_three_scope_resolved {
                    return Err(CampaignError::State(
                        "enter Tidegate before resolving its emergency-scope argument",
                    ));
                }
                if !phase_three_scope_choice(choice).advances {
                    return Err(CampaignError::IncorrectPhaseThreeScopeChoice(choice));
                }
                ensure_point_radius(
                    event.actor_coord,
                    TIDEGATE_SWITCHYARD.coord,
                    TIDEGATE_SWITCHYARD.label,
                )?;
                next.phase_three_scope_resolved = true;
            }
            CampaignEventKind::PostActOneResolutionCommitted { resolution } => {
                if !next.phase_three_scope_resolved || next.phase_three_resolution.is_some() {
                    return Err(CampaignError::State(
                        "resolve the Tidegate emergency-scope argument before one final bargain",
                    ));
                }
                ensure_point_radius(
                    event.actor_coord,
                    TIDEGATE_SWITCHYARD.coord,
                    TIDEGATE_SWITCHYARD.label,
                )?;
                let definition = phase_three_resolution(resolution);
                let (faction, needed) = match definition.capacity_cost {
                    PhaseThreeCapacityCost::ActOneCoalition(needed) => {
                        let faction = match next.branch.expect("Act-I branch required above") {
                            ActOneBranchId::HarborPublicLedger => FactionId::HarborMutual,
                            ActOneBranchId::CharterCounterCompact => FactionId::CharterLeague,
                        };
                        (faction, needed)
                    }
                    PhaseThreeCapacityCost::Meshwrights(needed) => (FactionId::Meshwrights, needed),
                };
                let standing = next
                    .factions
                    .get_mut(&faction)
                    .expect("stable Phase-3 capacity faction");
                if standing.capacity < needed {
                    return Err(CampaignError::CapacityCost {
                        faction,
                        needed,
                        available: standing.capacity,
                    });
                }
                standing.capacity -= needed;
                next.phase_three_resolution = Some(resolution);
                next.phase_three_relief_capacity = definition.relief_capacity;
                next.phase_three_collective_action_window = definition.collective_action_window;
                next.phase_three_exception_ticks = definition.temporary_exception_ticks;
            }
            CampaignEventKind::ActTwoEntered { actor } => {
                if next.phase_three_resolution.is_none() || next.act_two_entered {
                    return Err(CampaignError::State(
                        "complete exactly one Tidegate settlement before entering Breakwater review",
                    ));
                }
                if actor != ActTwoActorId::MaraKeene {
                    return Err(CampaignError::State(
                        "Mara Keene opens the Breakwater ordinary-review segment",
                    ));
                }
                let definition = act_two_actor_definition(actor);
                ensure_point_radius(event.actor_coord, BREAKWATER_FORUM.coord, definition.name)?;

                let harbor = next.faction(FactionId::HarborMutual).trust_basis_points;
                let charter = next.faction(FactionId::CharterLeague).trust_basis_points;
                let alignment = if harbor > charter {
                    ActTwoAlignmentId::HarborLed
                } else if charter > harbor {
                    ActTwoAlignmentId::CharterLed
                } else {
                    match next
                        .branch
                        .expect("Tidegate settlement requires Act-I branch")
                    {
                        ActOneBranchId::HarborPublicLedger => ActTwoAlignmentId::HarborLed,
                        ActOneBranchId::CharterCounterCompact => ActTwoAlignmentId::CharterLed,
                    }
                };

                match next
                    .phase_three_resolution
                    .expect("checked Tidegate resolution above")
                {
                    PhaseThreeResolutionId::MutualCapacityReserve => {
                        if next.phase_three_collective_action_window == 0 {
                            return Err(CampaignError::State(
                                "Breakwater review expected the bounded Tidegate action window to remain observable",
                            ));
                        }
                        next.phase_three_collective_action_window -= 1;
                    }
                    PhaseThreeResolutionId::SunsetInteroperableWaiver => {
                        if next.phase_three_exception_ticks == 0 {
                            return Err(CampaignError::State(
                                "Breakwater review expected the bounded Tidegate exception to remain observable",
                            ));
                        }
                        next.phase_three_exception_ticks -= 1;
                    }
                }
                next.act_two_entered = true;
                next.act_two_alignment = Some(alignment);
            }
            CampaignEventKind::ActTwoReviewCommitted { choice } => {
                if !next.act_two_entered || next.act_two_review.is_some() {
                    return Err(CampaignError::State(
                        "enter Breakwater Forum before committing one ordinary-review mandate",
                    ));
                }
                ensure_point_radius(
                    event.actor_coord,
                    BREAKWATER_FORUM.coord,
                    BREAKWATER_FORUM.label,
                )?;
                let alignment = next
                    .act_two_alignment
                    .expect("Breakwater entry records civic alignment");
                let definition = act_two_review_choice(choice);
                let aligned = matches!(
                    (alignment, definition.primary_tendency),
                    (
                        ActTwoAlignmentId::HarborLed,
                        crate::campaign_content::CivicTendencyId::HarborMutual
                    ) | (
                        ActTwoAlignmentId::CharterLed,
                        crate::campaign_content::CivicTendencyId::CharterLeague
                    )
                );
                let primary_delta = if aligned { 200 } else { 75 };
                let primary = definition.primary_tendency.campaign_faction();
                let institutional = definition.institutional_tendency.campaign_faction();
                let primary_standing = next
                    .factions
                    .get_mut(&primary)
                    .expect("stable Act-II primary faction");
                primary_standing.trust_basis_points =
                    apply_signed_u16(primary_standing.trust_basis_points, primary_delta, 10_000);
                let institutional_standing = next
                    .factions
                    .get_mut(&institutional)
                    .expect("stable Act-II institutional faction");
                institutional_standing.trust_basis_points =
                    apply_signed_u16(institutional_standing.trust_basis_points, 300, 10_000);
                next.act_two_review = Some(choice);
            }
            CampaignEventKind::ActTwoKnowledgeReceiptRecorded { receipt } => {
                if next.act_two_review.is_none() || next.act_two_knowledge_receipt.is_some() {
                    return Err(CampaignError::State(
                        "complete Breakwater review before recording exactly one institutional learning receipt",
                    ));
                }
                ensure_point_radius(event.actor_coord, PUBLIC_KEY_LAB_COORD, "Public Key Lab")?;
                let learning_events = learning_events.ok_or(CampaignError::LearningReceipt(
                    "campaign replay requires canonical learning authority for institutional receipts",
                ))?;
                validate_act_two_knowledge_receipt(&next, receipt, learning_events)?;
                next.act_two_knowledge_receipt = Some(receipt);
            }
            CampaignEventKind::ActTwoInstitutionalDecisionCommitted { choice, receipt } => {
                let recorded_receipt = next.act_two_knowledge_receipt.ok_or(
                    CampaignError::LearningReceipt(
                        "later institutional branch is unreachable without the canonical institutional reasoning receipt",
                    ),
                )?;
                if next.act_two_institutional_choice.is_some() {
                    return Err(CampaignError::State(
                        "exactly one later Act-II institutional design may be committed",
                    ));
                }
                if receipt != recorded_receipt {
                    return Err(CampaignError::LearningReceipt(
                        "institutional branch prerequisite does not match the recorded receipt identity, cursor, and mastery capability",
                    ));
                }
                let mira = actor_definition(NamedActorId::MiraVoss);
                ensure_content_location(event.actor_coord, mira.location, mira.name)?;
                let learning_events = learning_events.ok_or(CampaignError::LearningReceipt(
                    "institutional branch replay requires canonical learning authority",
                ))?;
                validate_act_two_knowledge_receipt(&next, receipt, learning_events)?;

                let definition = act_two_institutional_choice(choice);
                let primary = definition.primary_tendency.campaign_faction();
                let institutional = definition.institutional_tendency.campaign_faction();
                let primary_standing = next
                    .factions
                    .get_mut(&primary)
                    .expect("stable institutional-branch primary faction");
                primary_standing.trust_basis_points = apply_signed_u16(
                    primary_standing.trust_basis_points,
                    definition.primary_trust_delta,
                    10_000,
                );
                let institutional_standing = next
                    .factions
                    .get_mut(&institutional)
                    .expect("stable institutional-branch institutional faction");
                institutional_standing.trust_basis_points = apply_signed_u16(
                    institutional_standing.trust_basis_points,
                    definition.institutional_trust_delta,
                    10_000,
                );
                institutional_standing.capacity = apply_signed_u8(
                    institutional_standing.capacity,
                    definition.institutional_capacity_delta,
                );
                next.act_two_institutional_choice = Some(choice);
                next.act_two_appeal_scope = definition.appeal_scope;
                next.act_two_voluntary_exit_guarantee = definition.voluntary_exit_guarantee;
                next.act_two_emergency_authority_ticks = definition.emergency_authority_ticks;
            }
            CampaignEventKind::ActTwoCredentialHandoffResolved {
                institutional_choice,
                disposition,
                mechanism,
                receipt,
            } => {
                let recorded_choice = next
                    .act_two_institutional_choice
                    .ok_or(CampaignError::State(
                    "credential handoff is unreachable before act2.institutional-branch-complete",
                ))?;
                if next.act_two_handoff_disposition.is_some() {
                    return Err(CampaignError::State(
                        "the shared credential handoff case already has one final disposition",
                    ));
                }
                if institutional_choice != recorded_choice {
                    return Err(CampaignError::State(
                        "credential handoff institutional choice does not match the authoritative Phase-6 design",
                    ));
                }
                let recorded_receipt =
                    next.act_two_knowledge_receipt
                        .ok_or(CampaignError::LearningReceipt(
                        "credential handoff requires the canonical institutional reasoning receipt",
                    ))?;
                if receipt != recorded_receipt {
                    return Err(CampaignError::LearningReceipt(
                        "credential handoff receipt does not match the recorded Phase-5 provenance",
                    ));
                }
                let jun = actor_definition(NamedActorId::JunPark);
                ensure_content_location(event.actor_coord, jun.location, jun.name)?;
                let learning_events = learning_events.ok_or(CampaignError::LearningReceipt(
                    "credential handoff replay requires canonical learning authority",
                ))?;
                validate_act_two_knowledge_receipt(&next, receipt, learning_events)?;

                let decision = act_two_handoff_decision(institutional_choice, disposition);
                if mechanism != decision.mechanism {
                    return Err(CampaignError::State(
                        "credential handoff mechanism is unavailable under the authoritative institutional design and disposition",
                    ));
                }
                if next.act_two_appeal_scope < decision.appeal_scope_cost {
                    return Err(CampaignError::State(
                        "credential handoff requires more remaining appeal scope than the institutional design provides",
                    ));
                }
                if next.act_two_emergency_authority_ticks < decision.emergency_authority_cost {
                    return Err(CampaignError::State(
                        "credential handoff cannot spend unavailable emergency authority",
                    ));
                }
                if decision.exit_exercised && !next.act_two_voluntary_exit_guarantee {
                    return Err(CampaignError::State(
                        "credential handoff cannot exercise provider exit without the Phase-6 exit guarantee",
                    ));
                }
                if institutional_choice == ActTwoInstitutionalChoiceId::ReciprocalCredentialExit
                    && (decision.emergency_authority_cost != 0
                        || next.act_two_emergency_authority_ticks != 0)
                {
                    return Err(CampaignError::State(
                        "reciprocal credential exit has no unilateral emergency-entitlement authority",
                    ));
                }

                let institutional_definition = act_two_institutional_choice(institutional_choice);
                let primary = institutional_definition.primary_tendency.campaign_faction();
                let institutional = institutional_definition
                    .institutional_tendency
                    .campaign_faction();
                let available_capacity = next
                    .factions
                    .get(&institutional)
                    .expect("stable handoff institutional faction")
                    .capacity;
                if available_capacity < decision.institutional_capacity_cost {
                    return Err(CampaignError::CapacityCost {
                        faction: institutional,
                        needed: decision.institutional_capacity_cost,
                        available: available_capacity,
                    });
                }

                next.act_two_appeal_scope -= decision.appeal_scope_cost;
                next.act_two_emergency_authority_ticks -= decision.emergency_authority_cost;
                let primary_standing = next
                    .factions
                    .get_mut(&primary)
                    .expect("stable handoff primary faction");
                primary_standing.trust_basis_points = apply_signed_u16(
                    primary_standing.trust_basis_points,
                    decision.primary_trust_delta,
                    10_000,
                );
                let institutional_standing = next
                    .factions
                    .get_mut(&institutional)
                    .expect("stable handoff institutional faction");
                institutional_standing.trust_basis_points = apply_signed_u16(
                    institutional_standing.trust_basis_points,
                    decision.institutional_trust_delta,
                    10_000,
                );
                institutional_standing.capacity -= decision.institutional_capacity_cost;
                next.act_two_handoff_disposition = Some(disposition);
                next.act_two_handoff_mechanism = Some(mechanism);
                next.act_two_service_continuity = Some(decision.service_state);
                next.act_two_provider_exit_exercised = decision.exit_exercised;
            }
            CampaignEventKind::ActTwoAccountabilityHearingResolved {
                institutional_choice,
                handoff_disposition,
                handoff_mechanism,
                prior_service_state,
                remedy,
                receipt,
            } => {
                if next.current_objective() != CampaignObjectiveId::CredentialHandoffComplete {
                    return Err(CampaignError::State(
                        "Relay-17 accountability is unreachable before act2.credential-handoff-complete and may resolve only once",
                    ));
                }
                if next.act_two_hearing_remedy.is_some()
                    || next.act_two_aftermath_service.is_some()
                    || next.act_two_recovery_state.is_some()
                {
                    return Err(CampaignError::State(
                        "the Relay-17 accountability hearing already has one final remedy",
                    ));
                }
                let recorded_choice = next
                    .act_two_institutional_choice
                    .ok_or(CampaignError::State(
                        "accountability hearing requires the authoritative Phase-6 institutional choice",
                    ))?;
                let recorded_disposition =
                    next.act_two_handoff_disposition
                        .ok_or(CampaignError::State(
                            "accountability hearing requires the authoritative Phase-7 disposition",
                        ))?;
                let recorded_mechanism =
                    next.act_two_handoff_mechanism.ok_or(CampaignError::State(
                        "accountability hearing requires the authoritative Phase-7 mechanism",
                    ))?;
                let recorded_service =
                    next.act_two_service_continuity.ok_or(CampaignError::State(
                        "accountability hearing requires the authoritative Phase-7 service state",
                    ))?;
                if institutional_choice != recorded_choice
                    || handoff_disposition != recorded_disposition
                    || handoff_mechanism != recorded_mechanism
                    || prior_service_state != recorded_service
                {
                    return Err(CampaignError::State(
                        "accountability hearing input does not exactly match the authoritative Phase-6/7 handoff tuple",
                    ));
                }
                let handoff_definition =
                    act_two_handoff_decision(recorded_choice, recorded_disposition);
                if handoff_definition.mechanism != recorded_mechanism
                    || handoff_definition.service_state != recorded_service
                {
                    return Err(CampaignError::State(
                        "authoritative Phase-7 mechanism/service state is inconsistent with its institutional choice and disposition",
                    ));
                }
                let institutional_definition = act_two_institutional_choice(recorded_choice);
                let expected_appeal_scope = institutional_definition
                    .appeal_scope
                    .checked_sub(handoff_definition.appeal_scope_cost)
                    .expect("qualified handoff appeal cost is bounded by its institutional design");
                let expected_emergency_authority = institutional_definition
                    .emergency_authority_ticks
                    .checked_sub(handoff_definition.emergency_authority_cost)
                    .expect(
                        "qualified handoff emergency cost is bounded by its institutional design",
                    );
                if next.act_two_appeal_scope != expected_appeal_scope
                    || next.act_two_emergency_authority_ticks != expected_emergency_authority
                {
                    return Err(CampaignError::State(
                        "accountability hearing appeal/emergency residue does not exactly match the authoritative Phase-7 outcome",
                    ));
                }
                let recorded_receipt = next
                    .act_two_knowledge_receipt
                    .ok_or(CampaignError::LearningReceipt(
                    "accountability hearing requires the canonical institutional reasoning receipt",
                ))?;
                if receipt != recorded_receipt {
                    return Err(CampaignError::LearningReceipt(
                        "accountability hearing receipt does not match the recorded Phase-5 provenance",
                    ));
                }
                ensure_point_radius(
                    event.actor_coord,
                    BREAKWATER_FORUM.coord,
                    BREAKWATER_FORUM.label,
                )?;
                let learning_events = learning_events.ok_or(CampaignError::LearningReceipt(
                    "accountability hearing replay requires canonical learning authority",
                ))?;
                validate_act_two_knowledge_receipt(&next, receipt, learning_events)?;

                let decision = act_two_hearing_decision(recorded_service, remedy);
                let primary = institutional_definition.primary_tendency.campaign_faction();
                let institutional = institutional_definition
                    .institutional_tendency
                    .campaign_faction();
                let available_capacity = next
                    .factions
                    .get(&institutional)
                    .expect("stable accountability institutional faction")
                    .capacity;
                validate_act_two_hearing_resources(
                    recorded_choice,
                    recorded_service,
                    decision,
                    next.act_two_appeal_scope,
                    next.act_two_emergency_authority_ticks,
                    institutional,
                    available_capacity,
                )?;

                next.act_two_appeal_scope -= decision.appeal_scope_cost;
                next.act_two_emergency_authority_ticks -= decision.emergency_authority_cost;
                if decision.retire_unused_emergency_authority {
                    next.act_two_emergency_authority_ticks = 0;
                }
                let primary_standing = next
                    .factions
                    .get_mut(&primary)
                    .expect("stable accountability primary faction");
                primary_standing.trust_basis_points = apply_signed_u16(
                    primary_standing.trust_basis_points,
                    decision.primary_trust_delta,
                    10_000,
                );
                let institutional_standing = next
                    .factions
                    .get_mut(&institutional)
                    .expect("stable accountability institutional faction");
                institutional_standing.trust_basis_points = apply_signed_u16(
                    institutional_standing.trust_basis_points,
                    decision.institutional_trust_delta,
                    10_000,
                );
                institutional_standing.capacity -= decision.institutional_capacity_cost;
                next.act_two_hearing_remedy = Some(remedy);
                next.act_two_aftermath_service = Some(decision.aftermath_service_state);
                next.act_two_recovery_state = Some(decision.recovery_state);
            }
            CampaignEventKind::ActTwoImplementationDayCompleted {
                institutional_choice,
                handoff_disposition,
                handoff_mechanism,
                historical_service_state,
                hearing_remedy,
                aftermath_service_state,
                recovery_state,
                operation,
                receipt,
            } => {
                if next.current_objective() != CampaignObjectiveId::RelayAccountabilityComplete {
                    return Err(CampaignError::State(
                        "Relay-17 implementation is unreachable before act2.relay-accountability-complete and may complete only once",
                    ));
                }
                if next.act_two_implementation_operation.is_some()
                    || next.act_two_implementation_artifact.is_some()
                {
                    return Err(CampaignError::State(
                        "Relay-17 implementation day already has one material operation",
                    ));
                }
                let recorded_choice = next
                    .act_two_institutional_choice
                    .ok_or(CampaignError::State(
                    "implementation day requires the authoritative Phase-6 institutional choice",
                ))?;
                let recorded_disposition =
                    next.act_two_handoff_disposition
                        .ok_or(CampaignError::State(
                            "implementation day requires the authoritative Phase-7 disposition",
                        ))?;
                let recorded_mechanism =
                    next.act_two_handoff_mechanism.ok_or(CampaignError::State(
                        "implementation day requires the authoritative Phase-7 mechanism",
                    ))?;
                let recorded_historical_service =
                    next.act_two_service_continuity.ok_or(CampaignError::State(
                        "implementation day requires the authoritative historical Phase-7 service state",
                    ))?;
                let recorded_remedy = next.act_two_hearing_remedy.ok_or(CampaignError::State(
                    "implementation day requires the authoritative Phase-8 hearing remedy",
                ))?;
                let recorded_aftermath = next
                    .act_two_aftermath_service
                    .ok_or(CampaignError::State(
                    "implementation day requires the authoritative Phase-8 aftermath service state",
                ))?;
                let recorded_recovery = next.act_two_recovery_state.ok_or(CampaignError::State(
                    "implementation day requires the authoritative Phase-8 recovery state",
                ))?;
                if institutional_choice != recorded_choice
                    || handoff_disposition != recorded_disposition
                    || handoff_mechanism != recorded_mechanism
                    || historical_service_state != recorded_historical_service
                    || hearing_remedy != recorded_remedy
                    || aftermath_service_state != recorded_aftermath
                    || recovery_state != recorded_recovery
                {
                    return Err(CampaignError::State(
                        "implementation-day input does not exactly match the authoritative Phase-6/7/8 tuple",
                    ));
                }

                let handoff_definition =
                    act_two_handoff_decision(recorded_choice, recorded_disposition);
                if handoff_definition.mechanism != recorded_mechanism
                    || handoff_definition.service_state != recorded_historical_service
                {
                    return Err(CampaignError::State(
                        "authoritative Phase-7 mechanism/service state is inconsistent at implementation day",
                    ));
                }
                let hearing_definition =
                    act_two_hearing_decision(recorded_historical_service, recorded_remedy);
                if hearing_definition.aftermath_service_state != recorded_aftermath
                    || hearing_definition.recovery_state != recorded_recovery
                {
                    return Err(CampaignError::State(
                        "authoritative Phase-8 aftermath/recovery state is inconsistent with its hearing remedy",
                    ));
                }

                let institutional_definition = act_two_institutional_choice(recorded_choice);
                let phase_seven_appeal = institutional_definition
                    .appeal_scope
                    .checked_sub(handoff_definition.appeal_scope_cost)
                    .expect("qualified Phase-7 appeal cost is bounded");
                let phase_seven_emergency = institutional_definition
                    .emergency_authority_ticks
                    .checked_sub(handoff_definition.emergency_authority_cost)
                    .expect("qualified Phase-7 emergency cost is bounded");
                let expected_appeal_scope = phase_seven_appeal
                    .checked_sub(hearing_definition.appeal_scope_cost)
                    .expect("qualified Phase-8 appeal cost is bounded");
                let expected_emergency_authority =
                    if hearing_definition.retire_unused_emergency_authority {
                        0
                    } else {
                        phase_seven_emergency
                            .checked_sub(hearing_definition.emergency_authority_cost)
                            .expect("qualified Phase-8 emergency cost is bounded")
                    };
                if next.act_two_appeal_scope != expected_appeal_scope
                    || next.act_two_emergency_authority_ticks != expected_emergency_authority
                {
                    return Err(CampaignError::State(
                        "implementation-day appeal/emergency residue does not exactly match the authoritative Phase-8 outcome",
                    ));
                }

                let recorded_receipt =
                    next.act_two_knowledge_receipt
                        .ok_or(CampaignError::LearningReceipt(
                        "implementation day requires the canonical institutional reasoning receipt",
                    ))?;
                if receipt != recorded_receipt {
                    return Err(CampaignError::LearningReceipt(
                        "implementation-day receipt does not match the recorded Phase-5 provenance",
                    ));
                }
                let learning_events = learning_events.ok_or(CampaignError::LearningReceipt(
                    "implementation-day replay requires canonical learning authority",
                ))?;
                validate_act_two_knowledge_receipt(&next, receipt, learning_events)?;

                let decision = act_two_implementation_decision(recorded_aftermath, operation)
                    .ok_or(CampaignError::State(
                        "selected implementation operation is unavailable for the authoritative Phase-8 aftermath",
                    ))?;
                if decision.required_recovery_state != recorded_recovery {
                    return Err(CampaignError::State(
                        "implementation operation does not match the authoritative Phase-8 recovery state",
                    ));
                }
                ensure_content_location(
                    event.actor_coord,
                    decision.location,
                    decision.route_label,
                )?;

                let primary = institutional_definition.primary_tendency.campaign_faction();
                let institutional = institutional_definition
                    .institutional_tendency
                    .campaign_faction();
                let available_capacity = next
                    .factions
                    .get(&institutional)
                    .expect("stable implementation institutional faction")
                    .capacity;
                validate_act_two_implementation_resources(
                    recorded_choice,
                    decision,
                    next.act_two_appeal_scope,
                    next.act_two_emergency_authority_ticks,
                    institutional,
                    available_capacity,
                )?;

                next.act_two_appeal_scope -= decision.appeal_scope_cost;
                let primary_standing = next
                    .factions
                    .get_mut(&primary)
                    .expect("stable implementation primary faction");
                primary_standing.trust_basis_points = apply_signed_u16(
                    primary_standing.trust_basis_points,
                    decision.primary_trust_delta,
                    10_000,
                );
                let institutional_standing = next
                    .factions
                    .get_mut(&institutional)
                    .expect("stable implementation institutional faction");
                institutional_standing.trust_basis_points = apply_signed_u16(
                    institutional_standing.trust_basis_points,
                    decision.institutional_trust_delta,
                    10_000,
                );
                institutional_standing.capacity -= decision.institutional_capacity_cost;
                next.act_two_implementation_operation = Some(operation);
                next.act_two_implementation_artifact = Some(decision.artifact);
            }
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
            } => {
                if next.current_objective() != CampaignObjectiveId::RelayImplementationComplete {
                    return Err(CampaignError::State(
                        "counterparty reliance is unreachable before act2.relay-implementation-complete and may resolve only once",
                    ));
                }
                if next.act_two_counterparty_response.is_some()
                    || next.act_two_counterparty_artifact.is_some()
                {
                    return Err(CampaignError::State(
                        "the Relay-17 downstream counterparty case already has one final response",
                    ));
                }

                let recorded_choice = next
                    .act_two_institutional_choice
                    .ok_or(CampaignError::State(
                    "counterparty reliance requires the authoritative Phase-6 institutional choice",
                ))?;
                let recorded_disposition =
                    next.act_two_handoff_disposition
                        .ok_or(CampaignError::State(
                            "counterparty reliance requires the authoritative Phase-7 disposition",
                        ))?;
                let recorded_mechanism =
                    next.act_two_handoff_mechanism.ok_or(CampaignError::State(
                        "counterparty reliance requires the authoritative Phase-7 mechanism",
                    ))?;
                let recorded_historical_service = next
                    .act_two_service_continuity
                    .ok_or(CampaignError::State(
                        "counterparty reliance requires the authoritative historical Phase-7 service state",
                    ))?;
                let recorded_remedy = next.act_two_hearing_remedy.ok_or(CampaignError::State(
                    "counterparty reliance requires the authoritative Phase-8 hearing remedy",
                ))?;
                let recorded_aftermath = next
                    .act_two_aftermath_service
                    .ok_or(CampaignError::State(
                        "counterparty reliance requires the authoritative Phase-8 aftermath service state",
                    ))?;
                let recorded_recovery = next.act_two_recovery_state.ok_or(CampaignError::State(
                    "counterparty reliance requires the authoritative Phase-8 recovery state",
                ))?;
                let recorded_operation =
                    next.act_two_implementation_operation
                        .ok_or(CampaignError::State(
                            "counterparty reliance requires the authoritative Phase-9 operation",
                        ))?;
                let recorded_artifact =
                    next.act_two_implementation_artifact
                        .ok_or(CampaignError::State(
                            "counterparty reliance requires the authoritative Phase-9 artifact",
                        ))?;
                if institutional_choice != recorded_choice
                    || handoff_disposition != recorded_disposition
                    || handoff_mechanism != recorded_mechanism
                    || historical_service_state != recorded_historical_service
                    || hearing_remedy != recorded_remedy
                    || aftermath_service_state != recorded_aftermath
                    || recovery_state != recorded_recovery
                    || implementation_operation != recorded_operation
                    || implementation_artifact != recorded_artifact
                {
                    return Err(CampaignError::State(
                        "counterparty input does not exactly match the authoritative Phase-6/7/8/9 tuple and implementation artifact",
                    ));
                }

                let handoff_definition =
                    act_two_handoff_decision(recorded_choice, recorded_disposition);
                if handoff_definition.mechanism != recorded_mechanism
                    || handoff_definition.service_state != recorded_historical_service
                {
                    return Err(CampaignError::State(
                        "authoritative Phase-7 mechanism/service state is inconsistent at counterparty reliance",
                    ));
                }
                let hearing_definition =
                    act_two_hearing_decision(recorded_historical_service, recorded_remedy);
                if hearing_definition.aftermath_service_state != recorded_aftermath
                    || hearing_definition.recovery_state != recorded_recovery
                {
                    return Err(CampaignError::State(
                        "authoritative Phase-8 aftermath/recovery state is inconsistent at counterparty reliance",
                    ));
                }
                let implementation_definition =
                    act_two_implementation_decision(recorded_aftermath, recorded_operation)
                        .ok_or(CampaignError::State(
                        "authoritative Phase-9 operation is unavailable for its retained aftermath",
                    ))?;
                if implementation_definition.required_recovery_state != recorded_recovery
                    || implementation_definition.artifact != recorded_artifact
                {
                    return Err(CampaignError::State(
                        "authoritative Phase-9 operation/artifact is inconsistent with its retained aftermath and recovery state",
                    ));
                }

                let artifact_context_valid = matches!(
                    (
                        recorded_artifact,
                        recorded_operation,
                        recorded_aftermath,
                        recorded_recovery,
                    ),
                    (
                        ActTwoImplementationArtifactId::OrdinaryServiceUseReceipt,
                        ActTwoImplementationOperationId::FulfillService,
                        ActTwoAftermathServiceId::ReviewedContinuity,
                        ActTwoRecoveryStateId::OrdinaryReviewComplete,
                    ) | (
                        ActTwoImplementationArtifactId::RecoveryReentryFiling,
                        ActTwoImplementationOperationId::RecoverOrExport,
                        ActTwoAftermathServiceId::PausedWithRecovery,
                        ActTwoRecoveryStateId::RecoveryWindowOpen,
                    ) | (
                        ActTwoImplementationArtifactId::ReciprocalServiceUseReceipt,
                        ActTwoImplementationOperationId::FulfillService,
                        ActTwoAftermathServiceId::AuthorizedReciprocalService,
                        ActTwoRecoveryStateId::FreshTermsVerified,
                    ) | (
                        ActTwoImplementationArtifactId::PortableExitRecord,
                        ActTwoImplementationOperationId::RecoverOrExport,
                        ActTwoAftermathServiceId::AuthorizedReciprocalService,
                        ActTwoRecoveryStateId::FreshTermsVerified,
                    ) | (
                        ActTwoImplementationArtifactId::FreshTermsServiceUseReceipt,
                        ActTwoImplementationOperationId::FulfillService,
                        ActTwoAftermathServiceId::ReenteredFreshTerms,
                        ActTwoRecoveryStateId::ReentryComplete,
                    ) | (
                        ActTwoImplementationArtifactId::ClosureRecoveryExport,
                        ActTwoImplementationOperationId::RecoverOrExport,
                        ActTwoAftermathServiceId::ClosedWithRecovery,
                        ActTwoRecoveryStateId::RecoveryWindowOpen,
                    ) | (
                        ActTwoImplementationArtifactId::DurableClosureRecord,
                        ActTwoImplementationOperationId::RecoverOrExport,
                        ActTwoAftermathServiceId::DurableClosure,
                        ActTwoRecoveryStateId::DurableClosure,
                    )
                );
                if !artifact_context_valid {
                    return Err(CampaignError::State(
                        "Phase-9 artifact cannot be detached from its exact service/recovery meaning",
                    ));
                }

                let institutional_definition = act_two_institutional_choice(recorded_choice);
                let phase_seven_appeal = institutional_definition
                    .appeal_scope
                    .checked_sub(handoff_definition.appeal_scope_cost)
                    .expect("qualified Phase-7 appeal cost is bounded");
                let phase_seven_emergency = institutional_definition
                    .emergency_authority_ticks
                    .checked_sub(handoff_definition.emergency_authority_cost)
                    .expect("qualified Phase-7 emergency cost is bounded");
                let phase_eight_appeal = phase_seven_appeal
                    .checked_sub(hearing_definition.appeal_scope_cost)
                    .expect("qualified Phase-8 appeal cost is bounded");
                let phase_eight_emergency = if hearing_definition.retire_unused_emergency_authority
                {
                    0
                } else {
                    phase_seven_emergency
                        .checked_sub(hearing_definition.emergency_authority_cost)
                        .expect("qualified Phase-8 emergency cost is bounded")
                };
                let expected_appeal_scope = phase_eight_appeal
                    .checked_sub(implementation_definition.appeal_scope_cost)
                    .expect("qualified Phase-9 appeal/recovery cost is bounded");
                if next.act_two_appeal_scope != expected_appeal_scope
                    || next.act_two_emergency_authority_ticks != phase_eight_emergency
                {
                    return Err(CampaignError::State(
                        "counterparty reliance appeal/emergency residue does not exactly match the authoritative Phase-9 outcome",
                    ));
                }

                let recorded_receipt = next
                    .act_two_knowledge_receipt
                    .ok_or(CampaignError::LearningReceipt(
                    "counterparty reliance requires the canonical institutional reasoning receipt",
                ))?;
                if receipt != recorded_receipt {
                    return Err(CampaignError::LearningReceipt(
                        "counterparty reliance receipt does not match the recorded Phase-5 provenance",
                    ));
                }
                let learning_events = learning_events.ok_or(CampaignError::LearningReceipt(
                    "counterparty reliance replay requires canonical learning authority",
                ))?;
                validate_act_two_knowledge_receipt(&next, receipt, learning_events)?;

                let sable = actor_definition(NamedActorId::SableQuine);
                ensure_content_location(event.actor_coord, sable.location, sable.name)?;
                let decision = act_two_counterparty_decision(recorded_artifact, response).ok_or(
                    CampaignError::State(
                        "selected downstream response is unavailable for the authoritative Phase-9 artifact",
                    ),
                )?;
                validate_act_two_counterparty_resources(
                    recorded_choice,
                    recorded_aftermath,
                    recorded_artifact,
                    decision,
                    next.act_two_emergency_authority_ticks,
                    next.act_two_counterparty_capacity,
                )?;

                next.act_two_counterparty_capacity -= decision.counterparty_capacity_cost;
                let charter = next
                    .factions
                    .get_mut(&FactionId::CharterLeague)
                    .expect("stable Charter League counterparty faction");
                charter.trust_basis_points = apply_signed_u16(
                    charter.trust_basis_points,
                    decision.charter_trust_delta,
                    10_000,
                );
                next.act_two_counterparty_response = Some(response);
                next.act_two_counterparty_artifact = Some(decision.acknowledgment_artifact);
                next.act_two_counterparty_refusal_or_exit_observed =
                    decision.refusal_or_exit_observed;
            }
            CampaignEventKind::ActTwoDownstreamObligationCompleted {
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
                operation,
                receipt,
            } => {
                if next.current_objective()
                    != CampaignObjectiveId::RelayCounterpartyRelianceComplete
                {
                    return Err(CampaignError::State(
                        "Harbor downstream obligation is unreachable before act2.relay-counterparty-reliance-complete and may resolve only once",
                    ));
                }
                if next.act_two_downstream_operation.is_some()
                    || next.act_two_downstream_artifact.is_some()
                {
                    return Err(CampaignError::State(
                        "the Relay-17 Harbor downstream obligation already has one final operation",
                    ));
                }

                let recorded_choice = next
                    .act_two_institutional_choice
                    .ok_or(CampaignError::State(
                        "Harbor downstream obligation requires the authoritative Phase-6 institutional choice",
                    ))?;
                let recorded_disposition = next
                    .act_two_handoff_disposition
                    .ok_or(CampaignError::State(
                    "Harbor downstream obligation requires the authoritative Phase-7 disposition",
                ))?;
                let recorded_mechanism =
                    next.act_two_handoff_mechanism.ok_or(CampaignError::State(
                        "Harbor downstream obligation requires the authoritative Phase-7 mechanism",
                    ))?;
                let recorded_historical_service = next
                    .act_two_service_continuity
                    .ok_or(CampaignError::State(
                        "Harbor downstream obligation requires the authoritative historical Phase-7 service state",
                    ))?;
                let recorded_remedy = next.act_two_hearing_remedy.ok_or(CampaignError::State(
                    "Harbor downstream obligation requires the authoritative Phase-8 hearing remedy",
                ))?;
                let recorded_aftermath = next
                    .act_two_aftermath_service
                    .ok_or(CampaignError::State(
                        "Harbor downstream obligation requires the authoritative Phase-8 aftermath service state",
                    ))?;
                let recorded_recovery = next
                    .act_two_recovery_state
                    .ok_or(CampaignError::State(
                        "Harbor downstream obligation requires the authoritative Phase-8 recovery state",
                    ))?;
                let recorded_implementation_operation = next
                    .act_two_implementation_operation
                    .ok_or(CampaignError::State(
                        "Harbor downstream obligation requires the authoritative Phase-9 operation",
                    ))?;
                let recorded_implementation_artifact =
                    next.act_two_implementation_artifact
                        .ok_or(CampaignError::State(
                        "Harbor downstream obligation requires the authoritative Phase-9 artifact",
                    ))?;
                let recorded_counterparty_response =
                    next.act_two_counterparty_response
                        .ok_or(CampaignError::State(
                        "Harbor downstream obligation requires the authoritative Phase-10 response",
                    ))?;
                let recorded_counterparty_artifact = next
                    .act_two_counterparty_artifact
                    .ok_or(CampaignError::State(
                        "Harbor downstream obligation requires the authoritative Phase-10 local artifact",
                    ))?;

                if institutional_choice != recorded_choice
                    || handoff_disposition != recorded_disposition
                    || handoff_mechanism != recorded_mechanism
                    || historical_service_state != recorded_historical_service
                    || hearing_remedy != recorded_remedy
                    || aftermath_service_state != recorded_aftermath
                    || recovery_state != recorded_recovery
                    || implementation_operation != recorded_implementation_operation
                    || implementation_artifact != recorded_implementation_artifact
                    || counterparty_response != recorded_counterparty_response
                    || counterparty_artifact != recorded_counterparty_artifact
                {
                    return Err(CampaignError::State(
                        "Harbor downstream input does not exactly match the authoritative Phase-6/7/8/9/10 tuple and local artifact",
                    ));
                }

                let handoff_definition =
                    act_two_handoff_decision(recorded_choice, recorded_disposition);
                if handoff_definition.mechanism != recorded_mechanism
                    || handoff_definition.service_state != recorded_historical_service
                {
                    return Err(CampaignError::State(
                        "authoritative Phase-7 mechanism/service state is inconsistent at Harbor downstream coordination",
                    ));
                }
                let hearing_definition =
                    act_two_hearing_decision(recorded_historical_service, recorded_remedy);
                if hearing_definition.aftermath_service_state != recorded_aftermath
                    || hearing_definition.recovery_state != recorded_recovery
                {
                    return Err(CampaignError::State(
                        "authoritative Phase-8 aftermath/recovery state is inconsistent at Harbor downstream coordination",
                    ));
                }
                let implementation_definition = act_two_implementation_decision(
                    recorded_aftermath,
                    recorded_implementation_operation,
                )
                .ok_or(CampaignError::State(
                    "authoritative Phase-9 operation is unavailable for its retained aftermath at Harbor downstream coordination",
                ))?;
                if implementation_definition.required_recovery_state != recorded_recovery
                    || implementation_definition.artifact != recorded_implementation_artifact
                {
                    return Err(CampaignError::State(
                        "authoritative Phase-9 operation/artifact is inconsistent with its retained aftermath and recovery state at Harbor downstream coordination",
                    ));
                }
                let counterparty_definition = act_two_counterparty_decision(
                    recorded_implementation_artifact,
                    recorded_counterparty_response,
                )
                .ok_or(CampaignError::State(
                    "authoritative Phase-10 response is unavailable for its retained Phase-9 artifact",
                ))?;
                if counterparty_definition.acknowledgment_artifact != recorded_counterparty_artifact
                {
                    return Err(CampaignError::State(
                        "authoritative Phase-10 response/local artifact is inconsistent with the retained Phase-9 artifact",
                    ));
                }
                let expected_counterparty_capacity = 1_u8
                    .checked_sub(counterparty_definition.counterparty_capacity_cost)
                    .expect("qualified Phase-10 counterparty capacity cost is bounded");
                if next.act_two_counterparty_capacity != expected_counterparty_capacity
                    || next.act_two_counterparty_refusal_or_exit_observed
                        != counterparty_definition.refusal_or_exit_observed
                {
                    return Err(CampaignError::State(
                        "Harbor downstream coordination requires the exact material Phase-10 local state",
                    ));
                }

                let recorded_receipt = next
                    .act_two_knowledge_receipt
                    .ok_or(CampaignError::LearningReceipt(
                        "Harbor downstream obligation requires the canonical institutional reasoning receipt",
                    ))?;
                if receipt != recorded_receipt {
                    return Err(CampaignError::LearningReceipt(
                        "Harbor downstream receipt does not match the recorded Phase-5 provenance",
                    ));
                }
                let learning_events = learning_events.ok_or(CampaignError::LearningReceipt(
                    "Harbor downstream replay requires canonical learning authority",
                ))?;
                validate_act_two_knowledge_receipt(&next, receipt, learning_events)?;

                let imani = actor_definition(NamedActorId::ImaniCross);
                ensure_content_location(event.actor_coord, imani.location, imani.name)?;
                let decision =
                    act_two_downstream_decision(recorded_counterparty_artifact, operation).ok_or(
                        CampaignError::State(
                            "selected Harbor downstream operation is unavailable for the authoritative Phase-10 local artifact/refusal",
                        ),
                    )?;
                validate_act_two_downstream_resources(
                    recorded_choice,
                    recorded_aftermath,
                    recorded_counterparty_response,
                    recorded_counterparty_artifact,
                    decision,
                    next.act_two_emergency_authority_ticks,
                    next.act_two_harbor_coordination_capacity,
                )?;

                next.act_two_harbor_coordination_capacity -= decision.harbor_capacity_cost;
                let harbor = next
                    .factions
                    .get_mut(&FactionId::HarborMutual)
                    .expect("stable Harbor Mutual downstream faction");
                harbor.trust_basis_points = apply_signed_u16(
                    harbor.trust_basis_points,
                    decision.harbor_trust_delta,
                    10_000,
                );
                next.act_two_downstream_operation = Some(operation);
                next.act_two_downstream_artifact = Some(decision.local_artifact);
                next.act_two_downstream_refusal_or_reroute_observed =
                    decision.refusal_or_reroute_observed;
            }
            CampaignEventKind::ActTwoCivicSettlementCompleted {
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
            } => {
                if next.current_objective()
                    != CampaignObjectiveId::RelayDownstreamObligationComplete
                {
                    return Err(CampaignError::State(
                        "Tidegate civic settlement is unreachable before act2.relay-downstream-obligation-complete and may resolve only once",
                    ));
                }
                if next.act_two_civic_consequence_operation.is_some()
                    || next.act_two_civic_consequence_artifact.is_some()
                {
                    return Err(CampaignError::State(
                        "the Relay-17 Tidegate civic settlement already has one final operation",
                    ));
                }

                let recorded_choice = next
                    .act_two_institutional_choice
                    .ok_or(CampaignError::State(
                        "Tidegate civic settlement requires the authoritative Phase-6 institutional choice",
                    ))?;
                let recorded_disposition =
                    next.act_two_handoff_disposition
                        .ok_or(CampaignError::State(
                        "Tidegate civic settlement requires the authoritative Phase-7 disposition",
                    ))?;
                let recorded_mechanism =
                    next.act_two_handoff_mechanism.ok_or(CampaignError::State(
                        "Tidegate civic settlement requires the authoritative Phase-7 mechanism",
                    ))?;
                let recorded_historical_service = next.act_two_service_continuity.ok_or(
                    CampaignError::State(
                        "Tidegate civic settlement requires the authoritative historical Phase-7 service state",
                    ),
                )?;
                let recorded_remedy = next.act_two_hearing_remedy.ok_or(CampaignError::State(
                    "Tidegate civic settlement requires the authoritative Phase-8 hearing remedy",
                ))?;
                let recorded_aftermath = next.act_two_aftermath_service.ok_or(
                    CampaignError::State(
                        "Tidegate civic settlement requires the authoritative Phase-8 aftermath service state",
                    ),
                )?;
                let recorded_recovery = next.act_two_recovery_state.ok_or(CampaignError::State(
                    "Tidegate civic settlement requires the authoritative Phase-8 recovery state",
                ))?;
                let recorded_implementation_operation = next
                    .act_two_implementation_operation
                    .ok_or(CampaignError::State(
                        "Tidegate civic settlement requires the authoritative Phase-9 operation",
                    ))?;
                let recorded_implementation_artifact =
                    next.act_two_implementation_artifact
                        .ok_or(CampaignError::State(
                            "Tidegate civic settlement requires the authoritative Phase-9 artifact",
                        ))?;
                let recorded_counterparty_response =
                    next.act_two_counterparty_response
                        .ok_or(CampaignError::State(
                        "Tidegate civic settlement requires the authoritative Phase-10 response",
                    ))?;
                let recorded_counterparty_artifact = next
                    .act_two_counterparty_artifact
                    .ok_or(CampaignError::State(
                    "Tidegate civic settlement requires the authoritative Phase-10 local artifact",
                ))?;
                let recorded_downstream_operation =
                    next.act_two_downstream_operation
                        .ok_or(CampaignError::State(
                        "Tidegate civic settlement requires the authoritative Phase-11 operation",
                    ))?;
                let recorded_downstream_artifact = next
                    .act_two_downstream_artifact
                    .ok_or(CampaignError::State(
                    "Tidegate civic settlement requires the authoritative Phase-11 local artifact",
                ))?;

                if institutional_choice != recorded_choice
                    || handoff_disposition != recorded_disposition
                    || handoff_mechanism != recorded_mechanism
                    || historical_service_state != recorded_historical_service
                    || hearing_remedy != recorded_remedy
                    || aftermath_service_state != recorded_aftermath
                    || recovery_state != recorded_recovery
                    || implementation_operation != recorded_implementation_operation
                    || implementation_artifact != recorded_implementation_artifact
                    || counterparty_response != recorded_counterparty_response
                    || counterparty_artifact != recorded_counterparty_artifact
                    || downstream_operation != recorded_downstream_operation
                    || downstream_artifact != recorded_downstream_artifact
                {
                    return Err(CampaignError::State(
                        "Tidegate civic settlement input does not exactly match the authoritative Phase-6/7/8/9/10/11 tuple and local artifacts",
                    ));
                }

                let handoff_definition =
                    act_two_handoff_decision(recorded_choice, recorded_disposition);
                if handoff_definition.mechanism != recorded_mechanism
                    || handoff_definition.service_state != recorded_historical_service
                {
                    return Err(CampaignError::State(
                        "authoritative Phase-7 mechanism/service state is inconsistent at Tidegate civic settlement",
                    ));
                }
                let hearing_definition =
                    act_two_hearing_decision(recorded_historical_service, recorded_remedy);
                if hearing_definition.aftermath_service_state != recorded_aftermath
                    || hearing_definition.recovery_state != recorded_recovery
                {
                    return Err(CampaignError::State(
                        "authoritative Phase-8 aftermath/recovery state is inconsistent at Tidegate civic settlement",
                    ));
                }
                let implementation_definition = act_two_implementation_decision(
                    recorded_aftermath,
                    recorded_implementation_operation,
                )
                .ok_or(CampaignError::State(
                    "authoritative Phase-9 operation is unavailable for its retained aftermath at Tidegate civic settlement",
                ))?;
                if implementation_definition.required_recovery_state != recorded_recovery
                    || implementation_definition.artifact != recorded_implementation_artifact
                {
                    return Err(CampaignError::State(
                        "authoritative Phase-9 operation/artifact is inconsistent with its retained aftermath at Tidegate civic settlement",
                    ));
                }
                let counterparty_definition = act_two_counterparty_decision(
                    recorded_implementation_artifact,
                    recorded_counterparty_response,
                )
                .ok_or(CampaignError::State(
                    "authoritative Phase-10 response is unavailable for its retained Phase-9 artifact at Tidegate civic settlement",
                ))?;
                if counterparty_definition.acknowledgment_artifact != recorded_counterparty_artifact
                {
                    return Err(CampaignError::State(
                        "authoritative Phase-10 response/local artifact is inconsistent at Tidegate civic settlement",
                    ));
                }
                let downstream_definition = act_two_downstream_decision(
                    recorded_counterparty_artifact,
                    recorded_downstream_operation,
                )
                .ok_or(CampaignError::State(
                    "authoritative Phase-11 operation is unavailable for its retained Phase-10 artifact at Tidegate civic settlement",
                ))?;
                if downstream_definition.local_artifact != recorded_downstream_artifact {
                    return Err(CampaignError::State(
                        "authoritative Phase-11 operation/local artifact is inconsistent at Tidegate civic settlement",
                    ));
                }
                let expected_harbor_capacity = 1_u8
                    .checked_sub(downstream_definition.harbor_capacity_cost)
                    .expect("qualified Phase-11 Harbor capacity cost is bounded");
                if next.act_two_harbor_coordination_capacity != expected_harbor_capacity
                    || next.act_two_downstream_refusal_or_reroute_observed
                        != downstream_definition.refusal_or_reroute_observed
                {
                    return Err(CampaignError::State(
                        "Tidegate civic settlement requires the exact material Phase-11 Harbor state",
                    ));
                }

                let recorded_receipt = next.act_two_knowledge_receipt.ok_or(
                    CampaignError::LearningReceipt(
                        "Tidegate civic settlement requires the canonical institutional reasoning receipt",
                    ),
                )?;
                if receipt != recorded_receipt {
                    return Err(CampaignError::LearningReceipt(
                        "Tidegate civic settlement receipt does not match the recorded Phase-5 provenance",
                    ));
                }
                let learning_events = learning_events.ok_or(CampaignError::LearningReceipt(
                    "Tidegate civic settlement replay requires canonical learning authority",
                ))?;
                validate_act_two_knowledge_receipt(&next, receipt, learning_events)?;

                let nia = post_act_one_actor_definition(PostActOneActorId::NiaCalder);
                ensure_point_radius(event.actor_coord, TIDEGATE_SWITCHYARD.coord, nia.name)?;
                let decision = act_two_civic_consequence_decision(
                    recorded_downstream_artifact,
                    operation,
                )
                .ok_or(CampaignError::State(
                    "selected Tidegate civic-settlement operation is unavailable for the authoritative Phase-11 local artifact",
                ))?;
                let meshwright_capacity = next.faction(FactionId::Meshwrights).capacity;
                validate_act_two_civic_consequence_resources(
                    recorded_choice,
                    recorded_aftermath,
                    recorded_downstream_artifact,
                    decision,
                    next.act_two_emergency_authority_ticks,
                    meshwright_capacity,
                )?;

                let meshwright = next
                    .factions
                    .get_mut(&FactionId::Meshwrights)
                    .expect("stable Meshwright civic settlement faction");
                meshwright.capacity -= decision.meshwright_capacity_cost;
                meshwright.trust_basis_points = apply_signed_u16(
                    meshwright.trust_basis_points,
                    decision.meshwright_trust_delta,
                    10_000,
                );
                next.act_two_civic_consequence_operation = Some(operation);
                next.act_two_civic_consequence_artifact = Some(decision.local_artifact);
                next.act_two_civic_nonfulfillment_or_nonservice_observed =
                    decision.nonfulfillment_or_nonservice_observed;
            }
            CampaignEventKind::ActTwoLaborSettlementCompleted {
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
                civic_operation,
                civic_artifact,
                operation,
                receipt,
            } => {
                if next.current_objective() != CampaignObjectiveId::RelayCivicSettlementComplete {
                    return Err(CampaignError::State(
                        "Tidegate labor settlement is unreachable before act2.relay-civic-settlement-complete and may resolve only once",
                    ));
                }
                if next.act_two_labor_settlement_operation.is_some()
                    || next.act_two_labor_settlement_artifact.is_some()
                {
                    return Err(CampaignError::State(
                        "the Relay-17 Tidegate labor settlement already has one final operation",
                    ));
                }

                let recorded_choice = next
                    .act_two_institutional_choice
                    .ok_or(CampaignError::State(
                        "Tidegate labor settlement requires the authoritative Phase-6 institutional choice",
                    ))?;
                let recorded_disposition =
                    next.act_two_handoff_disposition
                        .ok_or(CampaignError::State(
                        "Tidegate labor settlement requires the authoritative Phase-7 disposition",
                    ))?;
                let recorded_mechanism =
                    next.act_two_handoff_mechanism.ok_or(CampaignError::State(
                        "Tidegate labor settlement requires the authoritative Phase-7 mechanism",
                    ))?;
                let recorded_historical_service = next.act_two_service_continuity.ok_or(
                    CampaignError::State(
                        "Tidegate labor settlement requires the authoritative historical Phase-7 service state",
                    ),
                )?;
                let recorded_remedy = next.act_two_hearing_remedy.ok_or(CampaignError::State(
                    "Tidegate labor settlement requires the authoritative Phase-8 hearing remedy",
                ))?;
                let recorded_aftermath = next.act_two_aftermath_service.ok_or(
                    CampaignError::State(
                        "Tidegate labor settlement requires the authoritative Phase-8 aftermath service state",
                    ),
                )?;
                let recorded_recovery = next.act_two_recovery_state.ok_or(CampaignError::State(
                    "Tidegate labor settlement requires the authoritative Phase-8 recovery state",
                ))?;
                let recorded_implementation_operation = next
                    .act_two_implementation_operation
                    .ok_or(CampaignError::State(
                        "Tidegate labor settlement requires the authoritative Phase-9 operation",
                    ))?;
                let recorded_implementation_artifact =
                    next.act_two_implementation_artifact
                        .ok_or(CampaignError::State(
                            "Tidegate labor settlement requires the authoritative Phase-9 artifact",
                        ))?;
                let recorded_counterparty_response =
                    next.act_two_counterparty_response
                        .ok_or(CampaignError::State(
                        "Tidegate labor settlement requires the authoritative Phase-10 response",
                    ))?;
                let recorded_counterparty_artifact = next
                    .act_two_counterparty_artifact
                    .ok_or(CampaignError::State(
                    "Tidegate labor settlement requires the authoritative Phase-10 local artifact",
                ))?;
                let recorded_downstream_operation =
                    next.act_two_downstream_operation
                        .ok_or(CampaignError::State(
                        "Tidegate labor settlement requires the authoritative Phase-11 operation",
                    ))?;
                let recorded_downstream_artifact = next
                    .act_two_downstream_artifact
                    .ok_or(CampaignError::State(
                    "Tidegate labor settlement requires the authoritative Phase-11 local artifact",
                ))?;
                let recorded_civic_operation =
                    next.act_two_civic_consequence_operation
                        .ok_or(CampaignError::State(
                        "Tidegate labor settlement requires the authoritative Phase-12 operation",
                    ))?;
                let recorded_civic_artifact = next
                    .act_two_civic_consequence_artifact
                    .ok_or(CampaignError::State(
                    "Tidegate labor settlement requires the authoritative Phase-12 local artifact",
                ))?;

                if institutional_choice != recorded_choice
                    || handoff_disposition != recorded_disposition
                    || handoff_mechanism != recorded_mechanism
                    || historical_service_state != recorded_historical_service
                    || hearing_remedy != recorded_remedy
                    || aftermath_service_state != recorded_aftermath
                    || recovery_state != recorded_recovery
                    || implementation_operation != recorded_implementation_operation
                    || implementation_artifact != recorded_implementation_artifact
                    || counterparty_response != recorded_counterparty_response
                    || counterparty_artifact != recorded_counterparty_artifact
                    || downstream_operation != recorded_downstream_operation
                    || downstream_artifact != recorded_downstream_artifact
                    || civic_operation != recorded_civic_operation
                    || civic_artifact != recorded_civic_artifact
                {
                    return Err(CampaignError::State(
                        "Tidegate labor settlement input does not exactly match the authoritative Phase-6/7/8/9/10/11/12 tuple and local artifacts",
                    ));
                }

                let handoff_definition =
                    act_two_handoff_decision(recorded_choice, recorded_disposition);
                if handoff_definition.mechanism != recorded_mechanism
                    || handoff_definition.service_state != recorded_historical_service
                {
                    return Err(CampaignError::State(
                        "authoritative Phase-7 mechanism/service state is inconsistent at Tidegate labor settlement",
                    ));
                }
                let hearing_definition =
                    act_two_hearing_decision(recorded_historical_service, recorded_remedy);
                if hearing_definition.aftermath_service_state != recorded_aftermath
                    || hearing_definition.recovery_state != recorded_recovery
                {
                    return Err(CampaignError::State(
                        "authoritative Phase-8 aftermath/recovery state is inconsistent at Tidegate labor settlement",
                    ));
                }
                let implementation_definition = act_two_implementation_decision(
                    recorded_aftermath,
                    recorded_implementation_operation,
                )
                .ok_or(CampaignError::State(
                    "authoritative Phase-9 operation is unavailable for its retained aftermath at Tidegate labor settlement",
                ))?;
                if implementation_definition.required_recovery_state != recorded_recovery
                    || implementation_definition.artifact != recorded_implementation_artifact
                {
                    return Err(CampaignError::State(
                        "authoritative Phase-9 operation/artifact is inconsistent at Tidegate labor settlement",
                    ));
                }
                let counterparty_definition = act_two_counterparty_decision(
                    recorded_implementation_artifact,
                    recorded_counterparty_response,
                )
                .ok_or(CampaignError::State(
                    "authoritative Phase-10 response is unavailable for its retained Phase-9 artifact at Tidegate labor settlement",
                ))?;
                if counterparty_definition.acknowledgment_artifact != recorded_counterparty_artifact
                {
                    return Err(CampaignError::State(
                        "authoritative Phase-10 response/local artifact is inconsistent at Tidegate labor settlement",
                    ));
                }
                let downstream_definition = act_two_downstream_decision(
                    recorded_counterparty_artifact,
                    recorded_downstream_operation,
                )
                .ok_or(CampaignError::State(
                    "authoritative Phase-11 operation is unavailable for its retained Phase-10 artifact at Tidegate labor settlement",
                ))?;
                if downstream_definition.local_artifact != recorded_downstream_artifact {
                    return Err(CampaignError::State(
                        "authoritative Phase-11 operation/local artifact is inconsistent at Tidegate labor settlement",
                    ));
                }
                let civic_definition = act_two_civic_consequence_decision(
                    recorded_downstream_artifact,
                    recorded_civic_operation,
                )
                .ok_or(CampaignError::State(
                    "authoritative Phase-12 operation is unavailable for its retained Phase-11 local artifact at Tidegate labor settlement",
                ))?;
                if civic_definition.local_artifact != recorded_civic_artifact
                    || next.act_two_civic_nonfulfillment_or_nonservice_observed
                        != civic_definition.nonfulfillment_or_nonservice_observed
                {
                    return Err(CampaignError::State(
                        "authoritative Phase-12 operation/local artifact is inconsistent at Tidegate labor settlement",
                    ));
                }

                let recorded_receipt = next.act_two_knowledge_receipt.ok_or(
                    CampaignError::LearningReceipt(
                        "Tidegate labor settlement requires the canonical institutional reasoning receipt",
                    ),
                )?;
                if receipt != recorded_receipt {
                    return Err(CampaignError::LearningReceipt(
                        "Tidegate labor settlement receipt does not match the recorded Phase-5 provenance",
                    ));
                }
                let learning_events = learning_events.ok_or(CampaignError::LearningReceipt(
                    "Tidegate labor settlement replay requires canonical learning authority",
                ))?;
                validate_act_two_knowledge_receipt(&next, receipt, learning_events)?;

                let tamsin = post_act_one_actor_definition(PostActOneActorId::TamsinVale);
                ensure_point_radius(event.actor_coord, TIDEGATE_SWITCHYARD.coord, tamsin.name)?;
                let decision =
                    act_two_labor_settlement_decision(recorded_civic_artifact, operation).ok_or(
                        CampaignError::State(
                            "selected Tidegate labor-settlement operation is unavailable for the authoritative Phase-12 local artifact",
                        ),
                    )?;
                validate_act_two_labor_settlement_resources(
                    recorded_choice,
                    recorded_aftermath,
                    recorded_civic_artifact,
                    decision,
                    next.act_two_emergency_authority_ticks,
                    next.phase_three_relief_capacity,
                )?;

                next.phase_three_relief_capacity -= decision.relief_capacity_cost;
                let harbor = next
                    .factions
                    .get_mut(&FactionId::HarborMutual)
                    .expect("stable Harbor Mutual labor-settlement faction");
                harbor.trust_basis_points = apply_signed_u16(
                    harbor.trust_basis_points,
                    decision.harbor_trust_delta,
                    10_000,
                );
                next.act_two_labor_settlement_operation = Some(operation);
                next.act_two_labor_settlement_artifact = Some(decision.local_artifact);
                next.act_two_labor_duty_completed = decision.labor_duty_completed;
                next.act_two_unresolved_load_observed = decision.unresolved_load_observed;
            }
            CampaignEventKind::ActTwoPublicResourceConsequenceCompleted {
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
                civic_operation,
                civic_artifact,
                labor_operation,
                labor_artifact,
                labor_duty_completed,
                unresolved_load_observed,
                civic_actor,
                operation,
                receipt,
            } => {
                if next.current_objective() != CampaignObjectiveId::RelayLaborSettlementComplete {
                    return Err(CampaignError::State(
                        "Breakwater public-resource consequence is unreachable before exactly act2.relay-labor-settlement-complete and may complete only once",
                    ));
                }
                if next.act_two_public_resource_operation.is_some()
                    || next.act_two_public_resource_artifact.is_some()
                {
                    return Err(CampaignError::State(
                        "Breakwater public-resource consequence already has one final operation",
                    ));
                }
                if civic_actor != ActTwoActorId::MaraKeene {
                    return Err(CampaignError::State(
                        "Breakwater public-resource consequence requires Mara Keene as the existing civic accountability actor",
                    ));
                }

                let learning_events = learning_events.ok_or(CampaignError::LearningReceipt(
                    "Breakwater public-resource replay requires canonical learning authority",
                ))?;
                let input = ActTwoPhase13AuthorityInput {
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
                    civic_operation,
                    civic_artifact,
                    labor_operation,
                    labor_artifact,
                    labor_duty_completed,
                    unresolved_load_observed,
                    receipt,
                };
                validate_act_two_phase13_authority(&next, input, learning_events)?;

                let mara = act_two_actor_definition(ActTwoActorId::MaraKeene);
                ensure_point_radius(event.actor_coord, BREAKWATER_FORUM.coord, mara.name)?;
                let decision = act_two_public_resource_decision(labor_artifact, operation).ok_or(
                    CampaignError::State(
                        "selected Breakwater public-resource operation is unavailable for the authoritative Phase-13 local labor artifact",
                    ),
                )?;
                let review_capacity = next.faction(FactionId::ReviewBench).capacity;
                validate_act_two_public_resource_resources(
                    institutional_choice,
                    aftermath_service_state,
                    labor_artifact,
                    labor_duty_completed,
                    decision,
                    next.act_two_emergency_authority_ticks,
                    review_capacity,
                )?;

                let review = next
                    .factions
                    .get_mut(&FactionId::ReviewBench)
                    .expect("stable Review Bench public-resource faction");
                review.capacity -= decision.review_capacity_cost;
                review.trust_basis_points = apply_signed_u16(
                    review.trust_basis_points,
                    decision.review_bench_trust_delta,
                    10_000,
                );
                next.act_two_public_resource_operation = Some(operation);
                next.act_two_public_resource_artifact = Some(decision.local_artifact);
                next.act_two_public_resource_allocation_completed = decision.allocation_completed;
                next.act_two_public_accountability_observed = decision.accountability_observed;
            }
            CampaignEventKind::ActTwoCivicDocketConsequenceCompleted {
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
                civic_operation,
                civic_artifact,
                labor_operation,
                labor_artifact,
                labor_duty_completed,
                unresolved_load_observed,
                public_operation,
                public_artifact,
                public_allocation_completed,
                public_accountability_observed,
                registry_actor,
                operation,
                receipt,
            } => {
                if next.current_objective() != CampaignObjectiveId::RelayPublicResourceComplete
                    || next.events.len() != 26
                    || next.last_event_sequence != 26
                {
                    return Err(CampaignError::State(
                        "Registry civic-docket consequence is unreachable before exactly the 26-event act2.relay-public-resource-complete boundary and may complete only once",
                    ));
                }
                if next.act_two_civic_docket_operation.is_some()
                    || next.act_two_civic_docket_artifact.is_some()
                {
                    return Err(CampaignError::State(
                        "Registry civic-docket consequence already has one final operation",
                    ));
                }
                if registry_actor != NamedActorId::MiraVoss {
                    return Err(CampaignError::State(
                        "Registry civic-docket consequence requires Mira Voss as the existing Registry review clerk",
                    ));
                }
                let learning_events = learning_events.ok_or(CampaignError::LearningReceipt(
                    "Registry civic-docket replay requires canonical learning authority",
                ))?;
                let input = ActTwoPhase14AuthorityInput {
                    phase13: ActTwoPhase13AuthorityInput {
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
                        civic_operation,
                        civic_artifact,
                        labor_operation,
                        labor_artifact,
                        labor_duty_completed,
                        unresolved_load_observed,
                        receipt,
                    },
                    public_operation,
                    public_artifact,
                    public_allocation_completed,
                    public_accountability_observed,
                };
                validate_act_two_phase14_authority(&next, input, learning_events)?;
                let mira = actor_definition(NamedActorId::MiraVoss);
                ensure_content_location(event.actor_coord, mira.location, mira.name)?;
                let decision = act_two_civic_docket_decision(public_artifact, operation).ok_or(
                    CampaignError::State(
                        "selected Registry civic-docket operation is unavailable for the authoritative Phase-14 local public-resource artifact",
                    ),
                )?;
                validate_act_two_civic_docket_resources(
                    institutional_choice,
                    aftermath_service_state,
                    public_artifact,
                    public_allocation_completed,
                    public_accountability_observed,
                    decision,
                    next.act_two_emergency_authority_ticks,
                )?;
                let review = next
                    .factions
                    .get_mut(&FactionId::ReviewBench)
                    .expect("stable Review Bench civic-docket faction");
                review.trust_basis_points = apply_signed_u16(
                    review.trust_basis_points,
                    decision.review_bench_trust_delta,
                    10_000,
                );
                next.act_two_civic_docket_operation = Some(operation);
                next.act_two_civic_docket_artifact = Some(decision.local_artifact);
                next.act_two_civic_docket_review_admitted = decision.review_admitted;
                next.act_two_civic_docket_accountability_recorded =
                    decision.accountability_recorded;
            }
            CampaignEventKind::ActTwoPublicNoticeConsequenceCompleted {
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
                civic_operation,
                civic_artifact,
                labor_operation,
                labor_artifact,
                labor_duty_completed,
                unresolved_load_observed,
                public_operation,
                public_artifact,
                public_allocation_completed,
                public_accountability_observed,
                docket_operation,
                docket_artifact,
                docket_review_admitted,
                docket_accountability_recorded,
                public_actor,
                operation,
                receipt,
            } => {
                if next.current_objective() != CampaignObjectiveId::RelayCivicDocketComplete
                    || next.events.len() != 27
                    || next.last_event_sequence != 27
                {
                    return Err(CampaignError::State(
                        "Public Key Lab publication is unreachable before exactly the 27-event act2.relay-civic-docket-complete boundary and may complete only once",
                    ));
                }
                if next.act_two_public_notice_operation.is_some()
                    || next.act_two_public_notice_artifact.is_some()
                {
                    return Err(CampaignError::State(
                        "Public Key Lab publication already has one final operation",
                    ));
                }
                if public_actor != NamedActorId::JunPark {
                    return Err(CampaignError::State(
                        "Public Key Lab publication requires Jun Park as the existing civic publication actor",
                    ));
                }
                let learning_events = learning_events.ok_or(CampaignError::LearningReceipt(
                    "Public Key Lab publication replay requires canonical learning authority",
                ))?;
                let input = ActTwoPhase15AuthorityInput {
                    phase14: ActTwoPhase14AuthorityInput {
                        phase13: ActTwoPhase13AuthorityInput {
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
                            civic_operation,
                            civic_artifact,
                            labor_operation,
                            labor_artifact,
                            labor_duty_completed,
                            unresolved_load_observed,
                            receipt,
                        },
                        public_operation,
                        public_artifact,
                        public_allocation_completed,
                        public_accountability_observed,
                    },
                    docket_operation,
                    docket_artifact,
                    docket_review_admitted,
                    docket_accountability_recorded,
                };
                validate_act_two_phase15_authority(&next, input, learning_events)?;
                let jun = actor_definition(NamedActorId::JunPark);
                ensure_content_location(event.actor_coord, jun.location, jun.name)?;
                let decision = act_two_public_notice_decision(docket_artifact, operation).ok_or(
                    CampaignError::State(
                        "selected Public Key Lab publication operation is unavailable for the authoritative Phase-15 civic-docket artifact",
                    ),
                )?;
                validate_act_two_public_notice_resources(
                    institutional_choice,
                    aftermath_service_state,
                    docket_artifact,
                    docket_review_admitted,
                    docket_accountability_recorded,
                    decision,
                    next.act_two_emergency_authority_ticks,
                )?;
                let meshwrights = next
                    .factions
                    .get_mut(&FactionId::Meshwrights)
                    .expect("stable Meshwright civic-publication faction");
                meshwrights.trust_basis_points = apply_signed_u16(
                    meshwrights.trust_basis_points,
                    decision.meshwright_trust_delta,
                    10_000,
                );
                next.act_two_public_notice_operation = Some(operation);
                next.act_two_public_notice_artifact = Some(decision.local_artifact);
                next.act_two_public_review_notice_published = decision.review_notice_published;
                next.act_two_public_accountability_index_published =
                    decision.accountability_index_published;
                next.act_two_public_visibility_recorded = decision.public_visibility_recorded;
            }
            CampaignEventKind::ActTwoCivicWatchBulletinCompleted {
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
                civic_operation,
                civic_artifact,
                labor_operation,
                labor_artifact,
                labor_duty_completed,
                unresolved_load_observed,
                public_operation,
                public_artifact,
                public_allocation_completed,
                public_accountability_observed,
                docket_operation,
                docket_artifact,
                docket_review_admitted,
                docket_accountability_recorded,
                public_notice_operation,
                public_notice_artifact,
                review_notice_published,
                accountability_index_published,
                public_visibility_recorded,
                civic_actor,
                operation,
                receipt,
            } => {
                if next.current_objective() != CampaignObjectiveId::RelayPublicNoticeComplete
                    || next.events.len() != 28
                    || next.last_event_sequence != 28
                {
                    return Err(CampaignError::State(
                        "Harbor civic watch is unreachable before exactly the 28-event act2.relay-public-notice-complete boundary and may complete only once",
                    ));
                }
                if next.act_two_civic_watch_operation.is_some()
                    || next.act_two_civic_watch_artifact.is_some()
                {
                    return Err(CampaignError::State(
                        "Harbor civic watch already has one final bulletin operation",
                    ));
                }
                if civic_actor != NamedActorId::ImaniCross {
                    return Err(CampaignError::State(
                        "Harbor civic watch requires Imani Cross as the existing civic readership actor",
                    ));
                }
                let learning_events = learning_events.ok_or(CampaignError::LearningReceipt(
                    "Harbor civic-watch replay requires canonical learning authority",
                ))?;
                let input = ActTwoPhase16AuthorityInput {
                    phase15: ActTwoPhase15AuthorityInput {
                        phase14: ActTwoPhase14AuthorityInput {
                            phase13: ActTwoPhase13AuthorityInput {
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
                                civic_operation,
                                civic_artifact,
                                labor_operation,
                                labor_artifact,
                                labor_duty_completed,
                                unresolved_load_observed,
                                receipt,
                            },
                            public_operation,
                            public_artifact,
                            public_allocation_completed,
                            public_accountability_observed,
                        },
                        docket_operation,
                        docket_artifact,
                        docket_review_admitted,
                        docket_accountability_recorded,
                    },
                    public_notice_operation,
                    public_notice_artifact,
                    review_notice_published,
                    accountability_index_published,
                    public_visibility_recorded,
                };
                validate_act_two_phase16_authority(&next, input, learning_events)?;
                let imani = actor_definition(NamedActorId::ImaniCross);
                ensure_content_location(event.actor_coord, imani.location, imani.name)?;
                let decision = act_two_civic_watch_decision(public_notice_artifact, operation)
                    .ok_or(CampaignError::State(
                        "selected Harbor civic-watch operation is unavailable for the authoritative Phase-16 public-notice artifact",
                    ))?;
                validate_act_two_civic_watch_resources(
                    input.public_notice_artifact,
                    input.review_notice_published,
                    input.accountability_index_published,
                    input.public_visibility_recorded,
                    input.phase15.docket_review_admitted,
                    decision,
                    next.act_two_emergency_authority_ticks,
                )?;
                let harbor = next
                    .factions
                    .get_mut(&FactionId::HarborMutual)
                    .expect("stable Harbor Mutual civic-readership faction");
                harbor.trust_basis_points = apply_signed_u16(
                    harbor.trust_basis_points,
                    decision.harbor_trust_delta,
                    10_000,
                );
                next.act_two_civic_watch_operation = Some(operation);
                next.act_two_civic_watch_artifact = Some(decision.local_artifact);
                next.act_two_review_watch_completed = decision.review_watch_completed;
                next.act_two_accountability_watch_completed =
                    decision.accountability_watch_completed;
                next.act_two_civic_readership_visible = decision.civic_readership_visible;
            }
            CampaignEventKind::ActTwoPublicAnnotationCompleted {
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
                civic_operation,
                civic_artifact,
                labor_operation,
                labor_artifact,
                labor_duty_completed,
                unresolved_load_observed,
                public_operation,
                public_artifact,
                public_allocation_completed,
                public_accountability_observed,
                docket_operation,
                docket_artifact,
                docket_review_admitted,
                docket_accountability_recorded,
                public_notice_operation,
                public_notice_artifact,
                review_notice_published,
                accountability_index_published,
                public_visibility_recorded,
                civic_watch_operation,
                civic_watch_artifact,
                review_watch_completed,
                accountability_watch_completed,
                civic_readership_visible,
                annotation_actor,
                operation,
                receipt,
            } => {
                if next.current_objective() != CampaignObjectiveId::RelayCivicWatchComplete
                    || next.events.len() != 29
                    || next.last_event_sequence != 29
                {
                    return Err(CampaignError::State(
                        "Charter public annotation is unreachable before exactly the 29-event act2.relay-civic-watch-complete boundary and may complete only once",
                    ));
                }
                if next.act_two_public_annotation_operation.is_some()
                    || next.act_two_public_annotation_artifact.is_some()
                {
                    return Err(CampaignError::State(
                        "Charter public annotation already has one final cross-tendency reply",
                    ));
                }
                if annotation_actor != NamedActorId::SableQuine {
                    return Err(CampaignError::State(
                        "Charter public annotation requires Sable Quine as the existing cross-tendency civic participant",
                    ));
                }
                let learning_events = learning_events.ok_or(CampaignError::LearningReceipt(
                    "Charter public-annotation replay requires canonical learning authority",
                ))?;
                let input = ActTwoPhase17AuthorityInput {
                    phase16: ActTwoPhase16AuthorityInput {
                        phase15: ActTwoPhase15AuthorityInput {
                            phase14: ActTwoPhase14AuthorityInput {
                                phase13: ActTwoPhase13AuthorityInput {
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
                                    civic_operation,
                                    civic_artifact,
                                    labor_operation,
                                    labor_artifact,
                                    labor_duty_completed,
                                    unresolved_load_observed,
                                    receipt,
                                },
                                public_operation,
                                public_artifact,
                                public_allocation_completed,
                                public_accountability_observed,
                            },
                            docket_operation,
                            docket_artifact,
                            docket_review_admitted,
                            docket_accountability_recorded,
                        },
                        public_notice_operation,
                        public_notice_artifact,
                        review_notice_published,
                        accountability_index_published,
                        public_visibility_recorded,
                    },
                    civic_watch_operation,
                    civic_watch_artifact,
                    review_watch_completed,
                    accountability_watch_completed,
                    civic_readership_visible,
                };
                validate_act_two_phase17_authority(&next, input, learning_events)?;
                let sable = actor_definition(NamedActorId::SableQuine);
                ensure_content_location(event.actor_coord, sable.location, sable.name)?;
                let decision = act_two_public_annotation_decision(civic_watch_artifact, operation)
                    .ok_or(CampaignError::State(
                        "selected Charter public-annotation operation is unavailable for the authoritative Phase-17 Harbor civic-watch artifact",
                    ))?;
                validate_act_two_public_annotation_resources(
                    civic_watch_artifact,
                    review_watch_completed,
                    accountability_watch_completed,
                    civic_readership_visible,
                    docket_review_admitted,
                    decision,
                    next.act_two_emergency_authority_ticks,
                )?;
                let charter = next
                    .factions
                    .get_mut(&FactionId::CharterLeague)
                    .expect("stable Charter League public-discourse faction");
                charter.trust_basis_points = apply_signed_u16(
                    charter.trust_basis_points,
                    decision.charter_trust_delta,
                    10_000,
                );
                next.act_two_public_annotation_operation = Some(operation);
                next.act_two_public_annotation_artifact = Some(decision.local_artifact);
                next.act_two_review_annotation_completed = decision.review_annotation_completed;
                next.act_two_accountability_annotation_completed =
                    decision.accountability_annotation_completed;
                next.act_two_cross_tendency_public_discourse_visible =
                    decision.cross_tendency_visible;
            }
            CampaignEventKind::ActTwoPublicReasoningAcknowledged {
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
                civic_operation,
                civic_artifact,
                labor_operation,
                labor_artifact,
                labor_duty_completed,
                unresolved_load_observed,
                public_operation,
                public_artifact,
                public_allocation_completed,
                public_accountability_observed,
                docket_operation,
                docket_artifact,
                docket_review_admitted,
                docket_accountability_recorded,
                public_notice_operation,
                public_notice_artifact,
                review_notice_published,
                accountability_index_published,
                public_visibility_recorded,
                civic_watch_operation,
                civic_watch_artifact,
                review_watch_completed,
                accountability_watch_completed,
                civic_readership_visible,
                annotation_actor,
                annotation_operation,
                annotation_artifact,
                review_annotation_completed,
                accountability_annotation_completed,
                cross_tendency_public_discourse_visible,
                reasoning_actor,
                operation,
                receipt,
            } => {
                if next.current_objective()
                    != CampaignObjectiveId::RelayCrossTendencyAnnotationComplete
                    || next.events.len() != 30
                    || next.last_event_sequence != 30
                {
                    return Err(CampaignError::State(
                        "Tidegate public reasoning is unreachable before exactly the 30-event act2.relay-cross-tendency-annotation-complete boundary and may complete only once",
                    ));
                }
                if next.act_two_public_reasoning_operation.is_some()
                    || next.act_two_public_reasoning_artifact.is_some()
                {
                    return Err(CampaignError::State(
                        "Tidegate public reasoning already has one final acknowledgment/dissent-register consequence",
                    ));
                }
                if annotation_actor != NamedActorId::SableQuine {
                    return Err(CampaignError::State(
                        "Tidegate public reasoning must retain Sable Quine as the historical Phase-18 annotation actor",
                    ));
                }
                if reasoning_actor != PostActOneActorId::RafiSoren {
                    return Err(CampaignError::State(
                        "Tidegate public reasoning requires Rafi Soren as the existing continuity-clerk public-record reader",
                    ));
                }
                let learning_events = learning_events.ok_or(CampaignError::LearningReceipt(
                    "Tidegate public-reasoning replay requires canonical learning authority",
                ))?;
                let phase17 = ActTwoPhase17AuthorityInput {
                    phase16: ActTwoPhase16AuthorityInput {
                        phase15: ActTwoPhase15AuthorityInput {
                            phase14: ActTwoPhase14AuthorityInput {
                                phase13: ActTwoPhase13AuthorityInput {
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
                                    civic_operation,
                                    civic_artifact,
                                    labor_operation,
                                    labor_artifact,
                                    labor_duty_completed,
                                    unresolved_load_observed,
                                    receipt,
                                },
                                public_operation,
                                public_artifact,
                                public_allocation_completed,
                                public_accountability_observed,
                            },
                            docket_operation,
                            docket_artifact,
                            docket_review_admitted,
                            docket_accountability_recorded,
                        },
                        public_notice_operation,
                        public_notice_artifact,
                        review_notice_published,
                        accountability_index_published,
                        public_visibility_recorded,
                    },
                    civic_watch_operation,
                    civic_watch_artifact,
                    review_watch_completed,
                    accountability_watch_completed,
                    civic_readership_visible,
                };
                let input = ActTwoPhase18AuthorityInput {
                    phase17,
                    annotation_operation,
                    annotation_artifact,
                    review_annotation_completed,
                    accountability_annotation_completed,
                    cross_tendency_public_discourse_visible,
                };
                validate_act_two_phase18_authority(&next, input, learning_events)?;
                ensure_point_radius(event.actor_coord, TIDEGATE_SWITCHYARD.coord, "Rafi Soren")?;
                let decision = act_two_public_reasoning_decision(annotation_artifact, operation)
                    .ok_or(CampaignError::State(
                        "selected Tidegate public-reasoning operation is unavailable for the authoritative Phase-18 Charter annotation artifact",
                    ))?;
                validate_act_two_public_reasoning_resources(
                    annotation_artifact,
                    review_annotation_completed,
                    accountability_annotation_completed,
                    cross_tendency_public_discourse_visible,
                    docket_review_admitted,
                    decision,
                    next.act_two_emergency_authority_ticks,
                )?;
                let review_bench = next
                    .factions
                    .get_mut(&FactionId::ReviewBench)
                    .expect("stable Review Bench public-reasoning faction");
                review_bench.trust_basis_points = apply_signed_u16(
                    review_bench.trust_basis_points,
                    decision.review_bench_trust_delta,
                    10_000,
                );
                next.act_two_public_reasoning_operation = Some(operation);
                next.act_two_public_reasoning_artifact = Some(decision.local_artifact);
                next.act_two_review_contestability_acknowledged =
                    decision.review_contestability_acknowledged;
                next.act_two_accountability_dissent_registered =
                    decision.accountability_dissent_registered;
                next.act_two_public_reasoning_visible = decision.public_reasoning_visible;
            }
            CampaignEventKind::ActTwoPublicAnswerabilityResponded {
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
                civic_operation,
                civic_artifact,
                labor_operation,
                labor_artifact,
                labor_duty_completed,
                unresolved_load_observed,
                public_operation,
                public_artifact,
                public_allocation_completed,
                public_accountability_observed,
                docket_operation,
                docket_artifact,
                docket_review_admitted,
                docket_accountability_recorded,
                public_notice_operation,
                public_notice_artifact,
                review_notice_published,
                accountability_index_published,
                public_visibility_recorded,
                civic_watch_operation,
                civic_watch_artifact,
                review_watch_completed,
                accountability_watch_completed,
                civic_readership_visible,
                annotation_actor,
                annotation_operation,
                annotation_artifact,
                review_annotation_completed,
                accountability_annotation_completed,
                cross_tendency_public_discourse_visible,
                reasoning_actor,
                reasoning_operation,
                reasoning_artifact,
                review_contestability_acknowledged,
                accountability_dissent_registered,
                public_reasoning_visible,
                response_actor,
                operation,
                receipt,
            } => {
                if next.current_objective()
                    != CampaignObjectiveId::RelayPublicReasoningAcknowledgmentComplete
                    || next.events.len() != 31
                    || next.last_event_sequence != 31
                {
                    return Err(CampaignError::State(
                        "Harbor public answerability is unreachable before exactly the 31-event act2.relay-public-reasoning-acknowledgment-complete boundary and may complete only once",
                    ));
                }
                if next.act_two_public_answerability_operation.is_some()
                    || next.act_two_public_answerability_artifact.is_some()
                {
                    return Err(CampaignError::State(
                        "Harbor public answerability already has one final deliberative response consequence",
                    ));
                }
                if annotation_actor != NamedActorId::SableQuine {
                    return Err(CampaignError::State(
                        "Harbor public answerability must retain Sable Quine as the historical Phase-18 annotation actor",
                    ));
                }
                if reasoning_actor != PostActOneActorId::RafiSoren {
                    return Err(CampaignError::State(
                        "Harbor public answerability must retain Rafi Soren as the historical Phase-19 public-reasoning reader",
                    ));
                }
                if response_actor != NamedActorId::ImaniCross {
                    return Err(CampaignError::State(
                        "Harbor public answerability requires Imani Cross in her established public-evidence-tutor role",
                    ));
                }
                let learning_events = learning_events.ok_or(CampaignError::LearningReceipt(
                    "Harbor public-answerability replay requires canonical learning authority",
                ))?;
                let phase17 = ActTwoPhase17AuthorityInput {
                    phase16: ActTwoPhase16AuthorityInput {
                        phase15: ActTwoPhase15AuthorityInput {
                            phase14: ActTwoPhase14AuthorityInput {
                                phase13: ActTwoPhase13AuthorityInput {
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
                                    civic_operation,
                                    civic_artifact,
                                    labor_operation,
                                    labor_artifact,
                                    labor_duty_completed,
                                    unresolved_load_observed,
                                    receipt,
                                },
                                public_operation,
                                public_artifact,
                                public_allocation_completed,
                                public_accountability_observed,
                            },
                            docket_operation,
                            docket_artifact,
                            docket_review_admitted,
                            docket_accountability_recorded,
                        },
                        public_notice_operation,
                        public_notice_artifact,
                        review_notice_published,
                        accountability_index_published,
                        public_visibility_recorded,
                    },
                    civic_watch_operation,
                    civic_watch_artifact,
                    review_watch_completed,
                    accountability_watch_completed,
                    civic_readership_visible,
                };
                let phase18 = ActTwoPhase18AuthorityInput {
                    phase17,
                    annotation_operation,
                    annotation_artifact,
                    review_annotation_completed,
                    accountability_annotation_completed,
                    cross_tendency_public_discourse_visible,
                };
                let input = ActTwoPhase19AuthorityInput {
                    phase18,
                    reasoning_operation,
                    reasoning_artifact,
                    review_contestability_acknowledged,
                    accountability_dissent_registered,
                    public_reasoning_visible,
                };
                validate_act_two_phase19_authority(&next, input, learning_events)?;
                let imani = actor_definition(NamedActorId::ImaniCross);
                ensure_content_location(event.actor_coord, imani.location, imani.name)?;
                let decision = act_two_public_answerability_decision(reasoning_artifact, operation)
                    .ok_or(CampaignError::State(
                        "selected Harbor public-answerability operation is unavailable for the authoritative Phase-19 Tidegate public-reasoning artifact",
                    ))?;
                validate_act_two_public_answerability_resources(
                    reasoning_artifact,
                    review_contestability_acknowledged,
                    accountability_dissent_registered,
                    public_reasoning_visible,
                    docket_review_admitted,
                    decision,
                    next.act_two_emergency_authority_ticks,
                )?;
                let harbor = next
                    .factions
                    .get_mut(&FactionId::HarborMutual)
                    .expect("stable Harbor Mutual public-answerability faction");
                harbor.trust_basis_points = apply_signed_u16(
                    harbor.trust_basis_points,
                    decision.harbor_trust_delta,
                    10_000,
                );
                next.act_two_public_answerability_operation = Some(operation);
                next.act_two_public_answerability_artifact = Some(decision.local_artifact);
                next.act_two_review_answerability_replied = decision.review_answerability_replied;
                next.act_two_dissent_civic_memory_recorded = decision.dissent_civic_memory_recorded;
                next.act_two_public_answerability_visible = decision.public_answerability_visible;
            }
            CampaignEventKind::ActTwoCivicSynthesisRecorded {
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
                civic_operation,
                civic_artifact,
                labor_operation,
                labor_artifact,
                labor_duty_completed,
                unresolved_load_observed,
                public_operation,
                public_artifact,
                public_allocation_completed,
                public_accountability_observed,
                docket_operation,
                docket_artifact,
                docket_review_admitted,
                docket_accountability_recorded,
                public_notice_operation,
                public_notice_artifact,
                review_notice_published,
                accountability_index_published,
                public_visibility_recorded,
                civic_watch_operation,
                civic_watch_artifact,
                review_watch_completed,
                accountability_watch_completed,
                civic_readership_visible,
                annotation_actor,
                annotation_operation,
                annotation_artifact,
                review_annotation_completed,
                accountability_annotation_completed,
                cross_tendency_public_discourse_visible,
                reasoning_actor,
                reasoning_operation,
                reasoning_artifact,
                review_contestability_acknowledged,
                accountability_dissent_registered,
                public_reasoning_visible,
                response_actor,
                answerability_operation,
                answerability_artifact,
                review_answerability_replied,
                dissent_civic_memory_recorded,
                public_answerability_visible,
                synthesis_actor,
                operation,
                receipt,
            } => {
                if next.current_objective() != CampaignObjectiveId::RelayPublicAnswerabilityComplete
                    || next.events.len() != 32
                    || next.last_event_sequence != 32
                {
                    return Err(CampaignError::State(
                        "Breakwater civic synthesis is unreachable before exactly the 32-event act2.relay-public-answerability-complete boundary and may complete only once",
                    ));
                }
                if next.act_two_civic_synthesis_operation.is_some()
                    || next.act_two_civic_synthesis_artifact.is_some()
                {
                    return Err(CampaignError::State(
                        "Breakwater civic synthesis already has one final public-teaching consequence",
                    ));
                }
                if annotation_actor != NamedActorId::SableQuine {
                    return Err(CampaignError::State(
                        "Breakwater civic synthesis must retain Sable Quine as the historical Phase-18 annotation actor",
                    ));
                }
                if reasoning_actor != PostActOneActorId::RafiSoren {
                    return Err(CampaignError::State(
                        "Breakwater civic synthesis must retain Rafi Soren as the historical Phase-19 public-reasoning reader",
                    ));
                }
                if response_actor != NamedActorId::ImaniCross {
                    return Err(CampaignError::State(
                        "Breakwater civic synthesis must retain Imani Cross as the historical Phase-20 public-answerability responder",
                    ));
                }
                if synthesis_actor != ActTwoActorId::MaraKeene {
                    return Err(CampaignError::State(
                        "Breakwater civic synthesis requires Mara Keene through the inspectable-trail function already authored into her Breakwater ordinary-review convenor role, without exercising ordinary-review, admission, or resource authority",
                    ));
                }
                let learning_events = learning_events.ok_or(CampaignError::LearningReceipt(
                    "Breakwater civic-synthesis replay requires canonical learning authority",
                ))?;
                let phase17 = ActTwoPhase17AuthorityInput {
                    phase16: ActTwoPhase16AuthorityInput {
                        phase15: ActTwoPhase15AuthorityInput {
                            phase14: ActTwoPhase14AuthorityInput {
                                phase13: ActTwoPhase13AuthorityInput {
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
                                    civic_operation,
                                    civic_artifact,
                                    labor_operation,
                                    labor_artifact,
                                    labor_duty_completed,
                                    unresolved_load_observed,
                                    receipt,
                                },
                                public_operation,
                                public_artifact,
                                public_allocation_completed,
                                public_accountability_observed,
                            },
                            docket_operation,
                            docket_artifact,
                            docket_review_admitted,
                            docket_accountability_recorded,
                        },
                        public_notice_operation,
                        public_notice_artifact,
                        review_notice_published,
                        accountability_index_published,
                        public_visibility_recorded,
                    },
                    civic_watch_operation,
                    civic_watch_artifact,
                    review_watch_completed,
                    accountability_watch_completed,
                    civic_readership_visible,
                };
                let phase18 = ActTwoPhase18AuthorityInput {
                    phase17,
                    annotation_operation,
                    annotation_artifact,
                    review_annotation_completed,
                    accountability_annotation_completed,
                    cross_tendency_public_discourse_visible,
                };
                let phase19 = ActTwoPhase19AuthorityInput {
                    phase18,
                    reasoning_operation,
                    reasoning_artifact,
                    review_contestability_acknowledged,
                    accountability_dissent_registered,
                    public_reasoning_visible,
                };
                let input = ActTwoPhase20AuthorityInput {
                    phase19,
                    answerability_operation,
                    answerability_artifact,
                    review_answerability_replied,
                    dissent_civic_memory_recorded,
                    public_answerability_visible,
                };
                validate_act_two_phase20_authority(&next, input, learning_events)?;
                let mara = act_two_actor_definition(ActTwoActorId::MaraKeene);
                ensure_point_radius(event.actor_coord, BREAKWATER_FORUM.coord, mara.name)?;
                let decision = act_two_civic_synthesis_decision(answerability_artifact, operation)
                    .ok_or(CampaignError::State(
                        "selected Breakwater civic-synthesis operation is unavailable for the authoritative Phase-20 Harbor public-answerability artifact",
                    ))?;
                validate_act_two_civic_synthesis_resources(
                    answerability_artifact,
                    review_answerability_replied,
                    dissent_civic_memory_recorded,
                    public_answerability_visible,
                    docket_review_admitted,
                    decision,
                    next.act_two_emergency_authority_ticks,
                )?;
                next.act_two_civic_synthesis_operation = Some(operation);
                next.act_two_civic_synthesis_artifact = Some(decision.local_artifact);
                next.act_two_review_answerability_synthesized =
                    decision.review_answerability_synthesized;
                next.act_two_dissent_context_taught = decision.dissent_context_taught;
                next.act_two_public_civic_synthesis_visible =
                    decision.public_civic_synthesis_visible;
            }
        }
        next.last_event_sequence = event.event_sequence;
        next.events.push(event.clone());
        *self = next;
        Ok(())
    }

    fn commit(
        &mut self,
        actor: &str,
        coord: Coord,
        kind: CampaignEventKind,
    ) -> Result<(), CampaignError> {
        let event = CampaignEvent {
            event_sequence: self.last_event_sequence.saturating_add(1),
            actor: actor.to_string(),
            actor_coord: coord,
            kind,
        };
        self.apply_event(&event)
    }
}

impl Default for CampaignState {
    fn default() -> Self {
        Self::starter()
    }
}

fn ensure_contract(contract: CampaignContractId) -> Result<(), CampaignError> {
    if contract == BASIC_ACCESS_CONTRACT.id {
        Ok(())
    } else {
        Err(CampaignError::UnknownContract)
    }
}

fn ensure_argument(argument: ArgumentId) -> Result<(), CampaignError> {
    if argument == SIGNATURE_CONSENT_ARGUMENT.id {
        Ok(())
    } else {
        Err(CampaignError::UnknownArgument)
    }
}

fn ensure_evidence(evidence: EvidenceId) -> Result<(), CampaignError> {
    if evidence == EXCEPTION_NOTICE_07.id {
        Ok(())
    } else {
        Err(CampaignError::UnknownEvidence)
    }
}

fn ensure_location(coord: Coord, site: CampaignLocationId) -> Result<(), CampaignError> {
    let definition = campaign_location(site);
    ensure_point_radius(coord, definition.coord, definition.label)
}

fn ensure_content_location(
    coord: Coord,
    location: LocationRef,
    label: &'static str,
) -> Result<(), CampaignError> {
    ensure_point_radius(coord, location.coord(), label)
}

fn apply_signed_u16(value: u16, delta: i16, ceiling: u16) -> u16 {
    (i32::from(value) + i32::from(delta)).clamp(0, i32::from(ceiling)) as u16
}

fn apply_signed_u8(value: u8, delta: i8) -> u8 {
    (i16::from(value) + i16::from(delta)).clamp(0, i16::from(u8::MAX)) as u8
}

fn ensure_point_radius(
    coord: Coord,
    target: Coord,
    label: &'static str,
) -> Result<(), CampaignError> {
    if coord
        .x
        .abs_diff(target.x)
        .saturating_add(coord.y.abs_diff(target.y))
        <= CAMPAIGN_INTERACTION_RADIUS as u32
    {
        Ok(())
    } else {
        Err(CampaignError::Location {
            label,
            target,
            radius: CAMPAIGN_INTERACTION_RADIUS,
        })
    }
}

fn validate_actor(actor: &str) -> Result<(), CampaignError> {
    if actor.is_empty() || actor.len() > MAX_CAMPAIGN_ACTOR_BYTES {
        Err(CampaignError::InvalidActor {
            size: actor.len(),
            limit: MAX_CAMPAIGN_ACTOR_BYTES,
        })
    } else {
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CampaignError {
    Sequence {
        expected: u64,
        incoming: u64,
    },
    InvalidActor {
        size: usize,
        limit: usize,
    },
    EventCapacity(usize),
    Location {
        label: &'static str,
        target: Coord,
        radius: i32,
    },
    IncorrectVerdict {
        argument: ArgumentId,
        verdict: InferenceVerdict,
    },
    IncorrectDialogueChoice(DialogueChoiceId),
    IncorrectPhaseThreeScopeChoice(PhaseThreeScopeChoiceId),
    IncorrectPhaseThreeBargainChoice(PhaseThreeBargainChoiceId),
    CapacityCost {
        faction: FactionId,
        needed: u8,
        available: u8,
    },
    LearningReceipt(&'static str),
    State(&'static str),
    UnknownContract,
    UnknownArgument,
    UnknownEvidence,
}

impl fmt::Display for CampaignError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Sequence { expected, incoming } => {
                write!(
                    f,
                    "campaign event {incoming} does not match next {expected}"
                )
            }
            Self::InvalidActor { size, limit } => {
                write!(f, "campaign actor length {size} is outside 1..={limit}")
            }
            Self::EventCapacity(limit) => write!(f, "campaign event limit {limit} exceeded"),
            Self::Location {
                label,
                target,
                radius,
            } => write!(
                f,
                "{label} is at {},{} radius={radius}; move into reach first",
                target.x, target.y
            ),
            Self::IncorrectVerdict { argument, verdict } => write!(
                f,
                "{} verdict={} is rejected: {}",
                argument.key(),
                verdict.key(),
                SIGNATURE_CONSENT_ARGUMENT.explanation
            ),
            Self::IncorrectDialogueChoice(choice) => write!(
                f,
                "{} does not preserve the supported premise and challenge only the unsupported scope jump: {}",
                choice.key(),
                dialogue_choice(*choice).reaction,
            ),
            Self::IncorrectPhaseThreeScopeChoice(choice) => write!(
                f,
                "{} confuses record authenticity, emergency need, consent, or institutional scope: {}",
                choice.key(),
                phase_three_scope_choice(*choice).reaction,
            ),
            Self::IncorrectPhaseThreeBargainChoice(choice) => write!(
                f,
                "{} is not a bounded Tidegate settlement: {}",
                choice.key(),
                phase_three_bargain_choice(*choice).reaction,
            ),
            Self::CapacityCost {
                faction,
                needed,
                available,
            } => write!(
                f,
                "{} capacity cost {needed} exceeds available {available}; the material bargain cannot be symbolic",
                faction.key(),
            ),
            Self::LearningReceipt(message) => write!(f, "learning receipt rejected: {message}"),
            Self::State(message) => write!(f, "{message}"),
            Self::UnknownContract => write!(f, "unknown campaign contract"),
            Self::UnknownArgument => write!(f, "unknown campaign argument"),
            Self::UnknownEvidence => write!(f, "unknown campaign evidence"),
        }
    }
}

impl std::error::Error for CampaignError {}

#[cfg(test)]
mod phase19_resource_tests {
    use super::*;

    #[test]
    fn public_reasoning_guards_reject_emergency_review_synthesis_hidden_authority_and_visibility_loss(
    ) {
        let closure = act_two_public_reasoning_decision(
            ActTwoPublicAnnotationArtifactId::DurableClosureAccountability,
            ActTwoPublicReasoningOperationId::RegisterDissent,
        )
        .unwrap();
        assert!(validate_act_two_public_reasoning_resources(
            ActTwoPublicAnnotationArtifactId::DurableClosureAccountability,
            false,
            true,
            true,
            false,
            closure,
            1,
        )
        .is_err());

        let synthetic_review = ActTwoPublicReasoningDecisionDef {
            review_contestability_acknowledged: true,
            accountability_dissent_registered: false,
            ..*closure
        };
        assert!(validate_act_two_public_reasoning_resources(
            ActTwoPublicAnnotationArtifactId::DurableClosureAccountability,
            false,
            true,
            true,
            false,
            &synthetic_review,
            0,
        )
        .is_err());

        let hidden_authority = ActTwoPublicReasoningDecisionDef {
            creates_review_admission: true,
            creates_resource_allocation: true,
            creates_funding: true,
            adds_service_fulfillment: true,
            creates_labor_duty: true,
            creates_provider_entitlement: true,
            reactivates_service: true,
            creates_emergency_authority: true,
            creates_contract_or_service_decision: true,
            creates_interop_assignment: true,
            reopens_appeal_or_recovery: true,
            creates_administrative_order: true,
            ..*closure
        };
        assert!(validate_act_two_public_reasoning_resources(
            ActTwoPublicAnnotationArtifactId::DurableClosureAccountability,
            false,
            true,
            true,
            false,
            &hidden_authority,
            0,
        )
        .is_err());

        let hidden = ActTwoPublicReasoningDecisionDef {
            public_reasoning_visible: false,
            ..*closure
        };
        assert!(validate_act_two_public_reasoning_resources(
            ActTwoPublicAnnotationArtifactId::DurableClosureAccountability,
            false,
            true,
            true,
            false,
            &hidden,
            0,
        )
        .is_err());

        let review = act_two_public_reasoning_decision(
            ActTwoPublicAnnotationArtifactId::ServiceReview,
            ActTwoPublicReasoningOperationId::AcknowledgeReview,
        )
        .unwrap();
        assert!(validate_act_two_public_reasoning_resources(
            ActTwoPublicAnnotationArtifactId::ServiceReview,
            true,
            false,
            true,
            false,
            review,
            0,
        )
        .is_err());
    }
}

#[cfg(test)]
mod phase18_resource_tests {
    use super::*;

    #[test]
    fn public_annotation_guards_reject_emergency_review_synthesis_hidden_authority_and_visibility_loss(
    ) {
        let closure = act_two_public_annotation_decision(
            ActTwoCivicWatchArtifactId::DurableClosureAccountability,
            ActTwoPublicAnnotationOperationId::AccountabilityWatch,
        )
        .unwrap();
        assert!(validate_act_two_public_annotation_resources(
            ActTwoCivicWatchArtifactId::DurableClosureAccountability,
            false,
            true,
            true,
            false,
            closure,
            1,
        )
        .is_err());

        let emergency = ActTwoPublicAnnotationDecisionDef {
            creates_emergency_authority: true,
            ..*closure
        };
        assert!(validate_act_two_public_annotation_resources(
            ActTwoCivicWatchArtifactId::DurableClosureAccountability,
            false,
            true,
            true,
            false,
            &emergency,
            0,
        )
        .is_err());

        let synthetic_review = ActTwoPublicAnnotationDecisionDef {
            review_annotation_completed: true,
            accountability_annotation_completed: false,
            ..*closure
        };
        assert!(validate_act_two_public_annotation_resources(
            ActTwoCivicWatchArtifactId::DurableClosureAccountability,
            false,
            true,
            true,
            false,
            &synthetic_review,
            0,
        )
        .is_err());

        let hidden_authority = ActTwoPublicAnnotationDecisionDef {
            creates_review_admission: true,
            adds_service_fulfillment: true,
            creates_labor_duty: true,
            creates_provider_entitlement: true,
            reactivates_service: true,
            creates_contract_or_service_decision: true,
            ..*closure
        };
        assert!(validate_act_two_public_annotation_resources(
            ActTwoCivicWatchArtifactId::DurableClosureAccountability,
            false,
            true,
            true,
            false,
            &hidden_authority,
            0,
        )
        .is_err());

        assert!(validate_act_two_public_annotation_resources(
            ActTwoCivicWatchArtifactId::DurableClosureAccountability,
            false,
            true,
            false,
            false,
            closure,
            0,
        )
        .is_err());

        let review = act_two_public_annotation_decision(
            ActTwoCivicWatchArtifactId::ServiceReview,
            ActTwoPublicAnnotationOperationId::ReviewWatch,
        )
        .unwrap();
        assert!(validate_act_two_public_annotation_resources(
            ActTwoCivicWatchArtifactId::ServiceReview,
            true,
            false,
            true,
            false,
            review,
            0,
        )
        .is_err());
    }
}

#[cfg(test)]
mod phase17_resource_tests {
    use super::*;

    #[test]
    fn civic_watch_guards_reject_emergency_review_synthesis_hidden_authority_and_visibility_loss() {
        let closure = act_two_civic_watch_decision(
            ActTwoPublicNoticeArtifactId::DurableClosureAccountabilityIndex,
            ActTwoCivicWatchOperationId::MirrorAccountabilityWatchBulletin,
        )
        .unwrap();
        assert!(matches!(
            validate_act_two_civic_watch_resources(
                ActTwoPublicNoticeArtifactId::DurableClosureAccountabilityIndex,
                false,
                true,
                true,
                false,
                closure,
                1,
            ),
            Err(CampaignError::State(
                "Phase-17 Harbor civic watch requires emergency authority to remain zero"
            ))
        ));

        let emergency = ActTwoCivicWatchDecisionDef {
            creates_emergency_authority: true,
            ..*closure
        };
        assert!(validate_act_two_civic_watch_resources(
            ActTwoPublicNoticeArtifactId::DurableClosureAccountabilityIndex,
            false,
            true,
            true,
            false,
            &emergency,
            0,
        )
        .is_err());

        let synthetic_review = ActTwoCivicWatchDecisionDef {
            review_watch_completed: true,
            accountability_watch_completed: false,
            ..*closure
        };
        assert!(matches!(
            validate_act_two_civic_watch_resources(
                ActTwoPublicNoticeArtifactId::DurableClosureAccountabilityIndex,
                false,
                true,
                true,
                false,
                &synthetic_review,
                0,
            ),
            Err(CampaignError::State(
                "an accountability index may become only an accountability-watch bulletin and cannot synthesize review admission"
            ))
        ));

        let hidden_authority = ActTwoCivicWatchDecisionDef {
            creates_review_admission: true,
            adds_service_fulfillment: true,
            creates_labor_duty: true,
            creates_provider_entitlement: true,
            reactivates_service: true,
            ..*closure
        };
        assert!(matches!(
            validate_act_two_civic_watch_resources(
                ActTwoPublicNoticeArtifactId::DurableClosureAccountabilityIndex,
                false,
                true,
                true,
                false,
                &hidden_authority,
                0,
            ),
            Err(CampaignError::State(
                "Harbor civic watch cannot create review admission, service fulfillment, labor duty, provider entitlement, or service reactivation"
            ))
        ));

        assert!(matches!(
            validate_act_two_civic_watch_resources(
                ActTwoPublicNoticeArtifactId::DurableClosureAccountabilityIndex,
                false,
                true,
                false,
                false,
                closure,
                0,
            ),
            Err(CampaignError::State(
                "Phase-17 Harbor civic watch requires an already-public Phase-16 record and explicit civic readership visibility"
            ))
        ));
    }
}

#[cfg(test)]
mod phase16_resource_tests {
    use super::*;

    #[test]
    fn public_notice_guards_reject_emergency_review_synthesis_and_hidden_authority() {
        let closure = act_two_public_notice_decision(
            ActTwoCivicDocketArtifactId::DurableClosureAccountabilityDocket,
            ActTwoPublicNoticeOperationId::PublishAccountabilityIndex,
        )
        .unwrap();
        assert!(matches!(
            validate_act_two_public_notice_resources(
                ActTwoInstitutionalChoiceId::ReciprocalCredentialExit,
                ActTwoAftermathServiceId::DurableClosure,
                ActTwoCivicDocketArtifactId::DurableClosureAccountabilityDocket,
                false,
                true,
                closure,
                1,
            ),
            Err(CampaignError::State(
                "reciprocal-provider public notice cannot manufacture emergency entitlement"
            ))
        ));

        let emergency = ActTwoPublicNoticeDecisionDef {
            creates_emergency_authority: true,
            ..*closure
        };
        assert!(matches!(
            validate_act_two_public_notice_resources(
                ActTwoInstitutionalChoiceId::ReciprocalCredentialExit,
                ActTwoAftermathServiceId::DurableClosure,
                ActTwoCivicDocketArtifactId::DurableClosureAccountabilityDocket,
                false,
                true,
                &emergency,
                0,
            ),
            Err(CampaignError::State(
                "Phase-16 Public Key Lab publication requires emergency authority to remain zero"
            ))
        ));

        let synthetic_review = ActTwoPublicNoticeDecisionDef {
            review_notice_published: true,
            accountability_index_published: false,
            ..*closure
        };
        assert!(matches!(
            validate_act_two_public_notice_resources(
                ActTwoInstitutionalChoiceId::ReciprocalCredentialExit,
                ActTwoAftermathServiceId::DurableClosure,
                ActTwoCivicDocketArtifactId::DurableClosureAccountabilityDocket,
                false,
                true,
                &synthetic_review,
                0,
            ),
            Err(CampaignError::State(
                "an accountability-only Phase-15 docket may publish only an accountability index entry and cannot synthesize review admission"
            ))
        ));

        let hidden_authority = ActTwoPublicNoticeDecisionDef {
            creates_review_admission: true,
            adds_service_fulfillment: true,
            creates_labor_duty: true,
            creates_provider_entitlement: true,
            reactivates_service: true,
            ..*closure
        };
        assert!(matches!(
            validate_act_two_public_notice_resources(
                ActTwoInstitutionalChoiceId::ReciprocalCredentialExit,
                ActTwoAftermathServiceId::DurableClosure,
                ActTwoCivicDocketArtifactId::DurableClosureAccountabilityDocket,
                false,
                true,
                &hidden_authority,
                0,
            ),
            Err(CampaignError::State(
                "Public Key Lab publication cannot create review admission, service fulfillment, labor duty, provider entitlement, or service reactivation"
            ))
        ));

        let review = act_two_public_notice_decision(
            ActTwoCivicDocketArtifactId::ServiceReviewDocketAdmission,
            ActTwoPublicNoticeOperationId::PublishReviewNotice,
        )
        .unwrap();
        assert!(matches!(
            validate_act_two_public_notice_resources(
                ActTwoInstitutionalChoiceId::ReviewableEligibilityFirewall,
                ActTwoAftermathServiceId::ReviewedContinuity,
                ActTwoCivicDocketArtifactId::ServiceReviewDocketAdmission,
                false,
                true,
                review,
                0,
            ),
            Err(CampaignError::State(
                "Phase-15 review-admitted flag does not match its authoritative civic-docket artifact"
            ))
        ));
    }
}

#[cfg(test)]
mod phase14_resource_tests {
    use super::*;

    #[test]
    fn public_resource_guards_reject_capacity_emergency_conversion_reactivation_and_hidden_costs() {
        let duty = act_two_public_resource_decision(
            ActTwoLaborSettlementArtifactId::ServiceShiftDuty,
            ActTwoPublicResourceOperationId::AllocateBoundedReview,
        )
        .unwrap();
        assert!(matches!(
            validate_act_two_public_resource_resources(
                ActTwoInstitutionalChoiceId::ReviewableEligibilityFirewall,
                ActTwoAftermathServiceId::ReviewedContinuity,
                ActTwoLaborSettlementArtifactId::ServiceShiftDuty,
                true,
                duty,
                0,
                0,
            ),
            Err(CampaignError::CapacityCost {
                faction: FactionId::ReviewBench,
                needed: 1,
                available: 0,
            })
        ));

        let load = act_two_public_resource_decision(
            ActTwoLaborSettlementArtifactId::ServiceLoadObservation,
            ActTwoPublicResourceOperationId::RecordQueueObservation,
        )
        .unwrap();
        let forged_allocation = ActTwoPublicResourceDecisionDef {
            allocation_completed: true,
            review_capacity_cost: 1,
            ..*load
        };
        assert!(matches!(
            validate_act_two_public_resource_resources(
                ActTwoInstitutionalChoiceId::ReviewableEligibilityFirewall,
                ActTwoAftermathServiceId::ReviewedContinuity,
                ActTwoLaborSettlementArtifactId::ServiceLoadObservation,
                false,
                &forged_allocation,
                0,
                1,
            ),
            Err(CampaignError::State(
                "a Phase-13 load observation cannot silently become a downstream public-resource allocation"
            ))
        ));
        let hidden_record_cost = ActTwoPublicResourceDecisionDef {
            review_capacity_cost: 1,
            ..*load
        };
        assert!(matches!(
            validate_act_two_public_resource_resources(
                ActTwoInstitutionalChoiceId::ReviewableEligibilityFirewall,
                ActTwoAftermathServiceId::ReviewedContinuity,
                ActTwoLaborSettlementArtifactId::ServiceLoadObservation,
                false,
                &hidden_record_cost,
                0,
                1,
            ),
            Err(CampaignError::State(
                "a Breakwater queue/accountability record must not consume public review capacity"
            ))
        ));

        let reroute = act_two_public_resource_decision(
            ActTwoLaborSettlementArtifactId::RerouteMitigationDuty,
            ActTwoPublicResourceOperationId::AllocateBoundedReview,
        )
        .unwrap();
        let forged_fulfillment = ActTwoPublicResourceDecisionDef {
            adds_service_fulfillment: true,
            ..*reroute
        };
        assert!(matches!(
            validate_act_two_public_resource_resources(
                ActTwoInstitutionalChoiceId::ReviewableEligibilityFirewall,
                ActTwoAftermathServiceId::ReviewedContinuity,
                ActTwoLaborSettlementArtifactId::RerouteMitigationDuty,
                true,
                &forged_fulfillment,
                0,
                1,
            ),
            Err(CampaignError::State(
                "Phase-14 public-resource accountability cannot add service fulfillment beyond the authoritative Phase-13 result"
            ))
        ));

        let nonservice = act_two_public_resource_decision(
            ActTwoLaborSettlementArtifactId::NonServiceRecordDuty,
            ActTwoPublicResourceOperationId::AllocateBoundedReview,
        )
        .unwrap();
        let forged_reactivation = ActTwoPublicResourceDecisionDef {
            reactivates_service: true,
            ..*nonservice
        };
        assert!(matches!(
            validate_act_two_public_resource_resources(
                ActTwoInstitutionalChoiceId::ReciprocalCredentialExit,
                ActTwoAftermathServiceId::ClosedWithRecovery,
                ActTwoLaborSettlementArtifactId::NonServiceRecordDuty,
                true,
                &forged_reactivation,
                0,
                1,
            ),
            Err(CampaignError::State(
                "Phase-13 non-service or closure load cannot reactivate service through Breakwater public-resource accountability"
            ))
        ));

        let closure = act_two_public_resource_decision(
            ActTwoLaborSettlementArtifactId::DurableClosureLoadObservation,
            ActTwoPublicResourceOperationId::RecordQueueObservation,
        )
        .unwrap();
        let forged_closure_allocation = ActTwoPublicResourceDecisionDef {
            allocation_completed: true,
            review_capacity_cost: 1,
            ..*closure
        };
        assert!(matches!(
            validate_act_two_public_resource_resources(
                ActTwoInstitutionalChoiceId::ReciprocalCredentialExit,
                ActTwoAftermathServiceId::DurableClosure,
                ActTwoLaborSettlementArtifactId::DurableClosureLoadObservation,
                true,
                &forged_closure_allocation,
                0,
                1,
            ),
            Err(CampaignError::State(
                "durable closure permits a public queue record only; no downstream allocation may reopen it"
            ))
        ));
        assert!(matches!(
            validate_act_two_public_resource_resources(
                ActTwoInstitutionalChoiceId::ReciprocalCredentialExit,
                ActTwoAftermathServiceId::DurableClosure,
                ActTwoLaborSettlementArtifactId::DurableClosureLoadObservation,
                false,
                closure,
                1,
                1,
            ),
            Err(CampaignError::State(
                "reciprocal-provider public-resource accountability cannot manufacture emergency entitlement"
            ))
        ));
        let missing_accountability = ActTwoPublicResourceDecisionDef {
            accountability_observed: false,
            ..*closure
        };
        assert!(matches!(
            validate_act_two_public_resource_resources(
                ActTwoInstitutionalChoiceId::ReciprocalCredentialExit,
                ActTwoAftermathServiceId::DurableClosure,
                ActTwoLaborSettlementArtifactId::DurableClosureLoadObservation,
                false,
                &missing_accountability,
                0,
                1,
            ),
            Err(CampaignError::State(
                "Phase-14 Breakwater consequence must leave an explicit public accountability observation"
            ))
        ));
    }
}

#[cfg(test)]
mod phase13_resource_tests {
    use super::*;

    #[test]
    fn labor_resource_guards_reject_capacity_emergency_fulfillment_and_reactivation() {
        let service = act_two_labor_settlement_decision(
            ActTwoCivicConsequenceArtifactId::InteroperableServiceRoute,
            ActTwoLaborSettlementOperationId::StaffBoundedDuty,
        )
        .unwrap();
        assert!(matches!(
            validate_act_two_labor_settlement_resources(
                ActTwoInstitutionalChoiceId::ReviewableEligibilityFirewall,
                ActTwoAftermathServiceId::ReviewedContinuity,
                ActTwoCivicConsequenceArtifactId::InteroperableServiceRoute,
                service,
                0,
                0,
            ),
            Err(CampaignError::State(
                "Tidegate labor settlement requires unavailable worker-controlled relief-loading capacity"
            ))
        ));
        assert!(matches!(
            validate_act_two_labor_settlement_resources(
                ActTwoInstitutionalChoiceId::ReciprocalCredentialExit,
                ActTwoAftermathServiceId::AuthorizedReciprocalService,
                ActTwoCivicConsequenceArtifactId::InteroperableServiceRoute,
                service,
                1,
                1,
            ),
            Err(CampaignError::State(
                "reciprocal-provider labor settlement cannot manufacture emergency entitlement"
            ))
        ));

        let reroute = act_two_labor_settlement_decision(
            ActTwoCivicConsequenceArtifactId::InteroperableReroute,
            ActTwoLaborSettlementOperationId::StaffBoundedDuty,
        )
        .unwrap();
        let forged_fulfillment = ActTwoLaborSettlementDecisionDef {
            treats_source_as_fulfilled_service: true,
            ..*reroute
        };
        assert!(matches!(
            validate_act_two_labor_settlement_resources(
                ActTwoInstitutionalChoiceId::ReviewableEligibilityFirewall,
                ActTwoAftermathServiceId::ReviewedContinuity,
                ActTwoCivicConsequenceArtifactId::InteroperableReroute,
                &forged_fulfillment,
                0,
                1,
            ),
            Err(CampaignError::State(
                "a Phase-12 reroute or unresolved route record cannot become implicit fulfillment through labor settlement"
            ))
        ));

        let nonservice = act_two_labor_settlement_decision(
            ActTwoCivicConsequenceArtifactId::NonServiceInteropRoute,
            ActTwoLaborSettlementOperationId::StaffBoundedDuty,
        )
        .unwrap();
        let forged_reactivation = ActTwoLaborSettlementDecisionDef {
            treats_source_as_fulfilled_service: true,
            ..*nonservice
        };
        assert!(matches!(
            validate_act_two_labor_settlement_resources(
                ActTwoInstitutionalChoiceId::ReviewableEligibilityFirewall,
                ActTwoAftermathServiceId::ClosedWithRecovery,
                ActTwoCivicConsequenceArtifactId::NonServiceInteropRoute,
                &forged_reactivation,
                0,
                1,
            ),
            Err(CampaignError::State(
                "Phase-12 recovery, portability, or closure artifacts cannot reactivate service through labor settlement"
            ))
        ));

        let closure = act_two_labor_settlement_decision(
            ActTwoCivicConsequenceArtifactId::DurableClosureRecord,
            ActTwoLaborSettlementOperationId::RecordLoadObservation,
        )
        .unwrap();
        let forged_staffing = ActTwoLaborSettlementDecisionDef {
            labor_duty_completed: true,
            ..*closure
        };
        assert!(matches!(
            validate_act_two_labor_settlement_resources(
                ActTwoInstitutionalChoiceId::ReciprocalCredentialExit,
                ActTwoAftermathServiceId::DurableClosure,
                ActTwoCivicConsequenceArtifactId::DurableClosureRecord,
                &forged_staffing,
                0,
                1,
            ),
            Err(CampaignError::State(
                "durable closure permits a labor load record only; no service shift can be staffed"
            ))
        ));
    }
}

#[cfg(test)]
mod phase12_resource_tests {
    use super::*;

    #[test]
    fn tidegate_resource_guards_reject_capacity_emergency_conversion_and_reactivation() {
        let service = act_two_civic_consequence_decision(
            ActTwoDownstreamArtifactId::OrdinaryServiceSettlement,
            ActTwoCivicConsequenceOperationId::RouteThroughInterop,
        )
        .unwrap();
        assert!(matches!(
            validate_act_two_civic_consequence_resources(
                ActTwoInstitutionalChoiceId::ReviewableEligibilityFirewall,
                ActTwoAftermathServiceId::ReviewedContinuity,
                ActTwoDownstreamArtifactId::OrdinaryServiceSettlement,
                service,
                0,
                0,
            ),
            Err(CampaignError::State(
                "Tidegate civic settlement requires unavailable Meshwright interoperability capacity"
            ))
        ));
        assert!(matches!(
            validate_act_two_civic_consequence_resources(
                ActTwoInstitutionalChoiceId::ReviewableEligibilityFirewall,
                ActTwoAftermathServiceId::ReviewedContinuity,
                ActTwoDownstreamArtifactId::OrdinaryServiceSettlement,
                service,
                1,
                1,
            ),
            Err(CampaignError::State(
                "Phase-12 Tidegate civic settlement requires emergency authority to remain zero"
            ))
        ));
        assert!(matches!(
            validate_act_two_civic_consequence_resources(
                ActTwoInstitutionalChoiceId::ReciprocalCredentialExit,
                ActTwoAftermathServiceId::AuthorizedReciprocalService,
                ActTwoDownstreamArtifactId::ReciprocalServiceSettlement,
                service,
                1,
                1,
            ),
            Err(CampaignError::State(
                "reciprocal-route Tidegate settlement cannot manufacture emergency entitlement"
            ))
        ));

        let reroute = act_two_civic_consequence_decision(
            ActTwoDownstreamArtifactId::OrdinaryRefusalReroute,
            ActTwoCivicConsequenceOperationId::RouteThroughInterop,
        )
        .unwrap();
        let forged_fulfillment = ActTwoCivicConsequenceDecisionDef {
            treats_source_as_fulfilled_service: true,
            ..*reroute
        };
        assert!(matches!(
            validate_act_two_civic_consequence_resources(
                ActTwoInstitutionalChoiceId::ReviewableEligibilityFirewall,
                ActTwoAftermathServiceId::ReviewedContinuity,
                ActTwoDownstreamArtifactId::OrdinaryRefusalReroute,
                &forged_fulfillment,
                0,
                1,
            ),
            Err(CampaignError::State(
                "a Phase-11 Harbor reroute/refusal/non-fulfillment cannot be silently converted into fulfillment or entitlement"
            ))
        ));

        let nonservice = act_two_civic_consequence_decision(
            ActTwoDownstreamArtifactId::RecoveryExportHandoff,
            ActTwoCivicConsequenceOperationId::RouteThroughInterop,
        )
        .unwrap();
        let forged_reactivation = ActTwoCivicConsequenceDecisionDef {
            treats_source_as_fulfilled_service: true,
            ..*nonservice
        };
        assert!(matches!(
            validate_act_two_civic_consequence_resources(
                ActTwoInstitutionalChoiceId::ReviewableEligibilityFirewall,
                ActTwoAftermathServiceId::ClosedWithRecovery,
                ActTwoDownstreamArtifactId::RecoveryExportHandoff,
                &forged_reactivation,
                0,
                1,
            ),
            Err(CampaignError::State(
                "re-entry, recovery, portability, or closure Harbor artifacts cannot become hidden service-reactivation tokens at Tidegate"
            ))
        ));
    }
}

#[cfg(test)]
mod phase11_resource_tests {
    use super::*;

    #[test]
    fn harbor_resource_guards_reject_capacity_emergency_refusal_conversion_and_reactivation() {
        let ordinary = act_two_downstream_decision(
            ActTwoCounterpartyArtifactId::OrdinaryServiceHandoff,
            ActTwoDownstreamOperationId::CoordinateHandoff,
        )
        .unwrap();
        assert!(matches!(
            validate_act_two_downstream_resources(
                ActTwoInstitutionalChoiceId::ReviewableEligibilityFirewall,
                ActTwoAftermathServiceId::ReviewedContinuity,
                ActTwoCounterpartyResponseId::RelyWithinScope,
                ActTwoCounterpartyArtifactId::OrdinaryServiceHandoff,
                ordinary,
                0,
                0,
            ),
            Err(CampaignError::State(
                "Harbor Study Cell downstream obligation requires unavailable bounded coordination capacity"
            ))
        ));
        assert!(matches!(
            validate_act_two_downstream_resources(
                ActTwoInstitutionalChoiceId::ReviewableEligibilityFirewall,
                ActTwoAftermathServiceId::ReviewedContinuity,
                ActTwoCounterpartyResponseId::RelyWithinScope,
                ActTwoCounterpartyArtifactId::OrdinaryServiceHandoff,
                ordinary,
                1,
                1,
            ),
            Err(CampaignError::State(
                "Phase-11 Harbor coordination requires emergency authority to remain zero"
            ))
        ));

        let reciprocal = act_two_downstream_decision(
            ActTwoCounterpartyArtifactId::ReciprocalServiceHandoff,
            ActTwoDownstreamOperationId::CoordinateHandoff,
        )
        .unwrap();
        assert!(matches!(
            validate_act_two_downstream_resources(
                ActTwoInstitutionalChoiceId::ReciprocalCredentialExit,
                ActTwoAftermathServiceId::AuthorizedReciprocalService,
                ActTwoCounterpartyResponseId::RelyWithinScope,
                ActTwoCounterpartyArtifactId::ReciprocalServiceHandoff,
                reciprocal,
                1,
                1,
            ),
            Err(CampaignError::State(
                "reciprocal-route Harbor coordination cannot manufacture emergency entitlement"
            ))
        ));

        let refusal = act_two_downstream_decision(
            ActTwoCounterpartyArtifactId::OrdinaryServiceRefusalRecord,
            ActTwoDownstreamOperationId::RerouteOrRecord,
        )
        .unwrap();
        let forged_refusal_fulfillment = ActTwoDownstreamDecisionDef {
            activates_scoped_service: true,
            ..*refusal
        };
        assert!(matches!(
            validate_act_two_downstream_resources(
                ActTwoInstitutionalChoiceId::ReviewableEligibilityFirewall,
                ActTwoAftermathServiceId::ReviewedContinuity,
                ActTwoCounterpartyResponseId::DeclineNewService,
                ActTwoCounterpartyArtifactId::OrdinaryServiceRefusalRecord,
                &forged_refusal_fulfillment,
                0,
                1,
            ),
            Err(CampaignError::State(
                "a Phase-10 Freehouse refusal cannot be silently converted into downstream fulfillment or entitlement"
            ))
        ));

        for (artifact, aftermath) in [
            (
                ActTwoCounterpartyArtifactId::RecoveryFilingAcknowledgment,
                ActTwoAftermathServiceId::PausedWithRecovery,
            ),
            (
                ActTwoCounterpartyArtifactId::RecoveryExportAcknowledgment,
                ActTwoAftermathServiceId::ClosedWithRecovery,
            ),
            (
                ActTwoCounterpartyArtifactId::ClosureAcknowledgment,
                ActTwoAftermathServiceId::DurableClosure,
            ),
        ] {
            let scoped = act_two_downstream_decision(
                artifact,
                ActTwoDownstreamOperationId::CoordinateHandoff,
            )
            .unwrap();
            let forged_activation = ActTwoDownstreamDecisionDef {
                activates_scoped_service: true,
                ..*scoped
            };
            assert!(matches!(
                validate_act_two_downstream_resources(
                    ActTwoInstitutionalChoiceId::ReviewableEligibilityFirewall,
                    aftermath,
                    ActTwoCounterpartyResponseId::RelyWithinScope,
                    artifact,
                    &forged_activation,
                    0,
                    1,
                ),
                Err(CampaignError::State(
                    "re-entry, recovery, portability, or closure acknowledgment cannot become a hidden service-reactivation token"
                ))
            ));
        }
    }
}

#[cfg(test)]
mod phase10_resource_tests {
    use super::*;

    #[test]
    fn counterparty_resource_guards_reject_capacity_emergency_and_hidden_reactivation() {
        let ordinary = act_two_counterparty_decision(
            ActTwoImplementationArtifactId::OrdinaryServiceUseReceipt,
            ActTwoCounterpartyResponseId::RelyWithinScope,
        )
        .unwrap();
        assert!(matches!(
            validate_act_two_counterparty_resources(
                ActTwoInstitutionalChoiceId::ReviewableEligibilityFirewall,
                ActTwoAftermathServiceId::ReviewedContinuity,
                ActTwoImplementationArtifactId::OrdinaryServiceUseReceipt,
                ordinary,
                0,
                0,
            ),
            Err(CampaignError::State(
                "Charter Freehouse counterparty reliance requires unavailable bounded capacity"
            ))
        ));
        assert!(matches!(
            validate_act_two_counterparty_resources(
                ActTwoInstitutionalChoiceId::ReviewableEligibilityFirewall,
                ActTwoAftermathServiceId::ReviewedContinuity,
                ActTwoImplementationArtifactId::OrdinaryServiceUseReceipt,
                ordinary,
                1,
                1,
            ),
            Err(CampaignError::State(
                "Phase-10 counterparty reliance requires Phase-9 emergency authority to remain zero"
            ))
        ));

        let reciprocal = act_two_counterparty_decision(
            ActTwoImplementationArtifactId::ReciprocalServiceUseReceipt,
            ActTwoCounterpartyResponseId::RelyWithinScope,
        )
        .unwrap();
        assert!(matches!(
            validate_act_two_counterparty_resources(
                ActTwoInstitutionalChoiceId::ReciprocalCredentialExit,
                ActTwoAftermathServiceId::AuthorizedReciprocalService,
                ActTwoImplementationArtifactId::ReciprocalServiceUseReceipt,
                reciprocal,
                1,
                1,
            ),
            Err(CampaignError::State(
                "reciprocal-route counterparty reliance cannot manufacture emergency entitlement"
            ))
        ));

        let closure = act_two_counterparty_decision(
            ActTwoImplementationArtifactId::DurableClosureRecord,
            ActTwoCounterpartyResponseId::RelyWithinScope,
        )
        .unwrap();
        let forged_activation = ActTwoCounterpartyDecisionDef {
            activates_downstream_service: true,
            ..*closure
        };
        assert!(matches!(
            validate_act_two_counterparty_resources(
                ActTwoInstitutionalChoiceId::ReciprocalCredentialExit,
                ActTwoAftermathServiceId::DurableClosure,
                ActTwoImplementationArtifactId::DurableClosureRecord,
                &forged_activation,
                0,
                1,
            ),
            Err(CampaignError::State(
                "recovery or closure evidence cannot be used as a hidden service-reactivation token"
            ))
        ));
    }
}

#[cfg(test)]
mod phase9_resource_tests {
    use super::*;

    #[test]
    fn implementation_resource_guards_reject_depleted_scope_capacity_and_emergency_resurrection() {
        let paused_recovery = act_two_implementation_decision(
            ActTwoAftermathServiceId::PausedWithRecovery,
            ActTwoImplementationOperationId::RecoverOrExport,
        )
        .unwrap();
        assert!(matches!(
            validate_act_two_implementation_resources(
                ActTwoInstitutionalChoiceId::ReviewableEligibilityFirewall,
                paused_recovery,
                0,
                0,
                FactionId::ReviewBench,
                1,
            ),
            Err(CampaignError::State(
                "implementation-day operation requires unavailable remaining appeal/recovery scope"
            ))
        ));

        let reviewed_fulfill = act_two_implementation_decision(
            ActTwoAftermathServiceId::ReviewedContinuity,
            ActTwoImplementationOperationId::FulfillService,
        )
        .unwrap();
        assert!(matches!(
            validate_act_two_implementation_resources(
                ActTwoInstitutionalChoiceId::ReviewableEligibilityFirewall,
                reviewed_fulfill,
                1,
                0,
                FactionId::ReviewBench,
                0,
            ),
            Err(CampaignError::CapacityCost {
                faction: FactionId::ReviewBench,
                needed: 1,
                available: 0,
            })
        ));
        assert!(matches!(
            validate_act_two_implementation_resources(
                ActTwoInstitutionalChoiceId::ReviewableEligibilityFirewall,
                reviewed_fulfill,
                1,
                1,
                FactionId::ReviewBench,
                1,
            ),
            Err(CampaignError::State(
                "Phase-9 implementation requires Phase-8 emergency authority to remain fully retired"
            ))
        ));

        let reciprocal_fulfill = act_two_implementation_decision(
            ActTwoAftermathServiceId::AuthorizedReciprocalService,
            ActTwoImplementationOperationId::FulfillService,
        )
        .unwrap();
        assert!(matches!(
            validate_act_two_implementation_resources(
                ActTwoInstitutionalChoiceId::ReciprocalCredentialExit,
                reciprocal_fulfill,
                0,
                1,
                FactionId::Meshwrights,
                1,
            ),
            Err(CampaignError::State(
                "reciprocal-route implementation cannot manufacture emergency entitlement"
            ))
        ));
    }
}

#[cfg(test)]
mod phase8_resource_tests {
    use super::*;

    #[test]
    fn hearing_resource_guards_reject_depleted_appeal_emergency_capacity_and_resurrection() {
        let paused_reviewed = act_two_hearing_decision(
            ActTwoServiceContinuityId::PausedPendingReview,
            ActTwoHearingRemedyId::ReviewedContinuity,
        );
        assert!(matches!(
            validate_act_two_hearing_resources(
                ActTwoInstitutionalChoiceId::ReviewableEligibilityFirewall,
                ActTwoServiceContinuityId::PausedPendingReview,
                paused_reviewed,
                0,
                1,
                FactionId::ReviewBench,
                1,
            ),
            Err(CampaignError::State(
                "accountability remedy requires unavailable remaining appeal scope"
            ))
        ));
        assert!(matches!(
            validate_act_two_hearing_resources(
                ActTwoInstitutionalChoiceId::ReviewableEligibilityFirewall,
                ActTwoServiceContinuityId::PausedPendingReview,
                paused_reviewed,
                1,
                0,
                FactionId::ReviewBench,
                1,
            ),
            Err(CampaignError::State(
                "accountability remedy requires unavailable bounded emergency authority"
            ))
        ));

        let provisional_recovery = act_two_hearing_decision(
            ActTwoServiceContinuityId::ProvisionalBridge,
            ActTwoHearingRemedyId::RecoveryAndClose,
        );
        assert!(matches!(
            validate_act_two_hearing_resources(
                ActTwoInstitutionalChoiceId::ReviewableEligibilityFirewall,
                ActTwoServiceContinuityId::ProvisionalBridge,
                provisional_recovery,
                1,
                0,
                FactionId::ReviewBench,
                0,
            ),
            Err(CampaignError::CapacityCost {
                faction: FactionId::ReviewBench,
                needed: 1,
                available: 0,
            })
        ));
        assert!(matches!(
            validate_act_two_hearing_resources(
                ActTwoInstitutionalChoiceId::ReviewableEligibilityFirewall,
                ActTwoServiceContinuityId::ProvisionalBridge,
                provisional_recovery,
                1,
                1,
                FactionId::ReviewBench,
                1,
            ),
            Err(CampaignError::State(
                "the Phase-7 provisional bridge already spent its emergency tick and accountability cannot resurrect it"
            ))
        ));

        let reciprocal_reviewed = act_two_hearing_decision(
            ActTwoServiceContinuityId::ReciprocalTransfer,
            ActTwoHearingRemedyId::ReviewedContinuity,
        );
        assert!(matches!(
            validate_act_two_hearing_resources(
                ActTwoInstitutionalChoiceId::ReciprocalCredentialExit,
                ActTwoServiceContinuityId::ReciprocalTransfer,
                reciprocal_reviewed,
                1,
                1,
                FactionId::Meshwrights,
                1,
            ),
            Err(CampaignError::State(
                "reciprocal-exit accountability has no emergency-authority entitlement to spend, retire, or recreate"
            ))
        ));

        let paused_recovery = act_two_hearing_decision(
            ActTwoServiceContinuityId::PausedPendingReview,
            ActTwoHearingRemedyId::RecoveryAndClose,
        );
        assert!(matches!(
            validate_act_two_hearing_resources(
                ActTwoInstitutionalChoiceId::ReviewableEligibilityFirewall,
                ActTwoServiceContinuityId::PausedPendingReview,
                paused_recovery,
                1,
                0,
                FactionId::ReviewBench,
                1,
            ),
            Err(CampaignError::State(
                "accountability cannot retire emergency authority that is no longer available"
            ))
        ));
    }
}
