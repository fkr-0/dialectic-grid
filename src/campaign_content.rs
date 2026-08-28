use std::collections::BTreeSet;
use std::fmt;

use crate::campaign::FactionId;
use crate::knowledge::QuestId;
use crate::mastery::{MasteryNodeId, PKC_AUTHENTICATED_EXCHANGE, PKC_IDENTITY_TRUST};
use crate::world::Coord;

pub const MAX_ACT_ONE_SITES: usize = 8;
pub const MAX_ACT_ONE_ACTORS: usize = 8;
pub const MAX_ACT_ONE_CONTRACTS: usize = 8;
pub const MAX_DIALOGUE_CHOICES: usize = 4;
pub const MAX_BRANCH_EFFECTS: usize = 8;

pub const PHASE_ONE_HARBOR_CELL: Coord = Coord::new(18, 10);
pub const PUBLIC_KEY_LAB: Coord = Coord::new(36, 16);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CivicTendencyId {
    HarborMutual,
    CharterLeague,
    ReviewBench,
    Meshwrights,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ActTwoInstitutionalChoiceId {
    ReviewableEligibilityFirewall,
    ReciprocalCredentialExit,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ActTwoHandoffDispositionId {
    ContinuityFirst,
    AuthorityBoundaryFirst,
}

impl ActTwoHandoffDispositionId {
    pub const ALL: [Self; 2] = [Self::ContinuityFirst, Self::AuthorityBoundaryFirst];

    pub const fn key(self) -> &'static str {
        match self {
            Self::ContinuityFirst => "disposition.continuity-first",
            Self::AuthorityBoundaryFirst => "disposition.authority-boundary-first",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        match key.to_ascii_lowercase().as_str() {
            "continuity" | "continuity-first" | "disposition.continuity-first" => {
                Some(Self::ContinuityFirst)
            }
            "boundary"
            | "authority-boundary"
            | "authority-boundary-first"
            | "disposition.authority-boundary-first" => Some(Self::AuthorityBoundaryFirst),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ActTwoPublicReasoningOperationId {
    AcknowledgeReview,
    RegisterDissent,
}

impl ActTwoPublicReasoningOperationId {
    pub const ALL: [Self; 2] = [Self::AcknowledgeReview, Self::RegisterDissent];

    pub const fn key(self) -> &'static str {
        match self {
            Self::AcknowledgeReview => "operation.tidegate-acknowledge-review-contestability",
            Self::RegisterDissent => "operation.tidegate-register-accountability-dissent",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        match key.to_ascii_lowercase().as_str() {
            "acknowledge" | "review" | "review-contestability" => Some(Self::AcknowledgeReview),
            "dissent" | "register" | "dissent-register" | "accountability" => {
                Some(Self::RegisterDissent)
            }
            "operation.tidegate-acknowledge-review-contestability" => Some(Self::AcknowledgeReview),
            "operation.tidegate-register-accountability-dissent" => Some(Self::RegisterDissent),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ActTwoPublicReasoningArtifactId {
    ServiceReviewAcknowledgment,
    ServiceAccountabilityDissent,
    RerouteMitigationReviewAcknowledgment,
    UnresolvedAccountabilityDissent,
    NonServiceStagingReviewAcknowledgment,
    NonServiceAccountabilityDissent,
    DurableClosureAccountabilityDissent,
}

impl ActTwoPublicReasoningArtifactId {
    pub const fn key(self) -> &'static str {
        match self {
            Self::ServiceReviewAcknowledgment => {
                "artifact.tidegate-service-review-reasoning-acknowledgment"
            }
            Self::ServiceAccountabilityDissent => {
                "artifact.tidegate-service-accountability-dissent-register"
            }
            Self::RerouteMitigationReviewAcknowledgment => {
                "artifact.tidegate-reroute-mitigation-review-reasoning-acknowledgment"
            }
            Self::UnresolvedAccountabilityDissent => {
                "artifact.tidegate-unresolved-accountability-dissent-register"
            }
            Self::NonServiceStagingReviewAcknowledgment => {
                "artifact.tidegate-nonservice-staging-review-reasoning-acknowledgment"
            }
            Self::NonServiceAccountabilityDissent => {
                "artifact.tidegate-nonservice-accountability-dissent-register"
            }
            Self::DurableClosureAccountabilityDissent => {
                "artifact.tidegate-durable-closure-accountability-dissent-register"
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ActTwoPublicReasoningDecisionDef {
    pub operation: ActTwoPublicReasoningOperationId,
    pub source_public_annotation_artifact: ActTwoPublicAnnotationArtifactId,
    pub local_artifact: ActTwoPublicReasoningArtifactId,
    pub review_contestability_acknowledged: bool,
    pub accountability_dissent_registered: bool,
    pub public_reasoning_visible: bool,
    pub review_bench_trust_delta: i16,
    pub creates_review_admission: bool,
    pub creates_resource_allocation: bool,
    pub creates_funding: bool,
    pub adds_service_fulfillment: bool,
    pub creates_labor_duty: bool,
    pub creates_provider_entitlement: bool,
    pub reactivates_service: bool,
    pub creates_emergency_authority: bool,
    pub creates_contract_or_service_decision: bool,
    pub creates_interop_assignment: bool,
    pub reopens_appeal_or_recovery: bool,
    pub creates_administrative_order: bool,
    pub consequence: &'static str,
}

pub const ACT_TWO_PUBLIC_REASONING_CASE_ID: &str =
    "case.relay-17-tidegate-public-reasoning-register";
pub const ACT_TWO_PUBLIC_REASONING_CASE: &str = "Rafi Soren receives the exact Charter Freehouse public annotation as already-public reasoning at Tidegate. In his established continuity-clerk role he may acknowledge that an already-admitted review remains publicly contestable across tendencies, or place an accountability annotation into a dissent register so the record remains readable and challengeable. This is a public-record reading only: it does not exercise the emergency desk, reopen the Tidegate settlement, issue an administrative order, admit another review, allocate or fund anything, fulfill service, assign labor or interoperability work, create provider or contract authority, or reopen appeal/recovery.";

const fn public_reasoning_decision(
    operation: ActTwoPublicReasoningOperationId,
    source_public_annotation_artifact: ActTwoPublicAnnotationArtifactId,
    local_artifact: ActTwoPublicReasoningArtifactId,
    review_contestability_acknowledged: bool,
    review_bench_trust_delta: i16,
    consequence: &'static str,
) -> ActTwoPublicReasoningDecisionDef {
    ActTwoPublicReasoningDecisionDef {
        operation,
        source_public_annotation_artifact,
        local_artifact,
        review_contestability_acknowledged,
        accountability_dissent_registered: !review_contestability_acknowledged,
        public_reasoning_visible: true,
        review_bench_trust_delta,
        creates_review_admission: false,
        creates_resource_allocation: false,
        creates_funding: false,
        adds_service_fulfillment: false,
        creates_labor_duty: false,
        creates_provider_entitlement: false,
        reactivates_service: false,
        creates_emergency_authority: false,
        creates_contract_or_service_decision: false,
        creates_interop_assignment: false,
        reopens_appeal_or_recovery: false,
        creates_administrative_order: false,
        consequence,
    }
}

const ACK_SERVICE_REVIEW: ActTwoPublicReasoningDecisionDef = public_reasoning_decision(
    ActTwoPublicReasoningOperationId::AcknowledgeReview,
    ActTwoPublicAnnotationArtifactId::ServiceReview,
    ActTwoPublicReasoningArtifactId::ServiceReviewAcknowledgment,
    true,
    50,
    "Rafi records that the already-admitted service review remains publicly contestable across tendencies; the acknowledgment is not a second review or continuity order.",
);
const DISSENT_SERVICE_ACCOUNTABILITY: ActTwoPublicReasoningDecisionDef = public_reasoning_decision(
    ActTwoPublicReasoningOperationId::RegisterDissent,
    ActTwoPublicAnnotationArtifactId::ServiceAccountability,
    ActTwoPublicReasoningArtifactId::ServiceAccountabilityDissent,
    false,
    25,
    "Rafi places the service-load annotation in the dissent register as a readable, challengeable accountability record without granting fulfillment credit or provider entitlement.",
);
const ACK_REROUTE_REVIEW: ActTwoPublicReasoningDecisionDef = public_reasoning_decision(
    ActTwoPublicReasoningOperationId::AcknowledgeReview,
    ActTwoPublicAnnotationArtifactId::RerouteMitigationReview,
    ActTwoPublicReasoningArtifactId::RerouteMitigationReviewAcknowledgment,
    true,
    50,
    "Rafi acknowledges the existing reroute-mitigation review as publicly contestable while preserving reroute/refusal as non-fulfillment and the Phase-15 admission as sole review authority.",
);
const DISSENT_UNRESOLVED_ACCOUNTABILITY: ActTwoPublicReasoningDecisionDef =
    public_reasoning_decision(
        ActTwoPublicReasoningOperationId::RegisterDissent,
        ActTwoPublicAnnotationArtifactId::UnresolvedAccountability,
        ActTwoPublicReasoningArtifactId::UnresolvedAccountabilityDissent,
        false,
        25,
        "Rafi registers the unresolved-load annotation as public dissent/accountability only; it stays readable without becoming review, service, labor, or a desk order.",
    );
const ACK_NONSERVICE_STAGING_REVIEW: ActTwoPublicReasoningDecisionDef = public_reasoning_decision(
    ActTwoPublicReasoningOperationId::AcknowledgeReview,
    ActTwoPublicAnnotationArtifactId::NonServiceStagingReview,
    ActTwoPublicReasoningArtifactId::NonServiceStagingReviewAcknowledgment,
    true,
    50,
    "Rafi acknowledges the already-admitted non-service staging review as contestable public reasoning; portability, recovery, and record transfer remain non-service and cannot become an implementation order.",
);
const DISSENT_NONSERVICE_ACCOUNTABILITY: ActTwoPublicReasoningDecisionDef =
    public_reasoning_decision(
        ActTwoPublicReasoningOperationId::RegisterDissent,
        ActTwoPublicAnnotationArtifactId::NonServiceAccountability,
        ActTwoPublicReasoningArtifactId::NonServiceAccountabilityDissent,
        false,
        25,
        "Rafi registers the non-service annotation as challengeable accountability while preserving its explicit no-service, no-labor, no-provider, and no-interop-assignment boundary.",
    );
const DISSENT_DURABLE_CLOSURE: ActTwoPublicReasoningDecisionDef = public_reasoning_decision(
    ActTwoPublicReasoningOperationId::RegisterDissent,
    ActTwoPublicAnnotationArtifactId::DurableClosureAccountability,
    ActTwoPublicReasoningArtifactId::DurableClosureAccountabilityDissent,
    false,
    50,
    "Rafi places durable closure in the dissent register as a contestable public record; closure remains inactive and cannot become re-entry, service, contract, emergency, or administrative authority.",
);

pub fn act_two_public_reasoning_decision(
    annotation_artifact: ActTwoPublicAnnotationArtifactId,
    operation: ActTwoPublicReasoningOperationId,
) -> Option<&'static ActTwoPublicReasoningDecisionDef> {
    use ActTwoPublicAnnotationArtifactId::*;
    use ActTwoPublicReasoningOperationId::{AcknowledgeReview, RegisterDissent};
    match (annotation_artifact, operation) {
        (ServiceReview, AcknowledgeReview) => Some(&ACK_SERVICE_REVIEW),
        (ServiceAccountability, RegisterDissent) => Some(&DISSENT_SERVICE_ACCOUNTABILITY),
        (RerouteMitigationReview, AcknowledgeReview) => Some(&ACK_REROUTE_REVIEW),
        (UnresolvedAccountability, RegisterDissent) => Some(&DISSENT_UNRESOLVED_ACCOUNTABILITY),
        (NonServiceStagingReview, AcknowledgeReview) => Some(&ACK_NONSERVICE_STAGING_REVIEW),
        (NonServiceAccountability, RegisterDissent) => Some(&DISSENT_NONSERVICE_ACCOUNTABILITY),
        (DurableClosureAccountability, RegisterDissent) => Some(&DISSENT_DURABLE_CLOSURE),
        (ServiceReview | RerouteMitigationReview | NonServiceStagingReview, RegisterDissent)
        | (
            ServiceAccountability
            | UnresolvedAccountability
            | NonServiceAccountability
            | DurableClosureAccountability,
            AcknowledgeReview,
        ) => None,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ActTwoPublicAnswerabilityOperationId {
    ReplyToReview,
    PreserveDissentMemory,
}

impl ActTwoPublicAnswerabilityOperationId {
    pub const ALL: [Self; 2] = [Self::ReplyToReview, Self::PreserveDissentMemory];

    pub const fn key(self) -> &'static str {
        match self {
            Self::ReplyToReview => "operation.harbor-reply-review-answerability",
            Self::PreserveDissentMemory => "operation.harbor-preserve-dissent-civic-memory",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        match key.to_ascii_lowercase().as_str() {
            "review" | "reply" | "review-reply" | "answer-review" => Some(Self::ReplyToReview),
            "dissent" | "memory" | "civic-memory" | "preserve-dissent" => {
                Some(Self::PreserveDissentMemory)
            }
            "operation.harbor-reply-review-answerability" => Some(Self::ReplyToReview),
            "operation.harbor-preserve-dissent-civic-memory" => Some(Self::PreserveDissentMemory),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ActTwoPublicAnswerabilityArtifactId {
    ServiceReviewReply,
    ServiceAccountabilityCivicMemory,
    RerouteMitigationReviewReply,
    UnresolvedAccountabilityCivicMemory,
    NonServiceStagingReviewReply,
    NonServiceAccountabilityCivicMemory,
    DurableClosureAccountabilityCivicMemory,
}

impl ActTwoPublicAnswerabilityArtifactId {
    pub const fn key(self) -> &'static str {
        match self {
            Self::ServiceReviewReply => "artifact.harbor-service-review-answerability-reply",
            Self::ServiceAccountabilityCivicMemory => {
                "artifact.harbor-service-accountability-civic-memory"
            }
            Self::RerouteMitigationReviewReply => {
                "artifact.harbor-reroute-mitigation-review-answerability-reply"
            }
            Self::UnresolvedAccountabilityCivicMemory => {
                "artifact.harbor-unresolved-accountability-civic-memory"
            }
            Self::NonServiceStagingReviewReply => {
                "artifact.harbor-nonservice-staging-review-answerability-reply"
            }
            Self::NonServiceAccountabilityCivicMemory => {
                "artifact.harbor-nonservice-accountability-civic-memory"
            }
            Self::DurableClosureAccountabilityCivicMemory => {
                "artifact.harbor-durable-closure-accountability-civic-memory"
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ActTwoPublicAnswerabilityDecisionDef {
    pub operation: ActTwoPublicAnswerabilityOperationId,
    pub source_public_reasoning_artifact: ActTwoPublicReasoningArtifactId,
    pub local_artifact: ActTwoPublicAnswerabilityArtifactId,
    pub review_answerability_replied: bool,
    pub dissent_civic_memory_recorded: bool,
    pub public_answerability_visible: bool,
    pub harbor_trust_delta: i16,
    pub creates_adjudication: bool,
    pub creates_implementation_authority: bool,
    pub creates_review_admission: bool,
    pub creates_resource_allocation: bool,
    pub creates_funding: bool,
    pub adds_service_fulfillment: bool,
    pub creates_labor_duty: bool,
    pub creates_provider_entitlement: bool,
    pub reactivates_service: bool,
    pub creates_emergency_authority: bool,
    pub creates_contract_or_service_decision: bool,
    pub creates_interop_assignment: bool,
    pub reopens_appeal_or_recovery: bool,
    pub creates_administrative_order: bool,
    pub consequence: &'static str,
}

pub const ACT_TWO_PUBLIC_ANSWERABILITY_CASE_ID: &str =
    "case.relay-17-harbor-public-answerability-response";
pub const ACT_TWO_PUBLIC_ANSWERABILITY_CASE: &str = "Imani Cross receives the exact Tidegate public-reasoning acknowledgment or dissent-register artifact at the Harbor Study Cell as already-public discourse. In her established public-evidence-tutor role she may reply that an already-admitted review remains publicly answerable without ordering another decision, or preserve registered dissent in civic memory so it stays contextualized and challengeable. This is deliberative response only: it does not reuse Harbor coordination, reopen Harbor watch, adjudicate, implement, allocate or fund, fulfill service, assign labor or interoperability work, create provider or contract authority, revive emergency power, reopen appeal/recovery, or issue an administrative order.";

const fn public_answerability_decision(
    operation: ActTwoPublicAnswerabilityOperationId,
    source_public_reasoning_artifact: ActTwoPublicReasoningArtifactId,
    local_artifact: ActTwoPublicAnswerabilityArtifactId,
    review_answerability_replied: bool,
    harbor_trust_delta: i16,
    consequence: &'static str,
) -> ActTwoPublicAnswerabilityDecisionDef {
    ActTwoPublicAnswerabilityDecisionDef {
        operation,
        source_public_reasoning_artifact,
        local_artifact,
        review_answerability_replied,
        dissent_civic_memory_recorded: !review_answerability_replied,
        public_answerability_visible: true,
        harbor_trust_delta,
        creates_adjudication: false,
        creates_implementation_authority: false,
        creates_review_admission: false,
        creates_resource_allocation: false,
        creates_funding: false,
        adds_service_fulfillment: false,
        creates_labor_duty: false,
        creates_provider_entitlement: false,
        reactivates_service: false,
        creates_emergency_authority: false,
        creates_contract_or_service_decision: false,
        creates_interop_assignment: false,
        reopens_appeal_or_recovery: false,
        creates_administrative_order: false,
        consequence,
    }
}

const ANSWER_SERVICE_REVIEW: ActTwoPublicAnswerabilityDecisionDef = public_answerability_decision(
    ActTwoPublicAnswerabilityOperationId::ReplyToReview,
    ActTwoPublicReasoningArtifactId::ServiceReviewAcknowledgment,
    ActTwoPublicAnswerabilityArtifactId::ServiceReviewReply,
    true,
    50,
    "Imani records one deliberative reply that the already-admitted service review remains publicly answerable; Phase 15 stays the sole review admission and Harbor receives no implementation authority.",
);
const MEMORY_SERVICE_ACCOUNTABILITY: ActTwoPublicAnswerabilityDecisionDef =
    public_answerability_decision(
        ActTwoPublicAnswerabilityOperationId::PreserveDissentMemory,
        ActTwoPublicReasoningArtifactId::ServiceAccountabilityDissent,
        ActTwoPublicAnswerabilityArtifactId::ServiceAccountabilityCivicMemory,
        false,
        25,
        "Imani preserves the registered service-load dissent as contextualized civic memory that remains receivable and challengeable without fulfillment credit, provider entitlement, or review synthesis.",
    );
const ANSWER_REROUTE_REVIEW: ActTwoPublicAnswerabilityDecisionDef = public_answerability_decision(
    ActTwoPublicAnswerabilityOperationId::ReplyToReview,
    ActTwoPublicReasoningArtifactId::RerouteMitigationReviewAcknowledgment,
    ActTwoPublicAnswerabilityArtifactId::RerouteMitigationReviewReply,
    true,
    50,
    "Imani replies that the existing reroute-mitigation review remains answerable in public while refusal and reroute remain non-fulfillment and no body is ordered to decide again.",
);
const MEMORY_UNRESOLVED_ACCOUNTABILITY: ActTwoPublicAnswerabilityDecisionDef =
    public_answerability_decision(
        ActTwoPublicAnswerabilityOperationId::PreserveDissentMemory,
        ActTwoPublicReasoningArtifactId::UnresolvedAccountabilityDissent,
        ActTwoPublicAnswerabilityArtifactId::UnresolvedAccountabilityCivicMemory,
        false,
        25,
        "Imani preserves unresolved-load dissent as public civic memory only; it remains challengeable without becoming review, service, labor, allocation, or an administrative order.",
    );
const ANSWER_NONSERVICE_STAGING_REVIEW: ActTwoPublicAnswerabilityDecisionDef =
    public_answerability_decision(
        ActTwoPublicAnswerabilityOperationId::ReplyToReview,
        ActTwoPublicReasoningArtifactId::NonServiceStagingReviewAcknowledgment,
        ActTwoPublicAnswerabilityArtifactId::NonServiceStagingReviewReply,
        true,
        50,
        "Imani preserves public answerability around the already-admitted non-service staging review while portability, recovery, and record transfer remain non-service and no implementation order is created.",
    );
const MEMORY_NONSERVICE_ACCOUNTABILITY: ActTwoPublicAnswerabilityDecisionDef =
    public_answerability_decision(
        ActTwoPublicAnswerabilityOperationId::PreserveDissentMemory,
        ActTwoPublicReasoningArtifactId::NonServiceAccountabilityDissent,
        ActTwoPublicAnswerabilityArtifactId::NonServiceAccountabilityCivicMemory,
        false,
        25,
        "Imani keeps non-service dissent in civic memory with its explicit no-service, no-labor, no-provider, no-contract, and no-interoperability-assignment boundary intact.",
    );
const MEMORY_DURABLE_CLOSURE: ActTwoPublicAnswerabilityDecisionDef = public_answerability_decision(
    ActTwoPublicAnswerabilityOperationId::PreserveDissentMemory,
    ActTwoPublicReasoningArtifactId::DurableClosureAccountabilityDissent,
    ActTwoPublicAnswerabilityArtifactId::DurableClosureAccountabilityCivicMemory,
    false,
    50,
    "Imani preserves durable-closure dissent as challengeable civic memory; closure remains inactive and cannot become re-entry, service, contract, emergency, appeal, or administrative authority.",
);

pub fn act_two_public_answerability_decision(
    reasoning_artifact: ActTwoPublicReasoningArtifactId,
    operation: ActTwoPublicAnswerabilityOperationId,
) -> Option<&'static ActTwoPublicAnswerabilityDecisionDef> {
    use ActTwoPublicAnswerabilityOperationId::{PreserveDissentMemory, ReplyToReview};
    use ActTwoPublicReasoningArtifactId::*;
    match (reasoning_artifact, operation) {
        (ServiceReviewAcknowledgment, ReplyToReview) => Some(&ANSWER_SERVICE_REVIEW),
        (ServiceAccountabilityDissent, PreserveDissentMemory) => {
            Some(&MEMORY_SERVICE_ACCOUNTABILITY)
        }
        (RerouteMitigationReviewAcknowledgment, ReplyToReview) => Some(&ANSWER_REROUTE_REVIEW),
        (UnresolvedAccountabilityDissent, PreserveDissentMemory) => {
            Some(&MEMORY_UNRESOLVED_ACCOUNTABILITY)
        }
        (NonServiceStagingReviewAcknowledgment, ReplyToReview) => {
            Some(&ANSWER_NONSERVICE_STAGING_REVIEW)
        }
        (NonServiceAccountabilityDissent, PreserveDissentMemory) => {
            Some(&MEMORY_NONSERVICE_ACCOUNTABILITY)
        }
        (DurableClosureAccountabilityDissent, PreserveDissentMemory) => {
            Some(&MEMORY_DURABLE_CLOSURE)
        }
        (
            ServiceReviewAcknowledgment
            | RerouteMitigationReviewAcknowledgment
            | NonServiceStagingReviewAcknowledgment,
            PreserveDissentMemory,
        )
        | (
            ServiceAccountabilityDissent
            | UnresolvedAccountabilityDissent
            | NonServiceAccountabilityDissent
            | DurableClosureAccountabilityDissent,
            ReplyToReview,
        ) => None,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ActTwoCivicSynthesisOperationId {
    SynthesizeReviewAnswerability,
    ContextualizeDissentMemory,
}

impl ActTwoCivicSynthesisOperationId {
    pub const ALL: [Self; 2] = [
        Self::SynthesizeReviewAnswerability,
        Self::ContextualizeDissentMemory,
    ];

    pub const fn key(self) -> &'static str {
        match self {
            Self::SynthesizeReviewAnswerability => {
                "operation.breakwater-synthesize-review-answerability"
            }
            Self::ContextualizeDissentMemory => {
                "operation.breakwater-contextualize-dissent-civic-memory"
            }
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        match key.to_ascii_lowercase().as_str() {
            "review" | "synthesize" | "review-synthesis" => {
                Some(Self::SynthesizeReviewAnswerability)
            }
            "dissent" | "context" | "civic-context" | "teaching" => {
                Some(Self::ContextualizeDissentMemory)
            }
            "operation.breakwater-synthesize-review-answerability" => {
                Some(Self::SynthesizeReviewAnswerability)
            }
            "operation.breakwater-contextualize-dissent-civic-memory" => {
                Some(Self::ContextualizeDissentMemory)
            }
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ActTwoCivicSynthesisArtifactId {
    ServiceReviewCivicSynthesis,
    ServiceAccountabilityCivicContext,
    RerouteMitigationReviewCivicSynthesis,
    UnresolvedAccountabilityCivicContext,
    NonServiceStagingReviewCivicSynthesis,
    NonServiceAccountabilityCivicContext,
    DurableClosureAccountabilityCivicContext,
}

impl ActTwoCivicSynthesisArtifactId {
    pub const fn key(self) -> &'static str {
        match self {
            Self::ServiceReviewCivicSynthesis => {
                "artifact.breakwater-service-review-civic-synthesis"
            }
            Self::ServiceAccountabilityCivicContext => {
                "artifact.breakwater-service-accountability-civic-context"
            }
            Self::RerouteMitigationReviewCivicSynthesis => {
                "artifact.breakwater-reroute-mitigation-review-civic-synthesis"
            }
            Self::UnresolvedAccountabilityCivicContext => {
                "artifact.breakwater-unresolved-accountability-civic-context"
            }
            Self::NonServiceStagingReviewCivicSynthesis => {
                "artifact.breakwater-nonservice-staging-review-civic-synthesis"
            }
            Self::NonServiceAccountabilityCivicContext => {
                "artifact.breakwater-nonservice-accountability-civic-context"
            }
            Self::DurableClosureAccountabilityCivicContext => {
                "artifact.breakwater-durable-closure-accountability-civic-context"
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ActTwoCivicSynthesisDecisionDef {
    pub operation: ActTwoCivicSynthesisOperationId,
    pub source_public_answerability_artifact: ActTwoPublicAnswerabilityArtifactId,
    pub local_artifact: ActTwoCivicSynthesisArtifactId,
    pub review_answerability_synthesized: bool,
    pub dissent_context_taught: bool,
    pub public_civic_synthesis_visible: bool,
    pub creates_adjudication: bool,
    pub creates_implementation_authority: bool,
    pub creates_review_admission: bool,
    pub creates_resource_allocation: bool,
    pub creates_funding: bool,
    pub adds_service_fulfillment: bool,
    pub creates_labor_duty: bool,
    pub creates_provider_entitlement: bool,
    pub reactivates_service: bool,
    pub creates_emergency_authority: bool,
    pub creates_contract_or_service_decision: bool,
    pub creates_interop_assignment: bool,
    pub reopens_appeal_or_recovery: bool,
    pub creates_administrative_order: bool,
    pub creates_learning_or_mastery_authority: bool,
    pub creates_cryptographic_proof: bool,
    pub consequence: &'static str,
}

pub const ACT_TWO_CIVIC_SYNTHESIS_CASE_ID: &str = "case.relay-17-breakwater-civic-synthesis-record";
pub const ACT_TWO_CIVIC_SYNTHESIS_CASE: &str = "Mara Keene receives the exact Harbor public-answerability artifact at the existing Breakwater Forum as already-public civic discourse. Phase 21 uses only the inspectable-trail function already authored into her Breakwater ordinary-review convenor role, while ordinary-review, admission, and resource authority remain unexercised: she may synthesize why an already-admitted Phase-15 review remains answerable to reasons and contestable in public, or teach the context that keeps registered dissent receivable and challengeable. This is civic synthesis/public teaching only: it does not adjudicate, rehear, readmit, reconsider, implement, allocate or fund, fulfill service, assign labor or interoperability work, create provider or contract authority, revive emergency power, reopen appeal/recovery, issue an administrative order, create learning/mastery credit, or mint cryptographic proof.";

const fn civic_synthesis_decision(
    operation: ActTwoCivicSynthesisOperationId,
    source_public_answerability_artifact: ActTwoPublicAnswerabilityArtifactId,
    local_artifact: ActTwoCivicSynthesisArtifactId,
    review_answerability_synthesized: bool,
    consequence: &'static str,
) -> ActTwoCivicSynthesisDecisionDef {
    ActTwoCivicSynthesisDecisionDef {
        operation,
        source_public_answerability_artifact,
        local_artifact,
        review_answerability_synthesized,
        dissent_context_taught: !review_answerability_synthesized,
        public_civic_synthesis_visible: true,
        creates_adjudication: false,
        creates_implementation_authority: false,
        creates_review_admission: false,
        creates_resource_allocation: false,
        creates_funding: false,
        adds_service_fulfillment: false,
        creates_labor_duty: false,
        creates_provider_entitlement: false,
        reactivates_service: false,
        creates_emergency_authority: false,
        creates_contract_or_service_decision: false,
        creates_interop_assignment: false,
        reopens_appeal_or_recovery: false,
        creates_administrative_order: false,
        creates_learning_or_mastery_authority: false,
        creates_cryptographic_proof: false,
        consequence,
    }
}

const SYNTHESIZE_SERVICE_REVIEW: ActTwoCivicSynthesisDecisionDef = civic_synthesis_decision(
    ActTwoCivicSynthesisOperationId::SynthesizeReviewAnswerability,
    ActTwoPublicAnswerabilityArtifactId::ServiceReviewReply,
    ActTwoCivicSynthesisArtifactId::ServiceReviewCivicSynthesis,
    true,
    "Mara records a public synthesis that the already-admitted service review remains answerable to reasons and publicly contestable; Phase 15 remains the sole admission and nobody is ordered to rehear or implement it.",
);
const CONTEXT_SERVICE_ACCOUNTABILITY: ActTwoCivicSynthesisDecisionDef = civic_synthesis_decision(
    ActTwoCivicSynthesisOperationId::ContextualizeDissentMemory,
    ActTwoPublicAnswerabilityArtifactId::ServiceAccountabilityCivicMemory,
    ActTwoCivicSynthesisArtifactId::ServiceAccountabilityCivicContext,
    false,
    "Mara teaches the public context of the service-load dissent so it stays receivable and challengeable without becoming review, fulfillment credit, provider entitlement, or policy direction.",
);
const SYNTHESIZE_REROUTE_REVIEW: ActTwoCivicSynthesisDecisionDef = civic_synthesis_decision(
    ActTwoCivicSynthesisOperationId::SynthesizeReviewAnswerability,
    ActTwoPublicAnswerabilityArtifactId::RerouteMitigationReviewReply,
    ActTwoCivicSynthesisArtifactId::RerouteMitigationReviewCivicSynthesis,
    true,
    "Mara synthesizes the public reasons around the existing reroute-mitigation review while refusal and reroute remain non-fulfillment and no second review, reconsideration, or implementation order is created.",
);
const CONTEXT_UNRESOLVED_ACCOUNTABILITY: ActTwoCivicSynthesisDecisionDef = civic_synthesis_decision(
    ActTwoCivicSynthesisOperationId::ContextualizeDissentMemory,
    ActTwoPublicAnswerabilityArtifactId::UnresolvedAccountabilityCivicMemory,
    ActTwoCivicSynthesisArtifactId::UnresolvedAccountabilityCivicContext,
    false,
    "Mara teaches why unresolved-load dissent remains publicly receivable and challengeable without converting it into review, service, labor, allocation, entitlement, or administrative authority.",
);
const SYNTHESIZE_NONSERVICE_STAGING_REVIEW: ActTwoCivicSynthesisDecisionDef =
    civic_synthesis_decision(
        ActTwoCivicSynthesisOperationId::SynthesizeReviewAnswerability,
        ActTwoPublicAnswerabilityArtifactId::NonServiceStagingReviewReply,
        ActTwoCivicSynthesisArtifactId::NonServiceStagingReviewCivicSynthesis,
        true,
        "Mara can type a civic synthesis for the already-admitted non-service staging review without changing its portability/recovery/non-service boundaries; the valid predecessor remains unreachable when Review Bench capacity is absent.",
    );
const CONTEXT_NONSERVICE_ACCOUNTABILITY: ActTwoCivicSynthesisDecisionDef =
    civic_synthesis_decision(
        ActTwoCivicSynthesisOperationId::ContextualizeDissentMemory,
        ActTwoPublicAnswerabilityArtifactId::NonServiceAccountabilityCivicMemory,
        ActTwoCivicSynthesisArtifactId::NonServiceAccountabilityCivicContext,
        false,
        "Mara teaches the non-service dissent context while preserving its explicit no-service, no-labor, no-provider, no-contract, and no-interoperability-assignment boundary.",
    );
const CONTEXT_DURABLE_CLOSURE: ActTwoCivicSynthesisDecisionDef = civic_synthesis_decision(
    ActTwoCivicSynthesisOperationId::ContextualizeDissentMemory,
    ActTwoPublicAnswerabilityArtifactId::DurableClosureAccountabilityCivicMemory,
    ActTwoCivicSynthesisArtifactId::DurableClosureAccountabilityCivicContext,
    false,
    "Mara teaches the durable-closure civic context as a challengeable public record; closure remains inactive and cannot become re-entry, service, contract, emergency, appeal, review, or administrative authority.",
);

pub fn act_two_civic_synthesis_decision(
    answerability_artifact: ActTwoPublicAnswerabilityArtifactId,
    operation: ActTwoCivicSynthesisOperationId,
) -> Option<&'static ActTwoCivicSynthesisDecisionDef> {
    use ActTwoCivicSynthesisOperationId::{
        ContextualizeDissentMemory, SynthesizeReviewAnswerability,
    };
    use ActTwoPublicAnswerabilityArtifactId::*;
    match (answerability_artifact, operation) {
        (ServiceReviewReply, SynthesizeReviewAnswerability) => Some(&SYNTHESIZE_SERVICE_REVIEW),
        (ServiceAccountabilityCivicMemory, ContextualizeDissentMemory) => {
            Some(&CONTEXT_SERVICE_ACCOUNTABILITY)
        }
        (RerouteMitigationReviewReply, SynthesizeReviewAnswerability) => {
            Some(&SYNTHESIZE_REROUTE_REVIEW)
        }
        (UnresolvedAccountabilityCivicMemory, ContextualizeDissentMemory) => {
            Some(&CONTEXT_UNRESOLVED_ACCOUNTABILITY)
        }
        (NonServiceStagingReviewReply, SynthesizeReviewAnswerability) => {
            Some(&SYNTHESIZE_NONSERVICE_STAGING_REVIEW)
        }
        (NonServiceAccountabilityCivicMemory, ContextualizeDissentMemory) => {
            Some(&CONTEXT_NONSERVICE_ACCOUNTABILITY)
        }
        (DurableClosureAccountabilityCivicMemory, ContextualizeDissentMemory) => {
            Some(&CONTEXT_DURABLE_CLOSURE)
        }
        (
            ServiceReviewReply | RerouteMitigationReviewReply | NonServiceStagingReviewReply,
            ContextualizeDissentMemory,
        )
        | (
            ServiceAccountabilityCivicMemory
            | UnresolvedAccountabilityCivicMemory
            | NonServiceAccountabilityCivicMemory
            | DurableClosureAccountabilityCivicMemory,
            SynthesizeReviewAnswerability,
        ) => None,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ActTwoPublicNoticeOperationId {
    PublishReviewNotice,
    PublishAccountabilityIndex,
}

impl ActTwoPublicNoticeOperationId {
    pub const ALL: [Self; 2] = [Self::PublishReviewNotice, Self::PublishAccountabilityIndex];

    pub const fn key(self) -> &'static str {
        match self {
            Self::PublishReviewNotice => "operation.public-key-lab-publish-review-notice",
            Self::PublishAccountabilityIndex => {
                "operation.public-key-lab-publish-accountability-index"
            }
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        match key.to_ascii_lowercase().as_str() {
            "review"
            | "notice"
            | "review-notice"
            | "publish-review"
            | "operation.public-key-lab-publish-review-notice" => Some(Self::PublishReviewNotice),
            "index"
            | "accountability"
            | "accountability-index"
            | "publish-index"
            | "operation.public-key-lab-publish-accountability-index" => {
                Some(Self::PublishAccountabilityIndex)
            }
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ActTwoPublicNoticeArtifactId {
    ServiceReviewNotice,
    ServiceAccountabilityIndex,
    RerouteMitigationReviewNotice,
    UnresolvedAccountabilityIndex,
    NonServiceStagingReviewNotice,
    NonServiceAccountabilityIndex,
    DurableClosureAccountabilityIndex,
}

impl ActTwoPublicNoticeArtifactId {
    pub const fn key(self) -> &'static str {
        match self {
            Self::ServiceReviewNotice => "artifact.public-key-lab-service-review-notice",
            Self::ServiceAccountabilityIndex => {
                "artifact.public-key-lab-service-accountability-index"
            }
            Self::RerouteMitigationReviewNotice => {
                "artifact.public-key-lab-reroute-mitigation-review-notice"
            }
            Self::UnresolvedAccountabilityIndex => {
                "artifact.public-key-lab-unresolved-accountability-index"
            }
            Self::NonServiceStagingReviewNotice => {
                "artifact.public-key-lab-nonservice-staging-review-notice"
            }
            Self::NonServiceAccountabilityIndex => {
                "artifact.public-key-lab-nonservice-accountability-index"
            }
            Self::DurableClosureAccountabilityIndex => {
                "artifact.public-key-lab-durable-closure-accountability-index"
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ActTwoPublicNoticeDecisionDef {
    pub operation: ActTwoPublicNoticeOperationId,
    pub source_docket_artifact: ActTwoCivicDocketArtifactId,
    pub local_artifact: ActTwoPublicNoticeArtifactId,
    pub review_notice_published: bool,
    pub accountability_index_published: bool,
    pub public_visibility_recorded: bool,
    pub meshwright_trust_delta: i16,
    pub creates_review_admission: bool,
    pub adds_service_fulfillment: bool,
    pub creates_labor_duty: bool,
    pub creates_provider_entitlement: bool,
    pub reactivates_service: bool,
    pub creates_emergency_authority: bool,
    pub consequence: &'static str,
}

pub const ACT_TWO_PUBLIC_NOTICE_CASE_ID: &str = "case.relay-17-public-key-lab-audit-index";
pub const ACT_TWO_PUBLIC_NOTICE_CASE: &str = "Jun Park receives the exact settled Registry civic-docket operation, local artifact, review-admitted flag, and accountability-recorded flag as public-record input. A Registry review admission may publish exactly one bounded public review notice; an accountability-only docket may publish only an accountability index entry. Publication is civic visibility, not cryptographic authority, service, labor, provider entitlement, emergency authority, a new review admission, or a reopening of any earlier campaign decision.";

const NOTICE_SERVICE_REVIEW: ActTwoPublicNoticeDecisionDef = ActTwoPublicNoticeDecisionDef {
    operation: ActTwoPublicNoticeOperationId::PublishReviewNotice,
    source_docket_artifact: ActTwoCivicDocketArtifactId::ServiceReviewDocketAdmission,
    local_artifact: ActTwoPublicNoticeArtifactId::ServiceReviewNotice,
    review_notice_published: true,
    accountability_index_published: false,
    public_visibility_recorded: true,
    meshwright_trust_delta: 50,
    creates_review_admission: false,
    adds_service_fulfillment: false,
    creates_labor_duty: false,
    creates_provider_entitlement: false,
    reactivates_service: false,
    creates_emergency_authority: false,
    consequence: "Jun publishes one bounded public notice that the already-admitted service-relief review exists. The notice does not fund, admit, fulfill, or authorize another service action.",
};

const NOTICE_SERVICE_INDEX: ActTwoPublicNoticeDecisionDef = ActTwoPublicNoticeDecisionDef {
    operation: ActTwoPublicNoticeOperationId::PublishAccountabilityIndex,
    source_docket_artifact: ActTwoCivicDocketArtifactId::ServiceQueueAccountabilityDocket,
    local_artifact: ActTwoPublicNoticeArtifactId::ServiceAccountabilityIndex,
    review_notice_published: false,
    accountability_index_published: true,
    public_visibility_recorded: true,
    meshwright_trust_delta: 25,
    creates_review_admission: false,
    adds_service_fulfillment: false,
    creates_labor_duty: false,
    creates_provider_entitlement: false,
    reactivates_service: false,
    creates_emergency_authority: false,
    consequence: "Jun indexes the service-load accountability record for public inspection. Queue evidence remains record-only and does not become a funded review or service entitlement.",
};

const NOTICE_REROUTE_REVIEW: ActTwoPublicNoticeDecisionDef = ActTwoPublicNoticeDecisionDef {
    operation: ActTwoPublicNoticeOperationId::PublishReviewNotice,
    source_docket_artifact: ActTwoCivicDocketArtifactId::RerouteMitigationReviewDocketAdmission,
    local_artifact: ActTwoPublicNoticeArtifactId::RerouteMitigationReviewNotice,
    review_notice_published: true,
    accountability_index_published: false,
    public_visibility_recorded: true,
    meshwright_trust_delta: 50,
    creates_review_admission: false,
    adds_service_fulfillment: false,
    creates_labor_duty: false,
    creates_provider_entitlement: false,
    reactivates_service: false,
    creates_emergency_authority: false,
    consequence: "Jun publishes the existing mitigation-review admission while explicitly retaining the underlying reroute or refusal as non-fulfillment.",
};

const NOTICE_UNRESOLVED_INDEX: ActTwoPublicNoticeDecisionDef = ActTwoPublicNoticeDecisionDef {
    operation: ActTwoPublicNoticeOperationId::PublishAccountabilityIndex,
    source_docket_artifact: ActTwoCivicDocketArtifactId::UnresolvedAccountabilityDocket,
    local_artifact: ActTwoPublicNoticeArtifactId::UnresolvedAccountabilityIndex,
    review_notice_published: false,
    accountability_index_published: true,
    public_visibility_recorded: true,
    meshwright_trust_delta: 25,
    creates_review_admission: false,
    adds_service_fulfillment: false,
    creates_labor_duty: false,
    creates_provider_entitlement: false,
    reactivates_service: false,
    creates_emergency_authority: false,
    consequence: "Jun publishes an accountability index entry for unresolved load. Public visibility supplies no fulfillment credit and creates no review admission.",
};

const NOTICE_NONSERVICE_REVIEW: ActTwoPublicNoticeDecisionDef = ActTwoPublicNoticeDecisionDef {
    operation: ActTwoPublicNoticeOperationId::PublishReviewNotice,
    source_docket_artifact: ActTwoCivicDocketArtifactId::NonServiceStagingReviewDocketAdmission,
    local_artifact: ActTwoPublicNoticeArtifactId::NonServiceStagingReviewNotice,
    review_notice_published: true,
    accountability_index_published: false,
    public_visibility_recorded: true,
    meshwright_trust_delta: 50,
    creates_review_admission: false,
    adds_service_fulfillment: false,
    creates_labor_duty: false,
    creates_provider_entitlement: false,
    reactivates_service: false,
    creates_emergency_authority: false,
    consequence: "Jun publishes the already-admitted staging-review notice while preserving recovery, portability, export, and record transfer as non-service activity.",
};

const NOTICE_NONSERVICE_INDEX: ActTwoPublicNoticeDecisionDef = ActTwoPublicNoticeDecisionDef {
    operation: ActTwoPublicNoticeOperationId::PublishAccountabilityIndex,
    source_docket_artifact: ActTwoCivicDocketArtifactId::NonServiceAccountabilityDocket,
    local_artifact: ActTwoPublicNoticeArtifactId::NonServiceAccountabilityIndex,
    review_notice_published: false,
    accountability_index_published: true,
    public_visibility_recorded: true,
    meshwright_trust_delta: 25,
    creates_review_admission: false,
    adds_service_fulfillment: false,
    creates_labor_duty: false,
    creates_provider_entitlement: false,
    reactivates_service: false,
    creates_emergency_authority: false,
    consequence: "Jun indexes the non-service staging burden as public accountability evidence only. Publication cannot reactivate service, labor, or provider access.",
};

const NOTICE_CLOSURE_INDEX: ActTwoPublicNoticeDecisionDef = ActTwoPublicNoticeDecisionDef {
    operation: ActTwoPublicNoticeOperationId::PublishAccountabilityIndex,
    source_docket_artifact: ActTwoCivicDocketArtifactId::DurableClosureAccountabilityDocket,
    local_artifact: ActTwoPublicNoticeArtifactId::DurableClosureAccountabilityIndex,
    review_notice_published: false,
    accountability_index_published: true,
    public_visibility_recorded: true,
    meshwright_trust_delta: 50,
    creates_review_admission: false,
    adds_service_fulfillment: false,
    creates_labor_duty: false,
    creates_provider_entitlement: false,
    reactivates_service: false,
    creates_emergency_authority: false,
    consequence: "Jun publishes the durable-closure accountability entry in the civic index. Closure stays inactive and record-only, with no re-entry or emergency authority.",
};

pub fn act_two_public_notice_decision(
    docket_artifact: ActTwoCivicDocketArtifactId,
    operation: ActTwoPublicNoticeOperationId,
) -> Option<&'static ActTwoPublicNoticeDecisionDef> {
    use ActTwoCivicDocketArtifactId::*;
    use ActTwoPublicNoticeOperationId::{PublishAccountabilityIndex, PublishReviewNotice};

    match (docket_artifact, operation) {
        (ServiceReviewDocketAdmission, PublishReviewNotice) => Some(&NOTICE_SERVICE_REVIEW),
        (ServiceQueueAccountabilityDocket, PublishAccountabilityIndex) => {
            Some(&NOTICE_SERVICE_INDEX)
        }
        (RerouteMitigationReviewDocketAdmission, PublishReviewNotice) => {
            Some(&NOTICE_REROUTE_REVIEW)
        }
        (UnresolvedAccountabilityDocket, PublishAccountabilityIndex) => {
            Some(&NOTICE_UNRESOLVED_INDEX)
        }
        (NonServiceStagingReviewDocketAdmission, PublishReviewNotice) => {
            Some(&NOTICE_NONSERVICE_REVIEW)
        }
        (NonServiceAccountabilityDocket, PublishAccountabilityIndex) => {
            Some(&NOTICE_NONSERVICE_INDEX)
        }
        (DurableClosureAccountabilityDocket, PublishAccountabilityIndex) => {
            Some(&NOTICE_CLOSURE_INDEX)
        }
        (
            ServiceReviewDocketAdmission
            | RerouteMitigationReviewDocketAdmission
            | NonServiceStagingReviewDocketAdmission,
            PublishAccountabilityIndex,
        )
        | (
            ServiceQueueAccountabilityDocket
            | UnresolvedAccountabilityDocket
            | NonServiceAccountabilityDocket
            | DurableClosureAccountabilityDocket,
            PublishReviewNotice,
        ) => None,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ActTwoCivicWatchOperationId {
    MirrorReviewWatchBulletin,
    MirrorAccountabilityWatchBulletin,
}

impl ActTwoCivicWatchOperationId {
    pub const ALL: [Self; 2] = [
        Self::MirrorReviewWatchBulletin,
        Self::MirrorAccountabilityWatchBulletin,
    ];

    pub const fn key(self) -> &'static str {
        match self {
            Self::MirrorReviewWatchBulletin => "operation.harbor-mirror-review-watch-bulletin",
            Self::MirrorAccountabilityWatchBulletin => {
                "operation.harbor-mirror-accountability-watch-bulletin"
            }
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        match key.to_ascii_lowercase().as_str() {
            "review"
            | "review-watch"
            | "watch-review"
            | "mirror-review"
            | "operation.harbor-mirror-review-watch-bulletin" => {
                Some(Self::MirrorReviewWatchBulletin)
            }
            "index"
            | "accountability"
            | "accountability-watch"
            | "watch-accountability"
            | "mirror-index"
            | "operation.harbor-mirror-accountability-watch-bulletin" => {
                Some(Self::MirrorAccountabilityWatchBulletin)
            }
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ActTwoCivicWatchArtifactId {
    ServiceReview,
    ServiceAccountability,
    RerouteMitigationReview,
    UnresolvedAccountability,
    NonServiceStagingReview,
    NonServiceAccountability,
    DurableClosureAccountability,
}

impl ActTwoCivicWatchArtifactId {
    pub const fn key(self) -> &'static str {
        match self {
            Self::ServiceReview => "artifact.harbor-service-review-watch-bulletin",
            Self::ServiceAccountability => "artifact.harbor-service-accountability-watch-bulletin",
            Self::RerouteMitigationReview => {
                "artifact.harbor-reroute-mitigation-review-watch-bulletin"
            }
            Self::UnresolvedAccountability => {
                "artifact.harbor-unresolved-accountability-watch-bulletin"
            }
            Self::NonServiceStagingReview => {
                "artifact.harbor-nonservice-staging-review-watch-bulletin"
            }
            Self::NonServiceAccountability => {
                "artifact.harbor-nonservice-accountability-watch-bulletin"
            }
            Self::DurableClosureAccountability => {
                "artifact.harbor-durable-closure-accountability-watch-bulletin"
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ActTwoCivicWatchDecisionDef {
    pub operation: ActTwoCivicWatchOperationId,
    pub source_public_notice_artifact: ActTwoPublicNoticeArtifactId,
    pub local_artifact: ActTwoCivicWatchArtifactId,
    pub review_watch_completed: bool,
    pub accountability_watch_completed: bool,
    pub civic_readership_visible: bool,
    pub harbor_trust_delta: i16,
    pub creates_review_admission: bool,
    pub adds_service_fulfillment: bool,
    pub creates_labor_duty: bool,
    pub creates_provider_entitlement: bool,
    pub reactivates_service: bool,
    pub creates_emergency_authority: bool,
    pub consequence: &'static str,
}

pub const ACT_TWO_CIVIC_WATCH_CASE_ID: &str = "case.relay-17-harbor-civic-watch-bulletin";
pub const ACT_TWO_CIVIC_WATCH_CASE: &str = "Imani Cross receives the exact already-public Public Key Lab publication as civic-readership input. A public review notice may be mirrored only as one review-watch bulletin acknowledging that the already-admitted review is publicly monitorable; an accountability index may be mirrored only as one accountability-watch bulletin. Harbor circulation observes public records only: it admits no review, fulfills no service, allocates no public resource, creates no labor or provider entitlement, exercises no emergency authority, and reopens no earlier Relay-17 decision.";

const fn civic_watch_decision(
    operation: ActTwoCivicWatchOperationId,
    source_public_notice_artifact: ActTwoPublicNoticeArtifactId,
    local_artifact: ActTwoCivicWatchArtifactId,
    review_watch_completed: bool,
    harbor_trust_delta: i16,
    consequence: &'static str,
) -> ActTwoCivicWatchDecisionDef {
    ActTwoCivicWatchDecisionDef {
        operation,
        source_public_notice_artifact,
        local_artifact,
        review_watch_completed,
        accountability_watch_completed: !review_watch_completed,
        civic_readership_visible: true,
        harbor_trust_delta,
        creates_review_admission: false,
        adds_service_fulfillment: false,
        creates_labor_duty: false,
        creates_provider_entitlement: false,
        reactivates_service: false,
        creates_emergency_authority: false,
        consequence,
    }
}

const WATCH_SERVICE_REVIEW: ActTwoCivicWatchDecisionDef = civic_watch_decision(
    ActTwoCivicWatchOperationId::MirrorReviewWatchBulletin,
    ActTwoPublicNoticeArtifactId::ServiceReviewNotice,
    ActTwoCivicWatchArtifactId::ServiceReview,
    true,
    50,
    "Imani mirrors the already-admitted service review as a Harbor review-watch bulletin. Readers can monitor that public review without creating another admission or service entitlement.",
);
const WATCH_SERVICE_INDEX: ActTwoCivicWatchDecisionDef = civic_watch_decision(
    ActTwoCivicWatchOperationId::MirrorAccountabilityWatchBulletin,
    ActTwoPublicNoticeArtifactId::ServiceAccountabilityIndex,
    ActTwoCivicWatchArtifactId::ServiceAccountability,
    false,
    25,
    "Imani mirrors the public service-load index as an accountability-watch bulletin; queue evidence stays record-only and supplies no fulfillment credit.",
);
const WATCH_REROUTE_REVIEW: ActTwoCivicWatchDecisionDef = civic_watch_decision(
    ActTwoCivicWatchOperationId::MirrorReviewWatchBulletin,
    ActTwoPublicNoticeArtifactId::RerouteMitigationReviewNotice,
    ActTwoCivicWatchArtifactId::RerouteMitigationReview,
    true,
    50,
    "Imani mirrors the existing mitigation review notice for public watch while preserving the underlying reroute or refusal as non-fulfillment.",
);
const WATCH_UNRESOLVED_INDEX: ActTwoCivicWatchDecisionDef = civic_watch_decision(
    ActTwoCivicWatchOperationId::MirrorAccountabilityWatchBulletin,
    ActTwoPublicNoticeArtifactId::UnresolvedAccountabilityIndex,
    ActTwoCivicWatchArtifactId::UnresolvedAccountability,
    false,
    25,
    "Imani makes unresolved load visible to Harbor readers as accountability-watch evidence only; no review admission or service action follows.",
);
const WATCH_NONSERVICE_REVIEW: ActTwoCivicWatchDecisionDef = civic_watch_decision(
    ActTwoCivicWatchOperationId::MirrorReviewWatchBulletin,
    ActTwoPublicNoticeArtifactId::NonServiceStagingReviewNotice,
    ActTwoCivicWatchArtifactId::NonServiceStagingReview,
    true,
    50,
    "Imani mirrors the already-admitted staging review while keeping recovery, portability, export, and record transfer explicitly non-service.",
);
const WATCH_NONSERVICE_INDEX: ActTwoCivicWatchDecisionDef = civic_watch_decision(
    ActTwoCivicWatchOperationId::MirrorAccountabilityWatchBulletin,
    ActTwoPublicNoticeArtifactId::NonServiceAccountabilityIndex,
    ActTwoCivicWatchArtifactId::NonServiceAccountability,
    false,
    25,
    "Imani circulates the non-service accountability index to Harbor readers without reactivating service, labor, or provider access.",
);
const WATCH_CLOSURE_INDEX: ActTwoCivicWatchDecisionDef = civic_watch_decision(
    ActTwoCivicWatchOperationId::MirrorAccountabilityWatchBulletin,
    ActTwoPublicNoticeArtifactId::DurableClosureAccountabilityIndex,
    ActTwoCivicWatchArtifactId::DurableClosureAccountability,
    false,
    50,
    "Imani mirrors the durable-closure accountability entry as a public bulletin. Closure remains inactive and record-only, with no re-entry or emergency authority.",
);

pub fn act_two_civic_watch_decision(
    notice_artifact: ActTwoPublicNoticeArtifactId,
    operation: ActTwoCivicWatchOperationId,
) -> Option<&'static ActTwoCivicWatchDecisionDef> {
    use ActTwoCivicWatchOperationId::{
        MirrorAccountabilityWatchBulletin, MirrorReviewWatchBulletin,
    };
    use ActTwoPublicNoticeArtifactId::*;
    match (notice_artifact, operation) {
        (ServiceReviewNotice, MirrorReviewWatchBulletin) => Some(&WATCH_SERVICE_REVIEW),
        (ServiceAccountabilityIndex, MirrorAccountabilityWatchBulletin) => {
            Some(&WATCH_SERVICE_INDEX)
        }
        (RerouteMitigationReviewNotice, MirrorReviewWatchBulletin) => Some(&WATCH_REROUTE_REVIEW),
        (UnresolvedAccountabilityIndex, MirrorAccountabilityWatchBulletin) => {
            Some(&WATCH_UNRESOLVED_INDEX)
        }
        (NonServiceStagingReviewNotice, MirrorReviewWatchBulletin) => {
            Some(&WATCH_NONSERVICE_REVIEW)
        }
        (NonServiceAccountabilityIndex, MirrorAccountabilityWatchBulletin) => {
            Some(&WATCH_NONSERVICE_INDEX)
        }
        (DurableClosureAccountabilityIndex, MirrorAccountabilityWatchBulletin) => {
            Some(&WATCH_CLOSURE_INDEX)
        }
        (
            ServiceReviewNotice | RerouteMitigationReviewNotice | NonServiceStagingReviewNotice,
            MirrorAccountabilityWatchBulletin,
        )
        | (
            ServiceAccountabilityIndex
            | UnresolvedAccountabilityIndex
            | NonServiceAccountabilityIndex
            | DurableClosureAccountabilityIndex,
            MirrorReviewWatchBulletin,
        ) => None,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ActTwoPublicAnnotationOperationId {
    ReviewWatch,
    AccountabilityWatch,
}

impl ActTwoPublicAnnotationOperationId {
    pub const ALL: [Self; 2] = [Self::ReviewWatch, Self::AccountabilityWatch];

    pub const fn key(self) -> &'static str {
        match self {
            Self::ReviewWatch => "operation.charter-freehouse-annotate-review-watch-bulletin",
            Self::AccountabilityWatch => {
                "operation.charter-freehouse-annotate-accountability-watch-bulletin"
            }
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        match key.to_ascii_lowercase().as_str() {
            "review"
            | "review-watch"
            | "annotate-review"
            | "operation.charter-freehouse-annotate-review-watch-bulletin" => {
                Some(Self::ReviewWatch)
            }
            "index"
            | "accountability"
            | "accountability-watch"
            | "annotate-index"
            | "operation.charter-freehouse-annotate-accountability-watch-bulletin" => {
                Some(Self::AccountabilityWatch)
            }
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ActTwoPublicAnnotationArtifactId {
    ServiceReview,
    ServiceAccountability,
    RerouteMitigationReview,
    UnresolvedAccountability,
    NonServiceStagingReview,
    NonServiceAccountability,
    DurableClosureAccountability,
}

impl ActTwoPublicAnnotationArtifactId {
    pub const fn key(self) -> &'static str {
        match self {
            Self::ServiceReview => "artifact.charter-freehouse-service-review-public-annotation",
            Self::ServiceAccountability => {
                "artifact.charter-freehouse-service-accountability-public-annotation"
            }
            Self::RerouteMitigationReview => {
                "artifact.charter-freehouse-reroute-mitigation-review-public-annotation"
            }
            Self::UnresolvedAccountability => {
                "artifact.charter-freehouse-unresolved-accountability-public-annotation"
            }
            Self::NonServiceStagingReview => {
                "artifact.charter-freehouse-nonservice-staging-review-public-annotation"
            }
            Self::NonServiceAccountability => {
                "artifact.charter-freehouse-nonservice-accountability-public-annotation"
            }
            Self::DurableClosureAccountability => {
                "artifact.charter-freehouse-durable-closure-accountability-public-annotation"
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ActTwoPublicAnnotationDecisionDef {
    pub operation: ActTwoPublicAnnotationOperationId,
    pub source_civic_watch_artifact: ActTwoCivicWatchArtifactId,
    pub local_artifact: ActTwoPublicAnnotationArtifactId,
    pub review_annotation_completed: bool,
    pub accountability_annotation_completed: bool,
    pub cross_tendency_visible: bool,
    pub charter_trust_delta: i16,
    pub creates_review_admission: bool,
    pub adds_service_fulfillment: bool,
    pub creates_labor_duty: bool,
    pub creates_provider_entitlement: bool,
    pub reactivates_service: bool,
    pub creates_emergency_authority: bool,
    pub creates_contract_or_service_decision: bool,
    pub consequence: &'static str,
}

pub const ACT_TWO_PUBLIC_ANNOTATION_CASE_ID: &str =
    "case.relay-17-charter-freehouse-public-annotation";
pub const ACT_TWO_PUBLIC_ANNOTATION_CASE: &str = "Sable Quine receives the exact already-public Harbor civic-watch bulletin as a public-discourse input at Charter Freehouse. In her established Charter League compact-drafter role she may annotate an already-admitted review bulletin with a bounded refusal/default-institution critique, or annotate an accountability bulletin so its record remains contestable across civic tendencies. The Harbor bulletin remains historical authority: this annotation drafts no contract, makes no service decision, admits no review, fulfills no service, allocates no resource, creates no labor or provider entitlement, exercises no emergency authority, and reopens no earlier Relay-17 choice.";

const fn public_annotation_decision(
    operation: ActTwoPublicAnnotationOperationId,
    source_civic_watch_artifact: ActTwoCivicWatchArtifactId,
    local_artifact: ActTwoPublicAnnotationArtifactId,
    review_annotation_completed: bool,
    charter_trust_delta: i16,
    consequence: &'static str,
) -> ActTwoPublicAnnotationDecisionDef {
    ActTwoPublicAnnotationDecisionDef {
        operation,
        source_civic_watch_artifact,
        local_artifact,
        review_annotation_completed,
        accountability_annotation_completed: !review_annotation_completed,
        cross_tendency_visible: true,
        charter_trust_delta,
        creates_review_admission: false,
        adds_service_fulfillment: false,
        creates_labor_duty: false,
        creates_provider_entitlement: false,
        reactivates_service: false,
        creates_emergency_authority: false,
        creates_contract_or_service_decision: false,
        consequence,
    }
}

const ANNOTATE_SERVICE_REVIEW: ActTwoPublicAnnotationDecisionDef = public_annotation_decision(
    ActTwoPublicAnnotationOperationId::ReviewWatch,
    ActTwoCivicWatchArtifactId::ServiceReview,
    ActTwoPublicAnnotationArtifactId::ServiceReview,
    true,
    50,
    "Sable acknowledges the already-admitted service review while adding a Charter note that public monitoring must not turn Harbor's institution into a default service gate or manufacture assent.",
);
const ANNOTATE_SERVICE_ACCOUNTABILITY: ActTwoPublicAnnotationDecisionDef =
    public_annotation_decision(
        ActTwoPublicAnnotationOperationId::AccountabilityWatch,
        ActTwoCivicWatchArtifactId::ServiceAccountability,
        ActTwoPublicAnnotationArtifactId::ServiceAccountability,
        false,
        25,
        "Sable annotates the service-load accountability bulletin so its queue record is contestable across civic tendencies without granting fulfillment credit or a new provider claim.",
    );
const ANNOTATE_REROUTE_REVIEW: ActTwoPublicAnnotationDecisionDef = public_annotation_decision(
    ActTwoPublicAnnotationOperationId::ReviewWatch,
    ActTwoCivicWatchArtifactId::RerouteMitigationReview,
    ActTwoPublicAnnotationArtifactId::RerouteMitigationReview,
    true,
    50,
    "Sable acknowledges the existing reroute-mitigation review and adds a Charter refusal-boundary note; the underlying reroute or refusal remains non-fulfillment and the existing review admission remains sole authority.",
);
const ANNOTATE_UNRESOLVED_ACCOUNTABILITY: ActTwoPublicAnnotationDecisionDef =
    public_annotation_decision(
        ActTwoPublicAnnotationOperationId::AccountabilityWatch,
        ActTwoCivicWatchArtifactId::UnresolvedAccountability,
        ActTwoPublicAnnotationArtifactId::UnresolvedAccountability,
        false,
        25,
        "Sable makes the unresolved-load bulletin contestable from the Charter tendency while preserving it as an accountability record only, not an admitted review or service promise.",
    );
const ANNOTATE_NONSERVICE_REVIEW: ActTwoPublicAnnotationDecisionDef = public_annotation_decision(
    ActTwoPublicAnnotationOperationId::ReviewWatch,
    ActTwoCivicWatchArtifactId::NonServiceStagingReview,
    ActTwoPublicAnnotationArtifactId::NonServiceStagingReview,
    true,
    50,
    "Sable acknowledges the already-admitted non-service staging review and adds a Charter boundary note that portability, recovery, export, and record transfer cannot become a default provider relationship.",
);
const ANNOTATE_NONSERVICE_ACCOUNTABILITY: ActTwoPublicAnnotationDecisionDef =
    public_annotation_decision(
        ActTwoPublicAnnotationOperationId::AccountabilityWatch,
        ActTwoCivicWatchArtifactId::NonServiceAccountability,
        ActTwoPublicAnnotationArtifactId::NonServiceAccountability,
        false,
        25,
        "Sable annotates the non-service accountability bulletin for cross-tendency contestability while preserving its explicit no-service, no-labor, and no-provider-access boundary.",
    );
const ANNOTATE_CLOSURE_ACCOUNTABILITY: ActTwoPublicAnnotationDecisionDef =
    public_annotation_decision(
        ActTwoPublicAnnotationOperationId::AccountabilityWatch,
        ActTwoCivicWatchArtifactId::DurableClosureAccountability,
        ActTwoPublicAnnotationArtifactId::DurableClosureAccountability,
        false,
        50,
        "Sable annotates the durable-closure bulletin as a contestable public record across civic tendencies; closure remains inactive and cannot become re-entry, service, contract, or emergency authority.",
    );

pub fn act_two_public_annotation_decision(
    watch_artifact: ActTwoCivicWatchArtifactId,
    operation: ActTwoPublicAnnotationOperationId,
) -> Option<&'static ActTwoPublicAnnotationDecisionDef> {
    use ActTwoCivicWatchArtifactId::*;
    use ActTwoPublicAnnotationOperationId::{AccountabilityWatch, ReviewWatch};
    match (watch_artifact, operation) {
        (ServiceReview, ReviewWatch) => Some(&ANNOTATE_SERVICE_REVIEW),
        (ServiceAccountability, AccountabilityWatch) => Some(&ANNOTATE_SERVICE_ACCOUNTABILITY),
        (RerouteMitigationReview, ReviewWatch) => Some(&ANNOTATE_REROUTE_REVIEW),
        (UnresolvedAccountability, AccountabilityWatch) => {
            Some(&ANNOTATE_UNRESOLVED_ACCOUNTABILITY)
        }
        (NonServiceStagingReview, ReviewWatch) => Some(&ANNOTATE_NONSERVICE_REVIEW),
        (NonServiceAccountability, AccountabilityWatch) => {
            Some(&ANNOTATE_NONSERVICE_ACCOUNTABILITY)
        }
        (DurableClosureAccountability, AccountabilityWatch) => {
            Some(&ANNOTATE_CLOSURE_ACCOUNTABILITY)
        }
        (
            ServiceReview | RerouteMitigationReview | NonServiceStagingReview,
            AccountabilityWatch,
        )
        | (
            ServiceAccountability
            | UnresolvedAccountability
            | NonServiceAccountability
            | DurableClosureAccountability,
            ReviewWatch,
        ) => None,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ActTwoCivicDocketOperationId {
    AdmitAllocatedReview,
    RecordAccountabilityDocket,
}

impl ActTwoCivicDocketOperationId {
    pub const ALL: [Self; 2] = [Self::AdmitAllocatedReview, Self::RecordAccountabilityDocket];

    pub const fn key(self) -> &'static str {
        match self {
            Self::AdmitAllocatedReview => "operation.registry-admit-allocated-review",
            Self::RecordAccountabilityDocket => "operation.registry-record-accountability-docket",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        match key.to_ascii_lowercase().as_str() {
            "admit" | "review" | "admit-review" | "operation.registry-admit-allocated-review" => {
                Some(Self::AdmitAllocatedReview)
            }
            "record"
            | "accountability"
            | "docket"
            | "record-docket"
            | "operation.registry-record-accountability-docket" => {
                Some(Self::RecordAccountabilityDocket)
            }
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ActTwoCivicDocketArtifactId {
    ServiceReviewDocketAdmission,
    ServiceQueueAccountabilityDocket,
    RerouteMitigationReviewDocketAdmission,
    UnresolvedAccountabilityDocket,
    NonServiceStagingReviewDocketAdmission,
    NonServiceAccountabilityDocket,
    DurableClosureAccountabilityDocket,
}

impl ActTwoCivicDocketArtifactId {
    pub const fn key(self) -> &'static str {
        match self {
            Self::ServiceReviewDocketAdmission => {
                "artifact.registry-service-review-docket-admission"
            }
            Self::ServiceQueueAccountabilityDocket => {
                "artifact.registry-service-queue-accountability-docket"
            }
            Self::RerouteMitigationReviewDocketAdmission => {
                "artifact.registry-reroute-mitigation-review-docket-admission"
            }
            Self::UnresolvedAccountabilityDocket => {
                "artifact.registry-unresolved-accountability-docket"
            }
            Self::NonServiceStagingReviewDocketAdmission => {
                "artifact.registry-nonservice-staging-review-docket-admission"
            }
            Self::NonServiceAccountabilityDocket => {
                "artifact.registry-nonservice-accountability-docket"
            }
            Self::DurableClosureAccountabilityDocket => {
                "artifact.registry-durable-closure-accountability-docket"
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ActTwoCivicDocketDecisionDef {
    pub operation: ActTwoCivicDocketOperationId,
    pub source_public_artifact: ActTwoPublicResourceArtifactId,
    pub local_artifact: ActTwoCivicDocketArtifactId,
    pub review_admitted: bool,
    pub accountability_recorded: bool,
    pub review_bench_trust_delta: i16,
    pub adds_service_fulfillment: bool,
    pub creates_labor_duty: bool,
    pub creates_provider_entitlement: bool,
    pub reactivates_service: bool,
    pub consequence: &'static str,
}

pub const ACT_TWO_CIVIC_DOCKET_CASE_ID: &str = "case.relay-17-registry-civic-docket";
pub const ACT_TWO_CIVIC_DOCKET_CASE: &str = "Mira Voss receives Mara Keene's exact Breakwater public-resource operation, local artifact, allocation-completed flag, and public-accountability observation as already-settled civic evidence. A paid Breakwater allocation may be admitted to exactly one bounded Registry review docket without spending another Review Bench capacity point. A queue observation may only be recorded as accountability evidence. Neither path can create service, labor, provider entitlement, emergency authority, or a new decision about the earlier institutional design.";

const DOCKET_SERVICE_ADMISSION: ActTwoCivicDocketDecisionDef = ActTwoCivicDocketDecisionDef {
    operation: ActTwoCivicDocketOperationId::AdmitAllocatedReview,
    source_public_artifact: ActTwoPublicResourceArtifactId::ServiceReliefReviewAllocation,
    local_artifact: ActTwoCivicDocketArtifactId::ServiceReviewDocketAdmission,
    review_admitted: true,
    accountability_recorded: true,
    review_bench_trust_delta: 75,
    adds_service_fulfillment: false,
    creates_labor_duty: false,
    creates_provider_entitlement: false,
    reactivates_service: false,
    consequence: "Mira admits the already-funded Breakwater service-relief review slot to one bounded Registry docket. Admission executes that existing allocation; it neither spends another Review Bench point nor creates another service request.",
};

const DOCKET_SERVICE_QUEUE: ActTwoCivicDocketDecisionDef = ActTwoCivicDocketDecisionDef {
    operation: ActTwoCivicDocketOperationId::RecordAccountabilityDocket,
    source_public_artifact: ActTwoPublicResourceArtifactId::ServiceQueueObservation,
    local_artifact: ActTwoCivicDocketArtifactId::ServiceQueueAccountabilityDocket,
    review_admitted: false,
    accountability_recorded: true,
    review_bench_trust_delta: 25,
    adds_service_fulfillment: false,
    creates_labor_duty: false,
    creates_provider_entitlement: false,
    reactivates_service: false,
    consequence: "Mira enters the Breakwater service-load observation on the public accountability docket without admitting a funded review or creating service entitlement.",
};

const DOCKET_REROUTE_ADMISSION: ActTwoCivicDocketDecisionDef = ActTwoCivicDocketDecisionDef {
    operation: ActTwoCivicDocketOperationId::AdmitAllocatedReview,
    source_public_artifact: ActTwoPublicResourceArtifactId::RerouteMitigationReviewAllocation,
    local_artifact: ActTwoCivicDocketArtifactId::RerouteMitigationReviewDocketAdmission,
    review_admitted: true,
    accountability_recorded: true,
    review_bench_trust_delta: 50,
    adds_service_fulfillment: false,
    creates_labor_duty: false,
    creates_provider_entitlement: false,
    reactivates_service: false,
    consequence: "Mira admits the already-funded mitigation review to one Registry docket while preserving the underlying refusal or reroute as non-fulfillment.",
};

const DOCKET_UNRESOLVED_QUEUE: ActTwoCivicDocketDecisionDef = ActTwoCivicDocketDecisionDef {
    operation: ActTwoCivicDocketOperationId::RecordAccountabilityDocket,
    source_public_artifact: ActTwoPublicResourceArtifactId::UnresolvedQueueObservation,
    local_artifact: ActTwoCivicDocketArtifactId::UnresolvedAccountabilityDocket,
    review_admitted: false,
    accountability_recorded: true,
    review_bench_trust_delta: 25,
    adds_service_fulfillment: false,
    creates_labor_duty: false,
    creates_provider_entitlement: false,
    reactivates_service: false,
    consequence: "Mira records unresolved public-load pressure as accountability evidence only. The prior refusal or reroute stays unresolved and receives no fulfillment credit.",
};

const DOCKET_NONSERVICE_ADMISSION: ActTwoCivicDocketDecisionDef = ActTwoCivicDocketDecisionDef {
    operation: ActTwoCivicDocketOperationId::AdmitAllocatedReview,
    source_public_artifact: ActTwoPublicResourceArtifactId::NonServiceStagingReviewAllocation,
    local_artifact: ActTwoCivicDocketArtifactId::NonServiceStagingReviewDocketAdmission,
    review_admitted: true,
    accountability_recorded: true,
    review_bench_trust_delta: 50,
    adds_service_fulfillment: false,
    creates_labor_duty: false,
    creates_provider_entitlement: false,
    reactivates_service: false,
    consequence: "Mira admits the already-funded staging review to one bounded docket. Recovery, portability, export, and record transfer remain non-service work and cannot reopen a provider lane.",
};

const DOCKET_NONSERVICE_QUEUE: ActTwoCivicDocketDecisionDef = ActTwoCivicDocketDecisionDef {
    operation: ActTwoCivicDocketOperationId::RecordAccountabilityDocket,
    source_public_artifact: ActTwoPublicResourceArtifactId::NonServiceQueueObservation,
    local_artifact: ActTwoCivicDocketArtifactId::NonServiceAccountabilityDocket,
    review_admitted: false,
    accountability_recorded: true,
    review_bench_trust_delta: 25,
    adds_service_fulfillment: false,
    creates_labor_duty: false,
    creates_provider_entitlement: false,
    reactivates_service: false,
    consequence: "Mira records the non-service staging burden on the accountability docket without converting it into funded service, labor, or provider re-entry.",
};

const DOCKET_CLOSURE_QUEUE: ActTwoCivicDocketDecisionDef = ActTwoCivicDocketDecisionDef {
    operation: ActTwoCivicDocketOperationId::RecordAccountabilityDocket,
    source_public_artifact: ActTwoPublicResourceArtifactId::DurableClosureQueueObservation,
    local_artifact: ActTwoCivicDocketArtifactId::DurableClosureAccountabilityDocket,
    review_admitted: false,
    accountability_recorded: true,
    review_bench_trust_delta: 50,
    adds_service_fulfillment: false,
    creates_labor_duty: false,
    creates_provider_entitlement: false,
    reactivates_service: false,
    consequence: "Mira records durable closure's residual public accountability on the Registry docket. Closure remains inactive and the docket is not re-entry, service, labor, or emergency authority.",
};

pub fn act_two_civic_docket_decision(
    public_artifact: ActTwoPublicResourceArtifactId,
    operation: ActTwoCivicDocketOperationId,
) -> Option<&'static ActTwoCivicDocketDecisionDef> {
    use ActTwoCivicDocketOperationId::{AdmitAllocatedReview, RecordAccountabilityDocket};
    use ActTwoPublicResourceArtifactId::*;

    match (public_artifact, operation) {
        (ServiceReliefReviewAllocation, AdmitAllocatedReview) => Some(&DOCKET_SERVICE_ADMISSION),
        (ServiceQueueObservation, RecordAccountabilityDocket) => Some(&DOCKET_SERVICE_QUEUE),
        (RerouteMitigationReviewAllocation, AdmitAllocatedReview) => {
            Some(&DOCKET_REROUTE_ADMISSION)
        }
        (UnresolvedQueueObservation, RecordAccountabilityDocket) => Some(&DOCKET_UNRESOLVED_QUEUE),
        (NonServiceStagingReviewAllocation, AdmitAllocatedReview) => {
            Some(&DOCKET_NONSERVICE_ADMISSION)
        }
        (NonServiceQueueObservation, RecordAccountabilityDocket) => Some(&DOCKET_NONSERVICE_QUEUE),
        (DurableClosureQueueObservation, RecordAccountabilityDocket) => Some(&DOCKET_CLOSURE_QUEUE),
        (
            ServiceReliefReviewAllocation
            | RerouteMitigationReviewAllocation
            | NonServiceStagingReviewAllocation,
            RecordAccountabilityDocket,
        )
        | (
            ServiceQueueObservation
            | UnresolvedQueueObservation
            | NonServiceQueueObservation
            | DurableClosureQueueObservation,
            AdmitAllocatedReview,
        ) => None,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ActTwoHearingRemedyId {
    ReviewedContinuity,
    RecoveryAndClose,
}

impl ActTwoHearingRemedyId {
    pub const ALL: [Self; 2] = [Self::ReviewedContinuity, Self::RecoveryAndClose];

    pub const fn key(self) -> &'static str {
        match self {
            Self::ReviewedContinuity => "remedy.reviewed-continuity",
            Self::RecoveryAndClose => "remedy.recovery-and-close",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        match key.to_ascii_lowercase().as_str() {
            "reviewed" | "continuity" | "reviewed-continuity" | "remedy.reviewed-continuity" => {
                Some(Self::ReviewedContinuity)
            }
            "recovery"
            | "close"
            | "recovery-close"
            | "recovery-and-close"
            | "remedy.recovery-and-close" => Some(Self::RecoveryAndClose),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ActTwoAftermathServiceId {
    ReviewedContinuity,
    PausedWithRecovery,
    AuthorizedReciprocalService,
    ReenteredFreshTerms,
    ClosedWithRecovery,
    DurableClosure,
}

impl ActTwoAftermathServiceId {
    pub const ALL: [Self; 6] = [
        Self::ReviewedContinuity,
        Self::PausedWithRecovery,
        Self::AuthorizedReciprocalService,
        Self::ReenteredFreshTerms,
        Self::ClosedWithRecovery,
        Self::DurableClosure,
    ];

    pub const fn key(self) -> &'static str {
        match self {
            Self::ReviewedContinuity => "service.reviewed-continuity",
            Self::PausedWithRecovery => "service.paused-with-recovery",
            Self::AuthorizedReciprocalService => "service.authorized-reciprocal",
            Self::ReenteredFreshTerms => "service.reentered-fresh-terms",
            Self::ClosedWithRecovery => "service.closed-with-recovery",
            Self::DurableClosure => "service.durable-closure",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ActTwoRecoveryStateId {
    OrdinaryReviewComplete,
    FreshTermsVerified,
    ReentryComplete,
    RecoveryWindowOpen,
    DurableClosure,
}

impl ActTwoRecoveryStateId {
    pub const fn key(self) -> &'static str {
        match self {
            Self::OrdinaryReviewComplete => "recovery.ordinary-review-complete",
            Self::FreshTermsVerified => "recovery.fresh-terms-verified",
            Self::ReentryComplete => "recovery.reentry-complete",
            Self::RecoveryWindowOpen => "recovery.window-open",
            Self::DurableClosure => "recovery.durable-closure",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ActTwoImplementationOperationId {
    FulfillService,
    RecoverOrExport,
}

impl ActTwoImplementationOperationId {
    pub const ALL: [Self; 2] = [Self::FulfillService, Self::RecoverOrExport];

    pub const fn key(self) -> &'static str {
        match self {
            Self::FulfillService => "operation.fulfill-service",
            Self::RecoverOrExport => "operation.recover-export",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        match key.to_ascii_lowercase().as_str() {
            "fulfill" | "service" | "use" | "fulfill-service" | "operation.fulfill-service" => {
                Some(Self::FulfillService)
            }
            "recover" | "recovery" | "export" | "recover-export" | "operation.recover-export" => {
                Some(Self::RecoverOrExport)
            }
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ActTwoImplementationArtifactId {
    OrdinaryServiceUseReceipt,
    RecoveryReentryFiling,
    ReciprocalServiceUseReceipt,
    PortableExitRecord,
    FreshTermsServiceUseReceipt,
    ClosureRecoveryExport,
    DurableClosureRecord,
}

impl ActTwoImplementationArtifactId {
    pub const fn key(self) -> &'static str {
        match self {
            Self::OrdinaryServiceUseReceipt => "artifact.relay-17-service-use-receipt",
            Self::RecoveryReentryFiling => "artifact.relay-17-reentry-filing",
            Self::ReciprocalServiceUseReceipt => "artifact.relay-17-reciprocal-use-receipt",
            Self::PortableExitRecord => "artifact.relay-17-portable-exit-record",
            Self::FreshTermsServiceUseReceipt => "artifact.relay-17-fresh-terms-use-receipt",
            Self::ClosureRecoveryExport => "artifact.relay-17-recovery-export",
            Self::DurableClosureRecord => "artifact.relay-17-final-closure-record",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ActTwoImplementationDecisionDef {
    pub aftermath_service_state: ActTwoAftermathServiceId,
    pub required_recovery_state: ActTwoRecoveryStateId,
    pub operation: ActTwoImplementationOperationId,
    pub location: LocationRef,
    pub route_label: &'static str,
    pub artifact: ActTwoImplementationArtifactId,
    pub appeal_scope_cost: u8,
    pub institutional_capacity_cost: u8,
    pub primary_trust_delta: i16,
    pub institutional_trust_delta: i16,
    pub consequence: &'static str,
}

pub const ACT_TWO_IMPLEMENTATION_DAY_CASE_ID: &str = "case.relay-17-implementation-day";
pub const ACT_TWO_IMPLEMENTATION_DAY_CASE: &str = "Relay-17 reaches implementation day. The player must make the Breakwater aftermath work in ordinary material conditions: use service under the authority that actually survived, file the promised recovery path, exercise reciprocal refusal, export closure records, or prove durable closure without silently reviving old entitlement.";

pub const ACT_TWO_IMPLEMENTATION_DECISIONS: [ActTwoImplementationDecisionDef; 7] = [
    ActTwoImplementationDecisionDef {
        aftermath_service_state: ActTwoAftermathServiceId::ReviewedContinuity,
        required_recovery_state: ActTwoRecoveryStateId::OrdinaryReviewComplete,
        operation: ActTwoImplementationOperationId::FulfillService,
        location: LocationRef::HarborStudyCell,
        route_label: "Harbor Study Cell",
        artifact: ActTwoImplementationArtifactId::OrdinaryServiceUseReceipt,
        appeal_scope_cost: 0,
        institutional_capacity_cost: 1,
        primary_trust_delta: 75,
        institutional_trust_delta: 50,
        consequence: "Imani runs one ordinary Relay-17 service request under the completed merits review. One remaining Review Bench implementation-capacity unit is consumed; the request produces a participant-facing service-use receipt and no emergency fallback exists to synthesize.",
    },
    ActTwoImplementationDecisionDef {
        aftermath_service_state: ActTwoAftermathServiceId::PausedWithRecovery,
        required_recovery_state: ActTwoRecoveryStateId::RecoveryWindowOpen,
        operation: ActTwoImplementationOperationId::RecoverOrExport,
        location: LocationRef::ActOne(ActOneSiteId::RegistryAnnex),
        route_label: "Registry Annex",
        artifact: ActTwoImplementationArtifactId::RecoveryReentryFiling,
        appeal_scope_cost: 1,
        institutional_capacity_cost: 0,
        primary_trust_delta: 50,
        institutional_trust_delta: 75,
        consequence: "Mira converts the open recovery window into one concrete Relay-17 re-entry filing with a portable handoff record. The remaining ordinary appeal scope is consumed by the filing; service stays paused because this operation opens the route rather than pretending re-entry already occurred.",
    },
    ActTwoImplementationDecisionDef {
        aftermath_service_state: ActTwoAftermathServiceId::AuthorizedReciprocalService,
        required_recovery_state: ActTwoRecoveryStateId::FreshTermsVerified,
        operation: ActTwoImplementationOperationId::FulfillService,
        location: LocationRef::HarborStudyCell,
        route_label: "Harbor Study Cell",
        artifact: ActTwoImplementationArtifactId::ReciprocalServiceUseReceipt,
        appeal_scope_cost: 0,
        institutional_capacity_cost: 1,
        primary_trust_delta: 75,
        institutional_trust_delta: 75,
        consequence: "Imani submits one ordinary Relay-17 service request under the independently authorized incoming-provider terms. One Meshwright implementation-capacity unit is consumed and a reciprocal service-use receipt records the provider that actually fulfilled it; emergency authority remains nonexistent.",
    },
    ActTwoImplementationDecisionDef {
        aftermath_service_state: ActTwoAftermathServiceId::AuthorizedReciprocalService,
        required_recovery_state: ActTwoRecoveryStateId::FreshTermsVerified,
        operation: ActTwoImplementationOperationId::RecoverOrExport,
        location: LocationRef::ActOne(ActOneSiteId::RegistryAnnex),
        route_label: "Registry Annex",
        artifact: ActTwoImplementationArtifactId::PortableExitRecord,
        appeal_scope_cost: 0,
        institutional_capacity_cost: 1,
        primary_trust_delta: 100,
        institutional_trust_delta: 50,
        consequence: "Relay-17 exercises the reciprocal terms as genuinely rejectable instead of compulsory continuity. Mira records a portable exit/export against the already-authenticated provenance; one Meshwright implementation-capacity unit is consumed and no emergency entitlement is manufactured.",
    },
    ActTwoImplementationDecisionDef {
        aftermath_service_state: ActTwoAftermathServiceId::ReenteredFreshTerms,
        required_recovery_state: ActTwoRecoveryStateId::ReentryComplete,
        operation: ActTwoImplementationOperationId::FulfillService,
        location: LocationRef::HarborStudyCell,
        route_label: "Harbor Study Cell",
        artifact: ActTwoImplementationArtifactId::FreshTermsServiceUseReceipt,
        appeal_scope_cost: 0,
        institutional_capacity_cost: 1,
        primary_trust_delta: 75,
        institutional_trust_delta: 100,
        consequence: "Imani performs the first ordinary service request after Relay-17's bounded re-entry. One Meshwright implementation-capacity unit is consumed and the resulting receipt names the fresh terms as the authority; no old entitlement is silently inherited.",
    },
    ActTwoImplementationDecisionDef {
        aftermath_service_state: ActTwoAftermathServiceId::ClosedWithRecovery,
        required_recovery_state: ActTwoRecoveryStateId::RecoveryWindowOpen,
        operation: ActTwoImplementationOperationId::RecoverOrExport,
        location: LocationRef::ActOne(ActOneSiteId::RegistryAnnex),
        route_label: "Registry Annex",
        artifact: ActTwoImplementationArtifactId::ClosureRecoveryExport,
        appeal_scope_cost: 1,
        institutional_capacity_cost: 0,
        primary_trust_delta: 50,
        institutional_trust_delta: 75,
        consequence: "Mira exercises the bounded recovery window by exporting Relay-17's authoritative closure dossier and portable provenance. The remaining appeal/recovery scope is consumed by that export; the closed service stays closed rather than masquerading as continuity.",
    },
    ActTwoImplementationDecisionDef {
        aftermath_service_state: ActTwoAftermathServiceId::DurableClosure,
        required_recovery_state: ActTwoRecoveryStateId::DurableClosure,
        operation: ActTwoImplementationOperationId::RecoverOrExport,
        location: LocationRef::ActOne(ActOneSiteId::RegistryAnnex),
        route_label: "Registry Annex",
        artifact: ActTwoImplementationArtifactId::DurableClosureRecord,
        appeal_scope_cost: 0,
        institutional_capacity_cost: 0,
        primary_trust_delta: 75,
        institutional_trust_delta: 75,
        consequence: "Mira produces Relay-17's promised final record and portable provenance export. The operation proves durable closure by leaving service inactive, carrying no hidden provider dependency, and creating no automatic reactivation path.",
    },
];

pub fn act_two_implementation_decision(
    aftermath_service_state: ActTwoAftermathServiceId,
    operation: ActTwoImplementationOperationId,
) -> Option<&'static ActTwoImplementationDecisionDef> {
    ACT_TWO_IMPLEMENTATION_DECISIONS.iter().find(|definition| {
        definition.aftermath_service_state == aftermath_service_state
            && definition.operation == operation
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ActTwoCounterpartyResponseId {
    RelyWithinScope,
    DeclineNewService,
}

impl ActTwoCounterpartyResponseId {
    pub const ALL: [Self; 2] = [Self::RelyWithinScope, Self::DeclineNewService];

    pub const fn key(self) -> &'static str {
        match self {
            Self::RelyWithinScope => "response.rely-within-scope",
            Self::DeclineNewService => "response.decline-new-service",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        match key.to_ascii_lowercase().as_str() {
            "rely" | "accept" | "honor" | "rely-within-scope" | "response.rely-within-scope" => {
                Some(Self::RelyWithinScope)
            }
            "decline" | "refuse" | "decline-new-service" | "response.decline-new-service" => {
                Some(Self::DeclineNewService)
            }
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ActTwoCounterpartyArtifactId {
    OrdinaryServiceHandoff,
    OrdinaryServiceRefusalRecord,
    RecoveryFilingAcknowledgment,
    ReciprocalServiceHandoff,
    ReciprocalServiceRefusalRecord,
    PortableExitAcknowledgment,
    FreshTermsServiceHandoff,
    FreshTermsServiceRefusalRecord,
    RecoveryExportAcknowledgment,
    ClosureAcknowledgment,
}

impl ActTwoCounterpartyArtifactId {
    pub const fn key(self) -> &'static str {
        match self {
            Self::OrdinaryServiceHandoff => "artifact.charter-freehouse-relay-17-service-handoff",
            Self::OrdinaryServiceRefusalRecord => {
                "artifact.charter-freehouse-relay-17-service-refusal"
            }
            Self::RecoveryFilingAcknowledgment => "artifact.charter-freehouse-relay-17-reentry-ack",
            Self::ReciprocalServiceHandoff => {
                "artifact.charter-freehouse-relay-17-reciprocal-handoff"
            }
            Self::ReciprocalServiceRefusalRecord => {
                "artifact.charter-freehouse-relay-17-reciprocal-refusal"
            }
            Self::PortableExitAcknowledgment => {
                "artifact.charter-freehouse-relay-17-portable-exit-ack"
            }
            Self::FreshTermsServiceHandoff => {
                "artifact.charter-freehouse-relay-17-fresh-terms-handoff"
            }
            Self::FreshTermsServiceRefusalRecord => {
                "artifact.charter-freehouse-relay-17-fresh-terms-refusal"
            }
            Self::RecoveryExportAcknowledgment => {
                "artifact.charter-freehouse-relay-17-recovery-export-ack"
            }
            Self::ClosureAcknowledgment => "artifact.charter-freehouse-relay-17-closure-ack",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ActTwoCounterpartyDecisionDef {
    pub implementation_artifact: ActTwoImplementationArtifactId,
    pub response: ActTwoCounterpartyResponseId,
    pub acknowledgment_artifact: ActTwoCounterpartyArtifactId,
    pub counterparty_capacity_cost: u8,
    pub charter_trust_delta: i16,
    pub refusal_or_exit_observed: bool,
    pub activates_downstream_service: bool,
    pub consequence: &'static str,
}

pub const ACT_TWO_COUNTERPARTY_RELIANCE_CASE_ID: &str = "case.relay-17-charter-freehouse-reliance";
pub const ACT_TWO_COUNTERPARTY_RELIANCE_CASE: &str = "Sable Quine receives Relay-17's exact implementation-day artifact as an independent ordinary counterparty. Charter Freehouse must decide what that artifact actually supports in one bounded transaction: rely on it only for the service, filing, portability, recovery, or closure scope it proves, or exercise an independently available refusal without turning provenance into universal entitlement.";

pub const ACT_TWO_COUNTERPARTY_DECISIONS: [ActTwoCounterpartyDecisionDef; 10] = [
    ActTwoCounterpartyDecisionDef {
        implementation_artifact: ActTwoImplementationArtifactId::OrdinaryServiceUseReceipt,
        response: ActTwoCounterpartyResponseId::RelyWithinScope,
        acknowledgment_artifact: ActTwoCounterpartyArtifactId::OrdinaryServiceHandoff,
        counterparty_capacity_cost: 1,
        charter_trust_delta: 75,
        refusal_or_exit_observed: false,
        activates_downstream_service: true,
        consequence: "Sable accepts the ordinary service-use receipt as evidence that one reviewed Relay-17 use actually occurred and spends the Freehouse's single downstream-reliance slot on one bounded handoff. The receipt does not become a universal entitlement against other providers or future transactions.",
    },
    ActTwoCounterpartyDecisionDef {
        implementation_artifact: ActTwoImplementationArtifactId::OrdinaryServiceUseReceipt,
        response: ActTwoCounterpartyResponseId::DeclineNewService,
        acknowledgment_artifact: ActTwoCounterpartyArtifactId::OrdinaryServiceRefusalRecord,
        counterparty_capacity_cost: 0,
        charter_trust_delta: 50,
        refusal_or_exit_observed: true,
        activates_downstream_service: false,
        consequence: "Sable records that an authentic ordinary service-use receipt proves the prior use but does not compel Charter Freehouse to offer a new service. The independent refusal remains visible instead of being overwritten by provenance.",
    },
    ActTwoCounterpartyDecisionDef {
        implementation_artifact: ActTwoImplementationArtifactId::RecoveryReentryFiling,
        response: ActTwoCounterpartyResponseId::RelyWithinScope,
        acknowledgment_artifact: ActTwoCounterpartyArtifactId::RecoveryFilingAcknowledgment,
        counterparty_capacity_cost: 1,
        charter_trust_delta: 75,
        refusal_or_exit_observed: false,
        activates_downstream_service: false,
        consequence: "Sable accepts the re-entry filing only as a bounded recovery filing and spends one downstream-reliance slot to register its portable handoff. Relay-17 remains paused; the filing is not treated as proof that service has already resumed.",
    },
    ActTwoCounterpartyDecisionDef {
        implementation_artifact: ActTwoImplementationArtifactId::ReciprocalServiceUseReceipt,
        response: ActTwoCounterpartyResponseId::RelyWithinScope,
        acknowledgment_artifact: ActTwoCounterpartyArtifactId::ReciprocalServiceHandoff,
        counterparty_capacity_cost: 1,
        charter_trust_delta: 100,
        refusal_or_exit_observed: false,
        activates_downstream_service: true,
        consequence: "Sable relies on the reciprocal service-use receipt for one downstream handoff under the independently authorized incoming-provider terms. The fresh provider remains identifiable and no emergency authority travels with the receipt.",
    },
    ActTwoCounterpartyDecisionDef {
        implementation_artifact: ActTwoImplementationArtifactId::ReciprocalServiceUseReceipt,
        response: ActTwoCounterpartyResponseId::DeclineNewService,
        acknowledgment_artifact: ActTwoCounterpartyArtifactId::ReciprocalServiceRefusalRecord,
        counterparty_capacity_cost: 0,
        charter_trust_delta: 75,
        refusal_or_exit_observed: true,
        activates_downstream_service: false,
        consequence: "Sable exercises the independent provider's refusal despite the valid reciprocal-use receipt. The prior provider's fulfillment stays proven while Charter Freehouse's refusal stays separately observable and creates no emergency entitlement.",
    },
    ActTwoCounterpartyDecisionDef {
        implementation_artifact: ActTwoImplementationArtifactId::PortableExitRecord,
        response: ActTwoCounterpartyResponseId::RelyWithinScope,
        acknowledgment_artifact: ActTwoCounterpartyArtifactId::PortableExitAcknowledgment,
        counterparty_capacity_cost: 1,
        charter_trust_delta: 100,
        refusal_or_exit_observed: true,
        activates_downstream_service: false,
        consequence: "Sable accepts the portable-exit record as evidence that Relay-17 actually exercised refusal and can carry its records elsewhere. One reliance slot is spent on the handoff, but no replacement service or emergency authority is implied.",
    },
    ActTwoCounterpartyDecisionDef {
        implementation_artifact: ActTwoImplementationArtifactId::FreshTermsServiceUseReceipt,
        response: ActTwoCounterpartyResponseId::RelyWithinScope,
        acknowledgment_artifact: ActTwoCounterpartyArtifactId::FreshTermsServiceHandoff,
        counterparty_capacity_cost: 1,
        charter_trust_delta: 100,
        refusal_or_exit_observed: false,
        activates_downstream_service: true,
        consequence: "Sable performs one downstream handoff only under the fresh terms named by Relay-17's first post-re-entry service receipt. The old entitlement is not revived or substituted for the terms that actually authorized the use.",
    },
    ActTwoCounterpartyDecisionDef {
        implementation_artifact: ActTwoImplementationArtifactId::FreshTermsServiceUseReceipt,
        response: ActTwoCounterpartyResponseId::DeclineNewService,
        acknowledgment_artifact: ActTwoCounterpartyArtifactId::FreshTermsServiceRefusalRecord,
        counterparty_capacity_cost: 0,
        charter_trust_delta: 75,
        refusal_or_exit_observed: true,
        activates_downstream_service: false,
        consequence: "Sable records a fresh independent refusal. Relay-17's new terms remain authoritative for the service that occurred, but neither those terms nor the receipt conscript Charter Freehouse into a new provider relationship.",
    },
    ActTwoCounterpartyDecisionDef {
        implementation_artifact: ActTwoImplementationArtifactId::ClosureRecoveryExport,
        response: ActTwoCounterpartyResponseId::RelyWithinScope,
        acknowledgment_artifact: ActTwoCounterpartyArtifactId::RecoveryExportAcknowledgment,
        counterparty_capacity_cost: 1,
        charter_trust_delta: 75,
        refusal_or_exit_observed: true,
        activates_downstream_service: false,
        consequence: "Sable imports the bounded recovery export into one portable downstream record and spends the Freehouse reliance slot. The closed Relay-17 service stays closed; survivable records are not an activation token.",
    },
    ActTwoCounterpartyDecisionDef {
        implementation_artifact: ActTwoImplementationArtifactId::DurableClosureRecord,
        response: ActTwoCounterpartyResponseId::RelyWithinScope,
        acknowledgment_artifact: ActTwoCounterpartyArtifactId::ClosureAcknowledgment,
        counterparty_capacity_cost: 1,
        charter_trust_delta: 100,
        refusal_or_exit_observed: true,
        activates_downstream_service: false,
        consequence: "Sable accepts the final closure record as closure evidence, spends one reliance slot on a portable final acknowledgment, and leaves Relay-17 inactive. A durable closure record is never interpreted as a service-activation token.",
    },
];

pub fn act_two_counterparty_decision(
    implementation_artifact: ActTwoImplementationArtifactId,
    response: ActTwoCounterpartyResponseId,
) -> Option<&'static ActTwoCounterpartyDecisionDef> {
    ACT_TWO_COUNTERPARTY_DECISIONS.iter().find(|definition| {
        definition.implementation_artifact == implementation_artifact
            && definition.response == response
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ActTwoDownstreamOperationId {
    CoordinateHandoff,
    RerouteOrRecord,
}

impl ActTwoDownstreamOperationId {
    pub const ALL: [Self; 2] = [Self::CoordinateHandoff, Self::RerouteOrRecord];

    pub const fn key(self) -> &'static str {
        match self {
            Self::CoordinateHandoff => "operation.harbor-coordinate-handoff",
            Self::RerouteOrRecord => "operation.harbor-reroute-or-record",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        match key.to_ascii_lowercase().as_str() {
            "coordinate"
            | "settle"
            | "handoff"
            | "coordinate-handoff"
            | "operation.harbor-coordinate-handoff" => Some(Self::CoordinateHandoff),
            "reroute"
            | "record"
            | "nonfulfill"
            | "reroute-or-record"
            | "operation.harbor-reroute-or-record" => Some(Self::RerouteOrRecord),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ActTwoDownstreamArtifactId {
    OrdinaryServiceSettlement,
    OrdinaryServiceReroute,
    OrdinaryRefusalReroute,
    RecoveryFilingHandoff,
    ReciprocalServiceSettlement,
    ReciprocalServiceReroute,
    ReciprocalRefusalReroute,
    PortableExitHandoff,
    FreshTermsServiceSettlement,
    FreshTermsServiceReroute,
    FreshTermsRefusalReroute,
    RecoveryExportHandoff,
    ClosureRecordHandoff,
}

impl ActTwoDownstreamArtifactId {
    pub const fn key(self) -> &'static str {
        match self {
            Self::OrdinaryServiceSettlement => "artifact.harbor-relay-17-service-settlement",
            Self::OrdinaryServiceReroute => "artifact.harbor-relay-17-service-reroute",
            Self::OrdinaryRefusalReroute => "artifact.harbor-relay-17-refusal-reroute",
            Self::RecoveryFilingHandoff => "artifact.harbor-relay-17-reentry-handoff",
            Self::ReciprocalServiceSettlement => "artifact.harbor-relay-17-reciprocal-settlement",
            Self::ReciprocalServiceReroute => "artifact.harbor-relay-17-reciprocal-reroute",
            Self::ReciprocalRefusalReroute => "artifact.harbor-relay-17-reciprocal-refusal-reroute",
            Self::PortableExitHandoff => "artifact.harbor-relay-17-portable-exit-handoff",
            Self::FreshTermsServiceSettlement => "artifact.harbor-relay-17-fresh-terms-settlement",
            Self::FreshTermsServiceReroute => "artifact.harbor-relay-17-fresh-terms-reroute",
            Self::FreshTermsRefusalReroute => {
                "artifact.harbor-relay-17-fresh-terms-refusal-reroute"
            }
            Self::RecoveryExportHandoff => "artifact.harbor-relay-17-recovery-export-handoff",
            Self::ClosureRecordHandoff => "artifact.harbor-relay-17-closure-handoff",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ActTwoDownstreamDecisionDef {
    pub counterparty_artifact: ActTwoCounterpartyArtifactId,
    pub operation: ActTwoDownstreamOperationId,
    pub local_artifact: ActTwoDownstreamArtifactId,
    pub harbor_capacity_cost: u8,
    pub harbor_trust_delta: i16,
    pub refusal_or_reroute_observed: bool,
    pub activates_scoped_service: bool,
    pub consequence: &'static str,
}

pub const ACT_TWO_DOWNSTREAM_OBLIGATION_CASE_ID: &str =
    "case.relay-17-harbor-downstream-obligation";
pub const ACT_TWO_DOWNSTREAM_OBLIGATION_CASE: &str = "Imani Cross receives the exact Charter Freehouse local acknowledgment or refusal as a downstream coordination input. Harbor Study Cell must either complete the one bounded handoff that the local artifact actually supports or make non-fulfillment/rerouting operationally visible. The Freehouse record remains a separate historical fact: Harbor cannot convert refusal, recovery, portability, or closure evidence into a universal service entitlement.";

pub const ACT_TWO_DOWNSTREAM_DECISIONS: [ActTwoDownstreamDecisionDef; 13] = [
    ActTwoDownstreamDecisionDef {
        counterparty_artifact: ActTwoCounterpartyArtifactId::OrdinaryServiceHandoff,
        operation: ActTwoDownstreamOperationId::CoordinateHandoff,
        local_artifact: ActTwoDownstreamArtifactId::OrdinaryServiceSettlement,
        harbor_capacity_cost: 1,
        harbor_trust_delta: 100,
        refusal_or_reroute_observed: false,
        activates_scoped_service: true,
        consequence: "Imani spends Harbor's one local coordination unit to settle exactly the ordinary service handoff that Charter Freehouse acknowledged. The settlement is one downstream fulfillment, not a standing entitlement to Relay-17 or any other provider.",
    },
    ActTwoDownstreamDecisionDef {
        counterparty_artifact: ActTwoCounterpartyArtifactId::OrdinaryServiceHandoff,
        operation: ActTwoDownstreamOperationId::RerouteOrRecord,
        local_artifact: ActTwoDownstreamArtifactId::OrdinaryServiceReroute,
        harbor_capacity_cost: 1,
        harbor_trust_delta: 50,
        refusal_or_reroute_observed: true,
        activates_scoped_service: false,
        consequence: "Imani preserves the valid Freehouse handoff but spends Harbor's local coordination unit to reroute this downstream need instead of fulfilling it here. The original acknowledgment remains true and no extra service entitlement is created.",
    },
    ActTwoDownstreamDecisionDef {
        counterparty_artifact: ActTwoCounterpartyArtifactId::OrdinaryServiceRefusalRecord,
        operation: ActTwoDownstreamOperationId::RerouteOrRecord,
        local_artifact: ActTwoDownstreamArtifactId::OrdinaryRefusalReroute,
        harbor_capacity_cost: 1,
        harbor_trust_delta: 75,
        refusal_or_reroute_observed: true,
        activates_scoped_service: false,
        consequence: "Imani records the Freehouse refusal as an operational non-fulfillment and spends Harbor's one local coordination unit on a reroute. The refusal stays visible and cannot be silently converted into a fulfillment claim.",
    },
    ActTwoDownstreamDecisionDef {
        counterparty_artifact: ActTwoCounterpartyArtifactId::RecoveryFilingAcknowledgment,
        operation: ActTwoDownstreamOperationId::CoordinateHandoff,
        local_artifact: ActTwoDownstreamArtifactId::RecoveryFilingHandoff,
        harbor_capacity_cost: 1,
        harbor_trust_delta: 75,
        refusal_or_reroute_observed: false,
        activates_scoped_service: false,
        consequence: "Imani uses Harbor's local coordination unit to hand the acknowledged re-entry filing into the recovery desk path. Relay-17 remains paused; a filing acknowledgment is not proof of resumed service.",
    },
    ActTwoDownstreamDecisionDef {
        counterparty_artifact: ActTwoCounterpartyArtifactId::ReciprocalServiceHandoff,
        operation: ActTwoDownstreamOperationId::CoordinateHandoff,
        local_artifact: ActTwoDownstreamArtifactId::ReciprocalServiceSettlement,
        harbor_capacity_cost: 1,
        harbor_trust_delta: 100,
        refusal_or_reroute_observed: false,
        activates_scoped_service: true,
        consequence: "Imani settles one Harbor handoff under the independently authorized reciprocal-provider terms and spends the local coordination unit. Provider identity and voluntary exit remain intact; no emergency entitlement travels downstream.",
    },
    ActTwoDownstreamDecisionDef {
        counterparty_artifact: ActTwoCounterpartyArtifactId::ReciprocalServiceHandoff,
        operation: ActTwoDownstreamOperationId::RerouteOrRecord,
        local_artifact: ActTwoDownstreamArtifactId::ReciprocalServiceReroute,
        harbor_capacity_cost: 1,
        harbor_trust_delta: 50,
        refusal_or_reroute_observed: true,
        activates_scoped_service: false,
        consequence: "Imani keeps the reciprocal handoff and its independent-provider identity visible but spends Harbor's local unit rerouting the downstream need. No emergency fallback or inherited provider entitlement appears.",
    },
    ActTwoDownstreamDecisionDef {
        counterparty_artifact: ActTwoCounterpartyArtifactId::ReciprocalServiceRefusalRecord,
        operation: ActTwoDownstreamOperationId::RerouteOrRecord,
        local_artifact: ActTwoDownstreamArtifactId::ReciprocalRefusalReroute,
        harbor_capacity_cost: 1,
        harbor_trust_delta: 75,
        refusal_or_reroute_observed: true,
        activates_scoped_service: false,
        consequence: "Imani spends Harbor's local coordination unit on a reroute while preserving Charter Freehouse's independent refusal and the reciprocal provider's identity. The refusal cannot manufacture emergency or replacement-service entitlement.",
    },
    ActTwoDownstreamDecisionDef {
        counterparty_artifact: ActTwoCounterpartyArtifactId::PortableExitAcknowledgment,
        operation: ActTwoDownstreamOperationId::CoordinateHandoff,
        local_artifact: ActTwoDownstreamArtifactId::PortableExitHandoff,
        harbor_capacity_cost: 1,
        harbor_trust_delta: 100,
        refusal_or_reroute_observed: true,
        activates_scoped_service: false,
        consequence: "Imani spends Harbor's local coordination unit making the acknowledged exit record usable for portability. The handoff carries records and refusal history, never an implicit replacement service.",
    },
    ActTwoDownstreamDecisionDef {
        counterparty_artifact: ActTwoCounterpartyArtifactId::FreshTermsServiceHandoff,
        operation: ActTwoDownstreamOperationId::CoordinateHandoff,
        local_artifact: ActTwoDownstreamArtifactId::FreshTermsServiceSettlement,
        harbor_capacity_cost: 1,
        harbor_trust_delta: 100,
        refusal_or_reroute_observed: false,
        activates_scoped_service: true,
        consequence: "Imani settles one downstream Harbor handoff under exactly the fresh terms that authorized the post-re-entry use. The old Relay-17 entitlement is not revived or silently substituted.",
    },
    ActTwoDownstreamDecisionDef {
        counterparty_artifact: ActTwoCounterpartyArtifactId::FreshTermsServiceHandoff,
        operation: ActTwoDownstreamOperationId::RerouteOrRecord,
        local_artifact: ActTwoDownstreamArtifactId::FreshTermsServiceReroute,
        harbor_capacity_cost: 1,
        harbor_trust_delta: 50,
        refusal_or_reroute_observed: true,
        activates_scoped_service: false,
        consequence: "Imani preserves the fresh-terms handoff while rerouting the local obligation with Harbor's one coordination unit. The fresh terms remain authoritative and no old service entitlement reappears.",
    },
    ActTwoDownstreamDecisionDef {
        counterparty_artifact: ActTwoCounterpartyArtifactId::FreshTermsServiceRefusalRecord,
        operation: ActTwoDownstreamOperationId::RerouteOrRecord,
        local_artifact: ActTwoDownstreamArtifactId::FreshTermsRefusalReroute,
        harbor_capacity_cost: 1,
        harbor_trust_delta: 75,
        refusal_or_reroute_observed: true,
        activates_scoped_service: false,
        consequence: "Imani records the fresh-terms Freehouse refusal as non-fulfillment and spends Harbor's local coordination unit on a reroute. The fresh terms still govern the prior use, but the refusal remains independent and binding downstream.",
    },
    ActTwoDownstreamDecisionDef {
        counterparty_artifact: ActTwoCounterpartyArtifactId::RecoveryExportAcknowledgment,
        operation: ActTwoDownstreamOperationId::CoordinateHandoff,
        local_artifact: ActTwoDownstreamArtifactId::RecoveryExportHandoff,
        harbor_capacity_cost: 1,
        harbor_trust_delta: 75,
        refusal_or_reroute_observed: true,
        activates_scoped_service: false,
        consequence: "Imani spends Harbor's coordination unit making the acknowledged recovery export operationally portable. The Relay-17 service stays closed; portable records are not a reactivation token.",
    },
    ActTwoDownstreamDecisionDef {
        counterparty_artifact: ActTwoCounterpartyArtifactId::ClosureAcknowledgment,
        operation: ActTwoDownstreamOperationId::CoordinateHandoff,
        local_artifact: ActTwoDownstreamArtifactId::ClosureRecordHandoff,
        harbor_capacity_cost: 1,
        harbor_trust_delta: 100,
        refusal_or_reroute_observed: true,
        activates_scoped_service: false,
        consequence: "Imani spends Harbor's one coordination unit to archive and hand off the Freehouse closure acknowledgment as durable closure evidence. Relay-17 remains inactive and cannot be revived by the downstream record.",
    },
];

pub fn act_two_downstream_decision(
    counterparty_artifact: ActTwoCounterpartyArtifactId,
    operation: ActTwoDownstreamOperationId,
) -> Option<&'static ActTwoDownstreamDecisionDef> {
    ACT_TWO_DOWNSTREAM_DECISIONS.iter().find(|definition| {
        definition.counterparty_artifact == counterparty_artifact
            && definition.operation == operation
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ActTwoCivicConsequenceOperationId {
    RouteThroughInterop,
    RecordOutcome,
}

impl ActTwoCivicConsequenceOperationId {
    pub const ALL: [Self; 2] = [Self::RouteThroughInterop, Self::RecordOutcome];

    pub const fn key(self) -> &'static str {
        match self {
            Self::RouteThroughInterop => "operation.tidegate-route-interoperable",
            Self::RecordOutcome => "operation.tidegate-record-outcome",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        match key.to_ascii_lowercase().as_str() {
            "route"
            | "interop"
            | "interoperate"
            | "route-interoperable"
            | "operation.tidegate-route-interoperable" => Some(Self::RouteThroughInterop),
            "record" | "observe" | "record-outcome" | "operation.tidegate-record-outcome" => {
                Some(Self::RecordOutcome)
            }
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ActTwoCivicConsequenceArtifactId {
    InteroperableServiceRoute,
    LocalServiceSettlementRecord,
    InteroperableReroute,
    UnresolvedRerouteRecord,
    NonServiceInteropRoute,
    NonServiceLocalRecord,
    DurableClosureRecord,
}

impl ActTwoCivicConsequenceArtifactId {
    pub const fn key(self) -> &'static str {
        match self {
            Self::InteroperableServiceRoute => {
                "artifact.tidegate-relay-17-interoperable-service-route"
            }
            Self::LocalServiceSettlementRecord => {
                "artifact.tidegate-relay-17-local-service-settlement"
            }
            Self::InteroperableReroute => "artifact.tidegate-relay-17-interoperable-reroute",
            Self::UnresolvedRerouteRecord => "artifact.tidegate-relay-17-unresolved-reroute",
            Self::NonServiceInteropRoute => {
                "artifact.tidegate-relay-17-nonservice-interoperability-route"
            }
            Self::NonServiceLocalRecord => "artifact.tidegate-relay-17-nonservice-local-record",
            Self::DurableClosureRecord => "artifact.tidegate-relay-17-durable-closure-record",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ActTwoCivicConsequenceDecisionDef {
    pub operation: ActTwoCivicConsequenceOperationId,
    pub local_artifact: ActTwoCivicConsequenceArtifactId,
    pub meshwright_capacity_cost: u8,
    pub meshwright_trust_delta: i16,
    pub nonfulfillment_or_nonservice_observed: bool,
    pub treats_source_as_fulfilled_service: bool,
    pub consequence: &'static str,
}

pub const ACT_TWO_CIVIC_CONSEQUENCE_CASE_ID: &str = "case.relay-17-tidegate-civic-settlement";
pub const ACT_TWO_CIVIC_CONSEQUENCE_CASE: &str = "Nia Calder receives Harbor's exact local settlement, reroute, refusal, recovery, portability, or closure record at Tidegate. She may spend one remaining Meshwright interoperability capacity point to assign a bounded cross-provider route duty, or preserve the outcome as a local route-maintenance record. The Harbor result remains authoritative history: a reroute stays a reroute, refusal stays refusal, fresh terms stay scoped, reciprocal provider identity stays independent, and recovery/closure records never reactivate service.";

const CIVIC_SERVICE_ROUTE: ActTwoCivicConsequenceDecisionDef = ActTwoCivicConsequenceDecisionDef {
    operation: ActTwoCivicConsequenceOperationId::RouteThroughInterop,
    local_artifact: ActTwoCivicConsequenceArtifactId::InteroperableServiceRoute,
    meshwright_capacity_cost: 1,
    meshwright_trust_delta: 100,
    nonfulfillment_or_nonservice_observed: false,
    treats_source_as_fulfilled_service: true,
    consequence: "Nia spends one Meshwright interoperability capacity point to carry the already-completed Harbor service settlement into one bounded cross-provider route duty. The duty is scoped to this record and cannot become standing entitlement against Relay-17 or any provider.",
};

const CIVIC_SERVICE_RECORD: ActTwoCivicConsequenceDecisionDef = ActTwoCivicConsequenceDecisionDef {
    operation: ActTwoCivicConsequenceOperationId::RecordOutcome,
    local_artifact: ActTwoCivicConsequenceArtifactId::LocalServiceSettlementRecord,
    meshwright_capacity_cost: 0,
    meshwright_trust_delta: 50,
    nonfulfillment_or_nonservice_observed: false,
    treats_source_as_fulfilled_service: true,
    consequence: "Nia records the completed Harbor service settlement as local route-maintenance evidence without spending shared interoperability capacity or creating a new cross-provider entitlement.",
};

const CIVIC_REROUTE_ROUTE: ActTwoCivicConsequenceDecisionDef = ActTwoCivicConsequenceDecisionDef {
    operation: ActTwoCivicConsequenceOperationId::RouteThroughInterop,
    local_artifact: ActTwoCivicConsequenceArtifactId::InteroperableReroute,
    meshwright_capacity_cost: 1,
    meshwright_trust_delta: 100,
    nonfulfillment_or_nonservice_observed: true,
    treats_source_as_fulfilled_service: false,
    consequence: "Nia spends one Meshwright interoperability capacity point to accept Harbor's reroute into a bounded alternate route duty. The original reroute/refusal remains visible and this operation does not claim that Relay-17 or Charter Freehouse fulfilled it.",
};

const CIVIC_REROUTE_RECORD: ActTwoCivicConsequenceDecisionDef = ActTwoCivicConsequenceDecisionDef {
    operation: ActTwoCivicConsequenceOperationId::RecordOutcome,
    local_artifact: ActTwoCivicConsequenceArtifactId::UnresolvedRerouteRecord,
    meshwright_capacity_cost: 0,
    meshwright_trust_delta: 50,
    nonfulfillment_or_nonservice_observed: true,
    treats_source_as_fulfilled_service: false,
    consequence: "Nia records the Harbor reroute/refusal as unresolved route capacity. No provider fulfillment or emergency entitlement is synthesized, and the originating non-fulfillment remains operationally visible.",
};

const CIVIC_NONSERVICE_ROUTE: ActTwoCivicConsequenceDecisionDef = ActTwoCivicConsequenceDecisionDef {
    operation: ActTwoCivicConsequenceOperationId::RouteThroughInterop,
    local_artifact: ActTwoCivicConsequenceArtifactId::NonServiceInteropRoute,
    meshwright_capacity_cost: 1,
    meshwright_trust_delta: 100,
    nonfulfillment_or_nonservice_observed: true,
    treats_source_as_fulfilled_service: false,
    consequence: "Nia spends one Meshwright interoperability capacity point to make the exact recovery, re-entry, portability, or recovery-export record usable across one bounded route. Only the record moves; paused or closed service stays inactive.",
};

const CIVIC_NONSERVICE_RECORD: ActTwoCivicConsequenceDecisionDef = ActTwoCivicConsequenceDecisionDef {
    operation: ActTwoCivicConsequenceOperationId::RecordOutcome,
    local_artifact: ActTwoCivicConsequenceArtifactId::NonServiceLocalRecord,
    meshwright_capacity_cost: 0,
    meshwright_trust_delta: 50,
    nonfulfillment_or_nonservice_observed: true,
    treats_source_as_fulfilled_service: false,
    consequence: "Nia records the exact recovery, re-entry, portability, or recovery-export handoff without spending shared route capacity. The record remains usable evidence but never becomes a service-activation token.",
};

const CIVIC_CLOSURE_RECORD: ActTwoCivicConsequenceDecisionDef = ActTwoCivicConsequenceDecisionDef {
    operation: ActTwoCivicConsequenceOperationId::RecordOutcome,
    local_artifact: ActTwoCivicConsequenceArtifactId::DurableClosureRecord,
    meshwright_capacity_cost: 0,
    meshwright_trust_delta: 75,
    nonfulfillment_or_nonservice_observed: true,
    treats_source_as_fulfilled_service: false,
    consequence: "Nia records Harbor's durable closure handoff as final route-maintenance evidence. A closed route cannot be reopened by spending interoperability capacity, so service remains durably inactive.",
};

pub fn act_two_civic_consequence_decision(
    downstream_artifact: ActTwoDownstreamArtifactId,
    operation: ActTwoCivicConsequenceOperationId,
) -> Option<&'static ActTwoCivicConsequenceDecisionDef> {
    use ActTwoCivicConsequenceOperationId::{RecordOutcome, RouteThroughInterop};
    use ActTwoDownstreamArtifactId::*;

    match (downstream_artifact, operation) {
        (
            OrdinaryServiceSettlement | ReciprocalServiceSettlement | FreshTermsServiceSettlement,
            RouteThroughInterop,
        ) => Some(&CIVIC_SERVICE_ROUTE),
        (
            OrdinaryServiceSettlement | ReciprocalServiceSettlement | FreshTermsServiceSettlement,
            RecordOutcome,
        ) => Some(&CIVIC_SERVICE_RECORD),
        (
            OrdinaryServiceReroute
            | OrdinaryRefusalReroute
            | ReciprocalServiceReroute
            | ReciprocalRefusalReroute
            | FreshTermsServiceReroute
            | FreshTermsRefusalReroute,
            RouteThroughInterop,
        ) => Some(&CIVIC_REROUTE_ROUTE),
        (
            OrdinaryServiceReroute
            | OrdinaryRefusalReroute
            | ReciprocalServiceReroute
            | ReciprocalRefusalReroute
            | FreshTermsServiceReroute
            | FreshTermsRefusalReroute,
            RecordOutcome,
        ) => Some(&CIVIC_REROUTE_RECORD),
        (
            RecoveryFilingHandoff | PortableExitHandoff | RecoveryExportHandoff,
            RouteThroughInterop,
        ) => Some(&CIVIC_NONSERVICE_ROUTE),
        (RecoveryFilingHandoff | PortableExitHandoff | RecoveryExportHandoff, RecordOutcome) => {
            Some(&CIVIC_NONSERVICE_RECORD)
        }
        (ClosureRecordHandoff, RecordOutcome) => Some(&CIVIC_CLOSURE_RECORD),
        (ClosureRecordHandoff, RouteThroughInterop) => None,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ActTwoLaborSettlementOperationId {
    StaffBoundedDuty,
    RecordLoadObservation,
}

impl ActTwoLaborSettlementOperationId {
    pub const ALL: [Self; 2] = [Self::StaffBoundedDuty, Self::RecordLoadObservation];

    pub const fn key(self) -> &'static str {
        match self {
            Self::StaffBoundedDuty => "operation.tidegate-staff-bounded-duty",
            Self::RecordLoadObservation => "operation.tidegate-record-load-observation",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        match key.to_ascii_lowercase().as_str() {
            "staff" | "load" | "duty" | "staff-duty" | "operation.tidegate-staff-bounded-duty" => {
                Some(Self::StaffBoundedDuty)
            }
            "record"
            | "observe"
            | "load-record"
            | "record-load"
            | "operation.tidegate-record-load-observation" => Some(Self::RecordLoadObservation),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ActTwoLaborSettlementArtifactId {
    ServiceShiftDuty,
    ServiceLoadObservation,
    RerouteMitigationDuty,
    UnresolvedLoadObservation,
    NonServiceRecordDuty,
    NonServiceLoadObservation,
    DurableClosureLoadObservation,
}

impl ActTwoLaborSettlementArtifactId {
    pub const fn key(self) -> &'static str {
        match self {
            Self::ServiceShiftDuty => "artifact.tidegate-labor-service-shift-duty",
            Self::ServiceLoadObservation => "artifact.tidegate-labor-service-load-observation",
            Self::RerouteMitigationDuty => "artifact.tidegate-labor-reroute-mitigation-duty",
            Self::UnresolvedLoadObservation => {
                "artifact.tidegate-labor-unresolved-load-observation"
            }
            Self::NonServiceRecordDuty => "artifact.tidegate-labor-nonservice-record-duty",
            Self::NonServiceLoadObservation => {
                "artifact.tidegate-labor-nonservice-load-observation"
            }
            Self::DurableClosureLoadObservation => {
                "artifact.tidegate-labor-durable-closure-load-observation"
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ActTwoLaborSettlementDecisionDef {
    pub operation: ActTwoLaborSettlementOperationId,
    pub local_artifact: ActTwoLaborSettlementArtifactId,
    pub relief_capacity_cost: u8,
    pub harbor_trust_delta: i16,
    pub labor_duty_completed: bool,
    pub unresolved_load_observed: bool,
    pub treats_source_as_fulfilled_service: bool,
    pub consequence: &'static str,
}

pub const ACT_TWO_LABOR_SETTLEMENT_CASE_ID: &str = "case.relay-17-tidegate-shift-settlement";
pub const ACT_TWO_LABOR_SETTLEMENT_CASE: &str = "Tamsin Vale receives Nia's exact Tidegate civic-settlement result as already-decided loading context. She may spend one remaining worker-controlled relief-loading capacity point on one bounded shift duty when that artifact can support labor, or record the local load consequence without spending capacity. She cannot reroute the route again, turn refusal or unresolved routing into fulfillment, reactivate recovery/portability/closure records as service, or create emergency entitlement.";

const LABOR_SERVICE_DUTY: ActTwoLaborSettlementDecisionDef = ActTwoLaborSettlementDecisionDef {
    operation: ActTwoLaborSettlementOperationId::StaffBoundedDuty,
    local_artifact: ActTwoLaborSettlementArtifactId::ServiceShiftDuty,
    relief_capacity_cost: 1,
    harbor_trust_delta: 100,
    labor_duty_completed: true,
    unresolved_load_observed: false,
    treats_source_as_fulfilled_service: true,
    consequence: "Tamsin assigns one bounded night-shift loading duty to the already-completed local service settlement and spends one worker-controlled relief-capacity point. The duty is this shift's material consequence, not a new provider route or standing service entitlement.",
};

const LABOR_SERVICE_RECORD: ActTwoLaborSettlementDecisionDef = ActTwoLaborSettlementDecisionDef {
    operation: ActTwoLaborSettlementOperationId::RecordLoadObservation,
    local_artifact: ActTwoLaborSettlementArtifactId::ServiceLoadObservation,
    relief_capacity_cost: 0,
    harbor_trust_delta: 50,
    labor_duty_completed: false,
    unresolved_load_observed: false,
    treats_source_as_fulfilled_service: true,
    consequence: "Tamsin records the completed service settlement's shift-loading consequence without allocating another worker-controlled capacity point. The service result remains exactly Nia's prior civic artifact.",
};

const LABOR_REROUTE_DUTY: ActTwoLaborSettlementDecisionDef = ActTwoLaborSettlementDecisionDef {
    operation: ActTwoLaborSettlementOperationId::StaffBoundedDuty,
    local_artifact: ActTwoLaborSettlementArtifactId::RerouteMitigationDuty,
    relief_capacity_cost: 1,
    harbor_trust_delta: 75,
    labor_duty_completed: true,
    unresolved_load_observed: true,
    treats_source_as_fulfilled_service: false,
    consequence: "Tamsin spends one relief-loading capacity point on a bounded mitigation duty for the unresolved reroute load. Workers absorb one local handling obligation, but the originating reroute/refusal remains non-fulfillment and no provider is credited with service it did not perform.",
};

const LABOR_REROUTE_RECORD: ActTwoLaborSettlementDecisionDef = ActTwoLaborSettlementDecisionDef {
    operation: ActTwoLaborSettlementOperationId::RecordLoadObservation,
    local_artifact: ActTwoLaborSettlementArtifactId::UnresolvedLoadObservation,
    relief_capacity_cost: 0,
    harbor_trust_delta: 50,
    labor_duty_completed: false,
    unresolved_load_observed: true,
    treats_source_as_fulfilled_service: false,
    consequence: "Tamsin records the unresolved shift load created by Nia's reroute record. No loading capacity is spent, the unresolved burden remains visible, and non-fulfillment is not converted into a service result.",
};

const LABOR_NONSERVICE_DUTY: ActTwoLaborSettlementDecisionDef = ActTwoLaborSettlementDecisionDef {
    operation: ActTwoLaborSettlementOperationId::StaffBoundedDuty,
    local_artifact: ActTwoLaborSettlementArtifactId::NonServiceRecordDuty,
    relief_capacity_cost: 1,
    harbor_trust_delta: 75,
    labor_duty_completed: true,
    unresolved_load_observed: true,
    treats_source_as_fulfilled_service: false,
    consequence: "Tamsin spends one relief-loading capacity point on a bounded record-transfer and staging duty for the interoperable recovery/portability artifact. Workers move records and staging material only; paused or closed service stays inactive.",
};

const LABOR_NONSERVICE_RECORD: ActTwoLaborSettlementDecisionDef = ActTwoLaborSettlementDecisionDef {
    operation: ActTwoLaborSettlementOperationId::RecordLoadObservation,
    local_artifact: ActTwoLaborSettlementArtifactId::NonServiceLoadObservation,
    relief_capacity_cost: 0,
    harbor_trust_delta: 50,
    labor_duty_completed: false,
    unresolved_load_observed: true,
    treats_source_as_fulfilled_service: false,
    consequence: "Tamsin records the labor/staging consequence of the recovery, re-entry, portability, or export record without assigning service work. The artifact remains non-service evidence and cannot reactivate a provider lane.",
};

const LABOR_CLOSURE_RECORD: ActTwoLaborSettlementDecisionDef = ActTwoLaborSettlementDecisionDef {
    operation: ActTwoLaborSettlementOperationId::RecordLoadObservation,
    local_artifact: ActTwoLaborSettlementArtifactId::DurableClosureLoadObservation,
    relief_capacity_cost: 0,
    harbor_trust_delta: 75,
    labor_duty_completed: false,
    unresolved_load_observed: true,
    treats_source_as_fulfilled_service: false,
    consequence: "Tamsin records that the durable closure leaves no service shift to staff. No worker capacity is spent and the closed route remains durably inactive.",
};

pub fn act_two_labor_settlement_decision(
    civic_artifact: ActTwoCivicConsequenceArtifactId,
    operation: ActTwoLaborSettlementOperationId,
) -> Option<&'static ActTwoLaborSettlementDecisionDef> {
    use ActTwoCivicConsequenceArtifactId::*;
    use ActTwoLaborSettlementOperationId::{RecordLoadObservation, StaffBoundedDuty};

    match (civic_artifact, operation) {
        (InteroperableServiceRoute | LocalServiceSettlementRecord, StaffBoundedDuty) => {
            Some(&LABOR_SERVICE_DUTY)
        }
        (InteroperableServiceRoute | LocalServiceSettlementRecord, RecordLoadObservation) => {
            Some(&LABOR_SERVICE_RECORD)
        }
        (InteroperableReroute | UnresolvedRerouteRecord, StaffBoundedDuty) => {
            Some(&LABOR_REROUTE_DUTY)
        }
        (InteroperableReroute | UnresolvedRerouteRecord, RecordLoadObservation) => {
            Some(&LABOR_REROUTE_RECORD)
        }
        (NonServiceInteropRoute, StaffBoundedDuty) => Some(&LABOR_NONSERVICE_DUTY),
        (NonServiceInteropRoute | NonServiceLocalRecord, RecordLoadObservation) => {
            Some(&LABOR_NONSERVICE_RECORD)
        }
        (DurableClosureRecord, RecordLoadObservation) => Some(&LABOR_CLOSURE_RECORD),
        (NonServiceLocalRecord | DurableClosureRecord, StaffBoundedDuty) => None,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ActTwoPublicResourceOperationId {
    AllocateBoundedReview,
    RecordQueueObservation,
}

impl ActTwoPublicResourceOperationId {
    pub const ALL: [Self; 2] = [Self::AllocateBoundedReview, Self::RecordQueueObservation];

    pub const fn key(self) -> &'static str {
        match self {
            Self::AllocateBoundedReview => "operation.breakwater-allocate-bounded-review",
            Self::RecordQueueObservation => "operation.breakwater-record-queue-observation",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        match key.to_ascii_lowercase().as_str() {
            "allocate"
            | "review"
            | "relief"
            | "allocate-review"
            | "operation.breakwater-allocate-bounded-review" => Some(Self::AllocateBoundedReview),
            "record"
            | "observe"
            | "queue"
            | "record-queue"
            | "operation.breakwater-record-queue-observation" => Some(Self::RecordQueueObservation),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ActTwoPublicResourceArtifactId {
    ServiceReliefReviewAllocation,
    ServiceQueueObservation,
    RerouteMitigationReviewAllocation,
    UnresolvedQueueObservation,
    NonServiceStagingReviewAllocation,
    NonServiceQueueObservation,
    DurableClosureQueueObservation,
}

impl ActTwoPublicResourceArtifactId {
    pub const fn key(self) -> &'static str {
        match self {
            Self::ServiceReliefReviewAllocation => {
                "artifact.breakwater-service-relief-review-allocation"
            }
            Self::ServiceQueueObservation => "artifact.breakwater-service-queue-observation",
            Self::RerouteMitigationReviewAllocation => {
                "artifact.breakwater-reroute-mitigation-review-allocation"
            }
            Self::UnresolvedQueueObservation => "artifact.breakwater-unresolved-queue-observation",
            Self::NonServiceStagingReviewAllocation => {
                "artifact.breakwater-nonservice-staging-review-allocation"
            }
            Self::NonServiceQueueObservation => "artifact.breakwater-nonservice-queue-observation",
            Self::DurableClosureQueueObservation => {
                "artifact.breakwater-durable-closure-queue-observation"
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ActTwoPublicResourceDecisionDef {
    pub operation: ActTwoPublicResourceOperationId,
    pub source_labor_artifact: ActTwoLaborSettlementArtifactId,
    pub local_artifact: ActTwoPublicResourceArtifactId,
    pub review_capacity_cost: u8,
    pub review_bench_trust_delta: i16,
    pub allocation_completed: bool,
    pub accountability_observed: bool,
    pub adds_service_fulfillment: bool,
    pub reactivates_service: bool,
    pub consequence: &'static str,
}

pub const ACT_TWO_PUBLIC_RESOURCE_CASE_ID: &str = "case.relay-17-breakwater-public-resource";
pub const ACT_TWO_PUBLIC_RESOURCE_CASE: &str = "Mara Keene receives Tamsin Vale's exact Tidegate labor operation, local labor artifact, completed-duty flag, and unresolved-load observation as already-settled public-load evidence. Breakwater may spend one remaining Review Bench capacity point on one bounded public review allocation only when Phase 13 actually completed a duty, or record the queue/accountability consequence at zero capacity cost. It cannot reroute service, restaff the shift, convert a load record into service, revive non-service or closure history, or recreate emergency authority.";

const PUBLIC_SERVICE_ALLOCATION: ActTwoPublicResourceDecisionDef = ActTwoPublicResourceDecisionDef {
    operation: ActTwoPublicResourceOperationId::AllocateBoundedReview,
    source_labor_artifact: ActTwoLaborSettlementArtifactId::ServiceShiftDuty,
    local_artifact: ActTwoPublicResourceArtifactId::ServiceReliefReviewAllocation,
    review_capacity_cost: 1,
    review_bench_trust_delta: 100,
    allocation_completed: true,
    accountability_observed: true,
    adds_service_fulfillment: false,
    reactivates_service: false,
    consequence: "Mara spends one remaining Review Bench capacity point to reserve one bounded community review allocation for the already-completed service-shift duty. The allocation audits the public load created by that duty; it is not another service shift, route, or entitlement.",
};

const PUBLIC_SERVICE_RECORD: ActTwoPublicResourceDecisionDef = ActTwoPublicResourceDecisionDef {
    operation: ActTwoPublicResourceOperationId::RecordQueueObservation,
    source_labor_artifact: ActTwoLaborSettlementArtifactId::ServiceLoadObservation,
    local_artifact: ActTwoPublicResourceArtifactId::ServiceQueueObservation,
    review_capacity_cost: 0,
    review_bench_trust_delta: 50,
    allocation_completed: false,
    accountability_observed: true,
    adds_service_fulfillment: false,
    reactivates_service: false,
    consequence: "Mara records the service load in Breakwater's public queue without spending review capacity. The record exposes demand created by the already-completed service result but does not turn an observation into another service allocation.",
};

const PUBLIC_SERVICE_DUTY_RECORD: ActTwoPublicResourceDecisionDef =
    ActTwoPublicResourceDecisionDef {
        source_labor_artifact: ActTwoLaborSettlementArtifactId::ServiceShiftDuty,
        ..PUBLIC_SERVICE_RECORD
    };

const PUBLIC_REROUTE_ALLOCATION: ActTwoPublicResourceDecisionDef = ActTwoPublicResourceDecisionDef {
    operation: ActTwoPublicResourceOperationId::AllocateBoundedReview,
    source_labor_artifact: ActTwoLaborSettlementArtifactId::RerouteMitigationDuty,
    local_artifact: ActTwoPublicResourceArtifactId::RerouteMitigationReviewAllocation,
    review_capacity_cost: 1,
    review_bench_trust_delta: 75,
    allocation_completed: true,
    accountability_observed: true,
    adds_service_fulfillment: false,
    reactivates_service: false,
    consequence: "Mara spends one Review Bench capacity point on a bounded mitigation-review allocation for the duty Tamsin already staffed. The public resource tracks unresolved handling pressure while the underlying reroute or refusal remains non-fulfillment.",
};

const PUBLIC_REROUTE_RECORD: ActTwoPublicResourceDecisionDef = ActTwoPublicResourceDecisionDef {
    operation: ActTwoPublicResourceOperationId::RecordQueueObservation,
    source_labor_artifact: ActTwoLaborSettlementArtifactId::UnresolvedLoadObservation,
    local_artifact: ActTwoPublicResourceArtifactId::UnresolvedQueueObservation,
    review_capacity_cost: 0,
    review_bench_trust_delta: 50,
    allocation_completed: false,
    accountability_observed: true,
    adds_service_fulfillment: false,
    reactivates_service: false,
    consequence: "Mara records the unresolved Tidegate load in Breakwater's public queue at zero capacity cost. Refusal and reroute history stay visible and no provider receives fulfillment credit.",
};

const PUBLIC_REROUTE_DUTY_RECORD: ActTwoPublicResourceDecisionDef =
    ActTwoPublicResourceDecisionDef {
        source_labor_artifact: ActTwoLaborSettlementArtifactId::RerouteMitigationDuty,
        ..PUBLIC_REROUTE_RECORD
    };

const PUBLIC_NONSERVICE_ALLOCATION: ActTwoPublicResourceDecisionDef =
    ActTwoPublicResourceDecisionDef {
        operation: ActTwoPublicResourceOperationId::AllocateBoundedReview,
        source_labor_artifact: ActTwoLaborSettlementArtifactId::NonServiceRecordDuty,
        local_artifact: ActTwoPublicResourceArtifactId::NonServiceStagingReviewAllocation,
        review_capacity_cost: 1,
        review_bench_trust_delta: 75,
        allocation_completed: true,
        accountability_observed: true,
        adds_service_fulfillment: false,
        reactivates_service: false,
        consequence: "Mara spends one Review Bench capacity point on a bounded public review slot for the record-transfer/staging duty Tamsin already completed. Recovery, portability, export, and staging remain non-service work and cannot reopen a provider lane.",
    };

const PUBLIC_NONSERVICE_RECORD: ActTwoPublicResourceDecisionDef = ActTwoPublicResourceDecisionDef {
    operation: ActTwoPublicResourceOperationId::RecordQueueObservation,
    source_labor_artifact: ActTwoLaborSettlementArtifactId::NonServiceLoadObservation,
    local_artifact: ActTwoPublicResourceArtifactId::NonServiceQueueObservation,
    review_capacity_cost: 0,
    review_bench_trust_delta: 50,
    allocation_completed: false,
    accountability_observed: true,
    adds_service_fulfillment: false,
    reactivates_service: false,
    consequence: "Mara records the non-service staging burden in Breakwater's public queue without spending review capacity. The record remains accountability evidence rather than service activation.",
};

const PUBLIC_NONSERVICE_DUTY_RECORD: ActTwoPublicResourceDecisionDef =
    ActTwoPublicResourceDecisionDef {
        source_labor_artifact: ActTwoLaborSettlementArtifactId::NonServiceRecordDuty,
        ..PUBLIC_NONSERVICE_RECORD
    };

const PUBLIC_CLOSURE_RECORD: ActTwoPublicResourceDecisionDef = ActTwoPublicResourceDecisionDef {
    operation: ActTwoPublicResourceOperationId::RecordQueueObservation,
    source_labor_artifact: ActTwoLaborSettlementArtifactId::DurableClosureLoadObservation,
    local_artifact: ActTwoPublicResourceArtifactId::DurableClosureQueueObservation,
    review_capacity_cost: 0,
    review_bench_trust_delta: 75,
    allocation_completed: false,
    accountability_observed: true,
    adds_service_fulfillment: false,
    reactivates_service: false,
    consequence: "Mara records the durable closure's residual public load at zero review-capacity cost. The closure remains durably inactive and the public queue contains no hidden service or re-entry permission.",
};

pub fn act_two_public_resource_decision(
    labor_artifact: ActTwoLaborSettlementArtifactId,
    operation: ActTwoPublicResourceOperationId,
) -> Option<&'static ActTwoPublicResourceDecisionDef> {
    use ActTwoLaborSettlementArtifactId::*;
    use ActTwoPublicResourceOperationId::{AllocateBoundedReview, RecordQueueObservation};

    match (labor_artifact, operation) {
        (ServiceShiftDuty, AllocateBoundedReview) => Some(&PUBLIC_SERVICE_ALLOCATION),
        (ServiceShiftDuty, RecordQueueObservation) => Some(&PUBLIC_SERVICE_DUTY_RECORD),
        (ServiceLoadObservation, RecordQueueObservation) => Some(&PUBLIC_SERVICE_RECORD),
        (RerouteMitigationDuty, AllocateBoundedReview) => Some(&PUBLIC_REROUTE_ALLOCATION),
        (RerouteMitigationDuty, RecordQueueObservation) => Some(&PUBLIC_REROUTE_DUTY_RECORD),
        (UnresolvedLoadObservation, RecordQueueObservation) => Some(&PUBLIC_REROUTE_RECORD),
        (NonServiceRecordDuty, AllocateBoundedReview) => Some(&PUBLIC_NONSERVICE_ALLOCATION),
        (NonServiceRecordDuty, RecordQueueObservation) => Some(&PUBLIC_NONSERVICE_DUTY_RECORD),
        (NonServiceLoadObservation, RecordQueueObservation) => Some(&PUBLIC_NONSERVICE_RECORD),
        (DurableClosureLoadObservation, RecordQueueObservation) => Some(&PUBLIC_CLOSURE_RECORD),
        (
            ServiceLoadObservation
            | UnresolvedLoadObservation
            | NonServiceLoadObservation
            | DurableClosureLoadObservation,
            AllocateBoundedReview,
        ) => None,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ActTwoHearingDecisionDef {
    pub prior_service_state: ActTwoServiceContinuityId,
    pub remedy: ActTwoHearingRemedyId,
    pub aftermath_service_state: ActTwoAftermathServiceId,
    pub recovery_state: ActTwoRecoveryStateId,
    pub appeal_scope_cost: u8,
    pub emergency_authority_cost: u8,
    pub retire_unused_emergency_authority: bool,
    pub institutional_capacity_cost: u8,
    pub primary_trust_delta: i16,
    pub institutional_trust_delta: i16,
    pub consequence: &'static str,
}

pub const ACT_TWO_ACCOUNTABILITY_HEARING_ID: &str = "hearing.relay-17-accountability";
pub const ACT_TWO_ACCOUNTABILITY_HEARING: &str = "Mara reopens Relay-17 in public after the provider handoff. The signed credential remains authentic provenance, but the forum now audits whether the actual continuity, pause, transfer, or exit consequence matured under the authority and recovery limits that justified it.";

pub const ACT_TWO_HEARING_DECISIONS: [ActTwoHearingDecisionDef; 8] = [
    ActTwoHearingDecisionDef {
        prior_service_state: ActTwoServiceContinuityId::ProvisionalBridge,
        remedy: ActTwoHearingRemedyId::ReviewedContinuity,
        aftermath_service_state: ActTwoAftermathServiceId::ReviewedContinuity,
        recovery_state: ActTwoRecoveryStateId::OrdinaryReviewComplete,
        appeal_scope_cost: 1,
        emergency_authority_cost: 0,
        retire_unused_emergency_authority: false,
        institutional_capacity_cost: 0,
        primary_trust_delta: 50,
        institutional_trust_delta: 100,
        consequence: "The provisional bridge expires. The remaining ordinary appeal scope produces a public eligibility finding and service continues only under ordinary reviewed authority; the emergency tick spent at handoff stays spent.",
    },
    ActTwoHearingDecisionDef {
        prior_service_state: ActTwoServiceContinuityId::ProvisionalBridge,
        remedy: ActTwoHearingRemedyId::RecoveryAndClose,
        aftermath_service_state: ActTwoAftermathServiceId::ClosedWithRecovery,
        recovery_state: ActTwoRecoveryStateId::RecoveryWindowOpen,
        appeal_scope_cost: 0,
        emergency_authority_cost: 0,
        retire_unused_emergency_authority: false,
        institutional_capacity_cost: 1,
        primary_trust_delta: 25,
        institutional_trust_delta: 125,
        consequence: "The provisional bridge expires without renewal. Review Bench spends one recovery capacity unit to publish a bounded re-entry dossier and closure date; the already-spent emergency tick remains zero rather than reappearing as entitlement.",
    },
    ActTwoHearingDecisionDef {
        prior_service_state: ActTwoServiceContinuityId::PausedPendingReview,
        remedy: ActTwoHearingRemedyId::ReviewedContinuity,
        aftermath_service_state: ActTwoAftermathServiceId::ReviewedContinuity,
        recovery_state: ActTwoRecoveryStateId::OrdinaryReviewComplete,
        appeal_scope_cost: 1,
        emergency_authority_cost: 1,
        retire_unused_emergency_authority: false,
        institutional_capacity_cost: 0,
        primary_trust_delta: 75,
        institutional_trust_delta: 75,
        consequence: "The pending review reaches a merits decision. Its one preserved emergency tick is consumed only as a bounded transition into the ordinary reviewed service finding; no emergency discretion survives the hearing.",
    },
    ActTwoHearingDecisionDef {
        prior_service_state: ActTwoServiceContinuityId::PausedPendingReview,
        remedy: ActTwoHearingRemedyId::RecoveryAndClose,
        aftermath_service_state: ActTwoAftermathServiceId::PausedWithRecovery,
        recovery_state: ActTwoRecoveryStateId::RecoveryWindowOpen,
        appeal_scope_cost: 0,
        emergency_authority_cost: 0,
        retire_unused_emergency_authority: true,
        institutional_capacity_cost: 1,
        primary_trust_delta: 25,
        institutional_trust_delta: 100,
        consequence: "The forum keeps service paused, spends one Review Bench capacity unit on a bounded re-entry dossier and appeal timetable, and retires the unused emergency tick instead of converting it into a standing entitlement button.",
    },
    ActTwoHearingDecisionDef {
        prior_service_state: ActTwoServiceContinuityId::ReciprocalTransfer,
        remedy: ActTwoHearingRemedyId::ReviewedContinuity,
        aftermath_service_state: ActTwoAftermathServiceId::AuthorizedReciprocalService,
        recovery_state: ActTwoRecoveryStateId::FreshTermsVerified,
        appeal_scope_cost: 1,
        emergency_authority_cost: 0,
        retire_unused_emergency_authority: false,
        institutional_capacity_cost: 0,
        primary_trust_delta: 75,
        institutional_trust_delta: 100,
        consequence: "The forum spends the portability-review scope to verify the incoming provider's fresh terms were independently authorized and meaningfully accepted. Reciprocal service continues without any emergency authority.",
    },
    ActTwoHearingDecisionDef {
        prior_service_state: ActTwoServiceContinuityId::ReciprocalTransfer,
        remedy: ActTwoHearingRemedyId::RecoveryAndClose,
        aftermath_service_state: ActTwoAftermathServiceId::ClosedWithRecovery,
        recovery_state: ActTwoRecoveryStateId::RecoveryWindowOpen,
        appeal_scope_cost: 0,
        emergency_authority_cost: 0,
        retire_unused_emergency_authority: false,
        institutional_capacity_cost: 0,
        primary_trust_delta: 100,
        institutional_trust_delta: 50,
        consequence: "The incoming terms are treated as genuinely rejectable: reciprocal service closes and the authenticated credential remains portable through a bounded recovery window. No emergency authority is created.",
    },
    ActTwoHearingDecisionDef {
        prior_service_state: ActTwoServiceContinuityId::ExitedPendingTerms,
        remedy: ActTwoHearingRemedyId::ReviewedContinuity,
        aftermath_service_state: ActTwoAftermathServiceId::ReenteredFreshTerms,
        recovery_state: ActTwoRecoveryStateId::ReentryComplete,
        appeal_scope_cost: 1,
        emergency_authority_cost: 0,
        retire_unused_emergency_authority: false,
        institutional_capacity_cost: 1,
        primary_trust_delta: 50,
        institutional_trust_delta: 125,
        consequence: "The promised exit becomes materially reversible: one appeal scope and one Meshwright recovery-capacity unit verify independently authorized fresh terms and complete bounded re-entry. Emergency authority remains nonexistent.",
    },
    ActTwoHearingDecisionDef {
        prior_service_state: ActTwoServiceContinuityId::ExitedPendingTerms,
        remedy: ActTwoHearingRemedyId::RecoveryAndClose,
        aftermath_service_state: ActTwoAftermathServiceId::DurableClosure,
        recovery_state: ActTwoRecoveryStateId::DurableClosure,
        appeal_scope_cost: 0,
        emergency_authority_cost: 0,
        retire_unused_emergency_authority: false,
        institutional_capacity_cost: 0,
        primary_trust_delta: 125,
        institutional_trust_delta: 50,
        consequence: "The player declines fresh terms and the forum records a durable closure with exportable provenance and no hidden re-entry obligation. The exit remains usable precisely because no emergency entitlement is invented.",
    },
];

pub fn act_two_hearing_decision(
    prior_service_state: ActTwoServiceContinuityId,
    remedy: ActTwoHearingRemedyId,
) -> &'static ActTwoHearingDecisionDef {
    ACT_TWO_HEARING_DECISIONS
        .iter()
        .find(|definition| {
            definition.prior_service_state == prior_service_state && definition.remedy == remedy
        })
        .expect("every Phase-7 service state has both stable hearing remedies")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ActTwoHandoffMechanismId {
    EmergencyReviewBridge,
    OrdinaryEligibilityReview,
    ReciprocalPortableTransfer,
    MeaningfulProviderExit,
}

impl ActTwoHandoffMechanismId {
    pub const fn key(self) -> &'static str {
        match self {
            Self::EmergencyReviewBridge => "mechanism.emergency-review-bridge",
            Self::OrdinaryEligibilityReview => "mechanism.ordinary-eligibility-review",
            Self::ReciprocalPortableTransfer => "mechanism.reciprocal-portable-transfer",
            Self::MeaningfulProviderExit => "mechanism.meaningful-provider-exit",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ActTwoServiceContinuityId {
    ProvisionalBridge,
    PausedPendingReview,
    ReciprocalTransfer,
    ExitedPendingTerms,
}

impl ActTwoServiceContinuityId {
    pub const fn key(self) -> &'static str {
        match self {
            Self::ProvisionalBridge => "service.provisional-bridge",
            Self::PausedPendingReview => "service.paused-pending-review",
            Self::ReciprocalTransfer => "service.reciprocal-transfer",
            Self::ExitedPendingTerms => "service.exited-pending-terms",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ActTwoHandoffDecisionDef {
    pub institutional_choice: ActTwoInstitutionalChoiceId,
    pub disposition: ActTwoHandoffDispositionId,
    pub mechanism: ActTwoHandoffMechanismId,
    pub service_state: ActTwoServiceContinuityId,
    pub appeal_scope_cost: u8,
    pub emergency_authority_cost: u8,
    pub institutional_capacity_cost: u8,
    pub primary_trust_delta: i16,
    pub institutional_trust_delta: i16,
    pub exit_exercised: bool,
    pub consequence: &'static str,
}

pub const ACT_TWO_CREDENTIAL_HANDOFF_CASE_ID: &str = "case.registry-relay-handoff-17";
pub const ACT_TWO_CREDENTIAL_HANDOFF_CASE: &str = "Jun verifies that Relay-17's signed Registry credential is authentic and was valid under the outgoing service provider. The incoming provider accepts the provenance record but disputes whether that record alone carries entitlement or uninterrupted service across the handoff.";

pub const ACT_TWO_HANDOFF_DECISIONS: [ActTwoHandoffDecisionDef; 4] = [
    ActTwoHandoffDecisionDef {
        institutional_choice: ActTwoInstitutionalChoiceId::ReviewableEligibilityFirewall,
        disposition: ActTwoHandoffDispositionId::ContinuityFirst,
        mechanism: ActTwoHandoffMechanismId::EmergencyReviewBridge,
        service_state: ActTwoServiceContinuityId::ProvisionalBridge,
        appeal_scope_cost: 1,
        emergency_authority_cost: 1,
        institutional_capacity_cost: 1,
        primary_trust_delta: 100,
        institutional_trust_delta: 75,
        exit_exercised: false,
        consequence: "Use the firewall's single emergency tick to preserve service provisionally while opening ordinary eligibility review. Continuity is protected now, but the emergency tick, one review scope, and one Review Bench capacity unit are spent.",
    },
    ActTwoHandoffDecisionDef {
        institutional_choice: ActTwoInstitutionalChoiceId::ReviewableEligibilityFirewall,
        disposition: ActTwoHandoffDispositionId::AuthorityBoundaryFirst,
        mechanism: ActTwoHandoffMechanismId::OrdinaryEligibilityReview,
        service_state: ActTwoServiceContinuityId::PausedPendingReview,
        appeal_scope_cost: 1,
        emergency_authority_cost: 0,
        institutional_capacity_cost: 1,
        primary_trust_delta: 25,
        institutional_trust_delta: 125,
        exit_exercised: false,
        consequence: "Refuse to infer entitlement from the authentic credential and route the case through ordinary eligibility review. One review scope and one Review Bench capacity unit are spent; the emergency tick is preserved, but service pauses pending the review.",
    },
    ActTwoHandoffDecisionDef {
        institutional_choice: ActTwoInstitutionalChoiceId::ReciprocalCredentialExit,
        disposition: ActTwoHandoffDispositionId::ContinuityFirst,
        mechanism: ActTwoHandoffMechanismId::ReciprocalPortableTransfer,
        service_state: ActTwoServiceContinuityId::ReciprocalTransfer,
        appeal_scope_cost: 0,
        emergency_authority_cost: 0,
        institutional_capacity_cost: 1,
        primary_trust_delta: 100,
        institutional_trust_delta: 75,
        exit_exercised: true,
        consequence: "Exercise reciprocal portability: leave the outgoing provider and carry authenticated provenance into the incoming provider's fresh terms. One Meshwright capacity unit is spent; service continuity is maintained without manufacturing emergency entitlement or consuming appeal scope.",
    },
    ActTwoHandoffDecisionDef {
        institutional_choice: ActTwoInstitutionalChoiceId::ReciprocalCredentialExit,
        disposition: ActTwoHandoffDispositionId::AuthorityBoundaryFirst,
        mechanism: ActTwoHandoffMechanismId::MeaningfulProviderExit,
        service_state: ActTwoServiceContinuityId::ExitedPendingTerms,
        appeal_scope_cost: 0,
        emergency_authority_cost: 0,
        institutional_capacity_cost: 0,
        primary_trust_delta: 150,
        institutional_trust_delta: 25,
        exit_exercised: true,
        consequence: "Exercise meaningful provider exit without treating portability as automatic entitlement. Shared review and Meshwright capacity are preserved for later cases, but service remains paused until the player accepts independently authorized terms with a provider.",
    },
];

pub fn act_two_handoff_decision(
    institutional_choice: ActTwoInstitutionalChoiceId,
    disposition: ActTwoHandoffDispositionId,
) -> &'static ActTwoHandoffDecisionDef {
    ACT_TWO_HANDOFF_DECISIONS
        .iter()
        .find(|definition| {
            definition.institutional_choice == institutional_choice
                && definition.disposition == disposition
        })
        .expect("every stable institutional choice has both handoff dispositions")
}

impl ActTwoInstitutionalChoiceId {
    pub const ALL: [Self; 2] = [
        Self::ReviewableEligibilityFirewall,
        Self::ReciprocalCredentialExit,
    ];

    pub const fn key(self) -> &'static str {
        match self {
            Self::ReviewableEligibilityFirewall => "choice.reviewable-eligibility-firewall",
            Self::ReciprocalCredentialExit => "choice.reciprocal-credential-exit",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        match key.to_ascii_lowercase().as_str() {
            "appeal"
            | "firewall"
            | "eligibility-firewall"
            | "reviewable-eligibility-firewall"
            | "choice.reviewable-eligibility-firewall" => Some(Self::ReviewableEligibilityFirewall),
            "exit"
            | "reciprocal-exit"
            | "credential-exit"
            | "reciprocal-credential-exit"
            | "choice.reciprocal-credential-exit" => Some(Self::ReciprocalCredentialExit),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ActTwoInstitutionalChoiceDef {
    pub id: ActTwoInstitutionalChoiceId,
    pub label: &'static str,
    pub primary_tendency: CivicTendencyId,
    pub institutional_tendency: CivicTendencyId,
    pub primary_trust_delta: i16,
    pub institutional_trust_delta: i16,
    pub institutional_capacity_delta: i8,
    pub appeal_scope: u8,
    pub voluntary_exit_guarantee: bool,
    pub emergency_authority_ticks: u8,
    pub consequence: &'static str,
}

pub const ACT_TWO_INSTITUTIONAL_CONFLICT: &str = "Mira presents authenticated Registry records that reliably bind provenance and identity but do not settle entitlement. The redesign must preserve meaningful refusal rather than infer consent from formal assent, bound any emergency authority, and assign situated responsibility for appeals, exit, and shared infrastructure.";

pub const ACT_TWO_INSTITUTIONAL_CHOICES: [ActTwoInstitutionalChoiceDef; 2] = [
    ActTwoInstitutionalChoiceDef {
        id: ActTwoInstitutionalChoiceId::ReviewableEligibilityFirewall,
        label: "Keep the common authenticated record substrate, but firewall it from eligibility decisions: two ordinary appeal scopes inspect entitlement separately, refusal remains available, and a one-tick emergency bridge must expire into public review.",
        primary_tendency: CivicTendencyId::HarborMutual,
        institutional_tendency: CivicTendencyId::ReviewBench,
        primary_trust_delta: 150,
        institutional_trust_delta: 300,
        institutional_capacity_delta: 1,
        appeal_scope: 2,
        voluntary_exit_guarantee: true,
        emergency_authority_ticks: 1,
        consequence: "Review Bench gains capacity to separate authenticated provenance from entitlement, while Harbor gains trust for a public appeal path. Emergency action remains possible only as a one-tick bridge with an explicit ordinary-review obligation.",
    },
    ActTwoInstitutionalChoiceDef {
        id: ActTwoInstitutionalChoiceId::ReciprocalCredentialExit,
        label: "Make authenticated credentials portable across reciprocal providers: one bounded review scope checks portability disputes, participants keep an enforceable exit path, and no unilateral emergency entitlement survives the handoff.",
        primary_tendency: CivicTendencyId::CharterLeague,
        institutional_tendency: CivicTendencyId::Meshwrights,
        primary_trust_delta: 250,
        institutional_trust_delta: 300,
        institutional_capacity_delta: 1,
        appeal_scope: 1,
        voluntary_exit_guarantee: true,
        emergency_authority_ticks: 0,
        consequence: "Meshwrights gain capacity for reciprocal credential portability and Charter gains trust for a materially usable exit guarantee. Authentication remains shared evidence, but no emergency entitlement follows a participant across providers without renewed authority.",
    },
];

pub fn act_two_institutional_choice(
    id: ActTwoInstitutionalChoiceId,
) -> &'static ActTwoInstitutionalChoiceDef {
    ACT_TWO_INSTITUTIONAL_CHOICES
        .iter()
        .find(|choice| choice.id == id)
        .expect("all stable Act-II institutional choices have definitions")
}

impl CivicTendencyId {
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

    pub const fn campaign_faction(self) -> FactionId {
        match self {
            Self::HarborMutual => FactionId::HarborMutual,
            Self::CharterLeague => FactionId::CharterLeague,
            Self::ReviewBench => FactionId::ReviewBench,
            Self::Meshwrights => FactionId::Meshwrights,
        }
    }

    pub const fn phase_one_faction(self) -> Option<FactionId> {
        match self {
            Self::HarborMutual => Some(FactionId::HarborMutual),
            Self::CharterLeague => Some(FactionId::CharterLeague),
            Self::ReviewBench | Self::Meshwrights => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ActOneSiteId {
    RegistryAnnex,
    CharterFreehouse,
}

impl ActOneSiteId {
    pub const ALL: [Self; 2] = [Self::RegistryAnnex, Self::CharterFreehouse];

    pub const fn key(self) -> &'static str {
        match self {
            Self::RegistryAnnex => "site.registry-annex",
            Self::CharterFreehouse => "site.charter-freehouse",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ActOneSiteDef {
    pub id: ActOneSiteId,
    pub coord: Coord,
    pub label: &'static str,
    pub district_note: &'static str,
}

pub const ACT_ONE_SITES: [ActOneSiteDef; 2] = [
    ActOneSiteDef {
        id: ActOneSiteId::RegistryAnnex,
        coord: Coord::new(40, 4),
        label: "Registry Annex / Orbit Arcade",
        district_note: "a protected administrative block beside the Orbit Archive",
    },
    ActOneSiteDef {
        id: ActOneSiteId::CharterFreehouse,
        coord: Coord::new(28, 10),
        label: "Charter Freehouse / Breakbeat Commons",
        district_note: "an opt-in service exchange on the edge of the Cypher Yard commons",
    },
];

pub fn site_definition(id: ActOneSiteId) -> &'static ActOneSiteDef {
    ACT_ONE_SITES
        .iter()
        .find(|definition| definition.id == id)
        .expect("all stable Act-I site ids have definitions")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum LocationRef {
    HarborStudyCell,
    PublicKeyLab,
    ActOne(ActOneSiteId),
}

impl LocationRef {
    pub const fn coord(self) -> Coord {
        match self {
            Self::HarborStudyCell => PHASE_ONE_HARBOR_CELL,
            Self::PublicKeyLab => PUBLIC_KEY_LAB,
            Self::ActOne(ActOneSiteId::RegistryAnnex) => Coord::new(40, 4),
            Self::ActOne(ActOneSiteId::CharterFreehouse) => Coord::new(28, 10),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum NamedActorId {
    MiraVoss,
    ImaniCross,
    SableQuine,
    JunPark,
}

impl NamedActorId {
    pub const ALL: [Self; 4] = [
        Self::MiraVoss,
        Self::ImaniCross,
        Self::SableQuine,
        Self::JunPark,
    ];

    pub const fn key(self) -> &'static str {
        match self {
            Self::MiraVoss => "npc.mira-voss",
            Self::ImaniCross => "npc.imani-cross",
            Self::SableQuine => "npc.sable-quine",
            Self::JunPark => "npc.jun-park",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        match key.to_ascii_lowercase().as_str() {
            "mira" | "mira-voss" | "npc.mira-voss" => Some(Self::MiraVoss),
            "imani" | "imani-cross" | "npc.imani-cross" => Some(Self::ImaniCross),
            "sable" | "sable-quine" | "npc.sable-quine" => Some(Self::SableQuine),
            "jun" | "jun-park" | "npc.jun-park" => Some(Self::JunPark),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NamedActorDef {
    pub id: NamedActorId,
    pub name: &'static str,
    pub affiliation: CivicTendencyId,
    pub location: LocationRef,
    pub role: &'static str,
    pub motivation: &'static str,
    pub disagreement: &'static str,
}

pub const NAMED_ACTORS: [NamedActorDef; 4] = [
    NamedActorDef {
        id: NamedActorId::MiraVoss,
        name: "Mira Voss",
        affiliation: CivicTendencyId::ReviewBench,
        location: LocationRef::ActOne(ActOneSiteId::RegistryAnnex),
        role: "Registry administrator and constitutional review clerk",
        motivation: "A common credential substrate can reduce duplicate verification, contradictory records, and arbitrary desk-by-desk treatment. Mira defends that coordination benefit without claiming every eligibility overlay is justified.",
        disagreement: "She distrusts dismantling shared infrastructure before a bounded appeal and replacement path exists.",
    },
    NamedActorDef {
        id: NamedActorId::ImaniCross,
        name: "Imani Cross",
        affiliation: CivicTendencyId::HarborMutual,
        location: LocationRef::HarborStudyCell,
        role: "Harbor Mutual organizer and public evidence tutor",
        motivation: "People bargain more freely when they can pool verification, contest records together, and keep access questions visible rather than privately absorbing every administrative cost.",
        disagreement: "She thinks purely individual opt-outs can leave unequal bargaining power untouched even when the paperwork is formally voluntary.",
    },
    NamedActorDef {
        id: NamedActorId::SableQuine,
        name: "Sable Quine",
        affiliation: CivicTendencyId::CharterLeague,
        location: LocationRef::ActOne(ActOneSiteId::CharterFreehouse),
        role: "Charter League compact drafter",
        motivation: "Useful contracts need meaningful refusal, intelligible terms, and consequences limited to the service actually offered. Authentic signatures matter, but they cannot manufacture voluntary assent.",
        disagreement: "Sable resists making a coalition registry the default gatekeeper even when the coalition has benevolent aims.",
    },
    NamedActorDef {
        id: NamedActorId::JunPark,
        name: "Jun Park",
        affiliation: CivicTendencyId::Meshwrights,
        location: LocationRef::PublicKeyLab,
        role: "Meshwright protocol maintainer",
        motivation: "Shared verification is useful, but no single service should be the only path. Jun wants interoperable credentials, auditable provenance, and multiple bounded providers rather than a destructive reset.",
        disagreement: "Jun rejects both opaque central monopoly and romantic claims that coordination can run without standards or maintenance.",
    },
];

pub fn actor_definition(id: NamedActorId) -> &'static NamedActorDef {
    NAMED_ACTORS
        .iter()
        .find(|definition| definition.id == id)
        .expect("all stable Act-I actor ids have definitions")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum EvidenceRefId {
    ExceptionNotice07,
    ServiceLatencyLedger03,
    AppealQueueAudit12,
}

impl EvidenceRefId {
    pub const ALL: [Self; 3] = [
        Self::ExceptionNotice07,
        Self::ServiceLatencyLedger03,
        Self::AppealQueueAudit12,
    ];

    pub const fn key(self) -> &'static str {
        match self {
            Self::ExceptionNotice07 => "evidence.exception-07",
            Self::ServiceLatencyLedger03 => "evidence.service-latency-03",
            Self::AppealQueueAudit12 => "evidence.appeal-queue-12",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EvidenceContentDef {
    pub id: EvidenceRefId,
    pub provenance: &'static str,
    pub supports: &'static str,
    pub does_not_establish: &'static str,
}

pub const EVIDENCE_CONTENT: [EvidenceContentDef; 3] = [
    EvidenceContentDef {
        id: EvidenceRefId::ExceptionNotice07,
        provenance:
            "Phase-1 signed Registry notice; authenticity is verified at the Public Key Lab",
        supports:
            "ordinary housing, transit, and market eligibility are bundled to covenant acceptance",
        does_not_establish:
            "that a valid signature proves materially free consent or political legitimacy",
    },
    EvidenceContentDef {
        id: EvidenceRefId::ServiceLatencyLedger03,
        provenance: "fictional Registry service audit with deterministic published sample counts",
        supports: "shared credential lookup reduced duplicate identity checks in the sampled desks",
        does_not_establish:
            "that unrelated civic eligibility must be bundled into one credential contract",
    },
    EvidenceContentDef {
        id: EvidenceRefId::AppealQueueAudit12,
        provenance: "fictional Review Bench queue audit with named revision and public checksum",
        supports:
            "bundled eligibility disputes wait longer when one appeal blocks several services",
        does_not_establish:
            "that all centralized standards or all private compacts are inherently coercive",
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ActOneContractId {
    NightLoopPass,
    MutualAppealCompact,
}

impl ActOneContractId {
    pub const ALL: [Self; 2] = [Self::NightLoopPass, Self::MutualAppealCompact];

    pub const fn key(self) -> &'static str {
        match self {
            Self::NightLoopPass => "contract.night-loop-pass",
            Self::MutualAppealCompact => "contract.mutual-appeal-compact",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        match key.to_ascii_lowercase().as_str() {
            "night-loop-pass" | "night-pass" | "contract.night-loop-pass" => {
                Some(Self::NightLoopPass)
            }
            "mutual-appeal-compact" | "appeal-compact" | "contract.mutual-appeal-compact" => {
                Some(Self::MutualAppealCompact)
            }
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConsentModel {
    VoluntaryService,
    CollectiveCounterCompact,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RefusalConsequence {
    ServiceNotGrantedOnly,
    NoMembershipRightsOnly,
}

impl RefusalConsequence {
    pub const fn preserves_unrelated_civic_access(self) -> bool {
        true
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VoluntaryContractDef {
    pub id: ActOneContractId,
    pub title: &'static str,
    pub offered_at: LocationRef,
    pub issuer: &'static str,
    pub service_or_benefit: &'static str,
    pub consent_model: ConsentModel,
    pub refusal: RefusalConsequence,
    pub signature_meaning: &'static str,
    pub contest_path: &'static str,
}

pub const VOLUNTARY_CONTRACTS: [VoluntaryContractDef; 2] = [
    VoluntaryContractDef {
        id: ActOneContractId::NightLoopPass,
        title: "North Loop Cooperative Night Pass",
        offered_at: LocationRef::ActOne(ActOneSiteId::CharterFreehouse),
        issuer: "North Loop Transit Cooperative",
        service_or_benefit: "late-night shuttle access and a bounded fare discount",
        consent_model: ConsentModel::VoluntaryService,
        refusal: RefusalConsequence::ServiceNotGrantedOnly,
        signature_meaning: "accepts the stated pass terms and authenticates the record; it does not waive housing, market, or ordinary transit eligibility",
        contest_path: "cancel the pass or contest a charge without changing unrelated civic eligibility",
    },
    VoluntaryContractDef {
        id: ActOneContractId::MutualAppealCompact,
        title: "Harbor Mutual Evidence-and-Appeal Compact",
        offered_at: LocationRef::HarborStudyCell,
        issuer: "Harbor Mutual study cell",
        service_or_benefit: "shared evidence review, pooled appeal preparation, and one vote in the local study cell",
        consent_model: ConsentModel::CollectiveCounterCompact,
        refusal: RefusalConsequence::NoMembershipRightsOnly,
        signature_meaning: "joins the bounded mutual service and its published rules; it does not assign the cell authority over unrelated services",
        contest_path: "leave the compact while retaining public evidence access and ordinary civic eligibility",
    },
];

pub fn contract_definition(id: ActOneContractId) -> &'static VoluntaryContractDef {
    VOLUNTARY_CONTRACTS
        .iter()
        .find(|definition| definition.id == id)
        .expect("all stable Act-I contract ids have definitions")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum DialogueNodeId {
    RegistryEfficiencyScope,
}

impl DialogueNodeId {
    pub const fn key(self) -> &'static str {
        match self {
            Self::RegistryEfficiencyScope => "dialogue.registry-efficiency-scope",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum DialogueChoiceId {
    SeparateCredentialFromEligibility,
    DenyRecordAuthenticity,
    RejectEveryContract,
}

impl DialogueChoiceId {
    pub const ALL: [Self; 3] = [
        Self::SeparateCredentialFromEligibility,
        Self::DenyRecordAuthenticity,
        Self::RejectEveryContract,
    ];

    pub const fn key(self) -> &'static str {
        match self {
            Self::SeparateCredentialFromEligibility => "choice.separate-credential-eligibility",
            Self::DenyRecordAuthenticity => "choice.deny-authenticity",
            Self::RejectEveryContract => "choice.reject-all-contracts",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        match key.to_ascii_lowercase().as_str() {
            "separate"
            | "separate-credential-eligibility"
            | "choice.separate-credential-eligibility" => {
                Some(Self::SeparateCredentialFromEligibility)
            }
            "deny-authenticity" | "choice.deny-authenticity" => Some(Self::DenyRecordAuthenticity),
            "reject-all-contracts" | "reject-contracts" | "choice.reject-all-contracts" => {
                Some(Self::RejectEveryContract)
            }
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DialogueChoiceDef {
    pub id: DialogueChoiceId,
    pub label: &'static str,
    pub advances: bool,
    pub reaction: &'static str,
}

pub const REGISTRY_DIALOGUE_CHOICES: [DialogueChoiceDef; 3] = [
    DialogueChoiceDef {
        id: DialogueChoiceId::SeparateCredentialFromEligibility,
        label: "Credit the coordination evidence, but challenge the inference that service efficiency requires bundled civic eligibility.",
        advances: true,
        reaction: "Mira accepts the distinction: the audit supports a common substrate, while Exception Notice 07 and the appeal audit leave the bundling rule open to contest.",
    },
    DialogueChoiceDef {
        id: DialogueChoiceId::DenyRecordAuthenticity,
        label: "Claim the signed records cannot be authentic because the policy is coercive.",
        advances: false,
        reaction: "Mira rejects the inference. The policy can be coercive while its signed provenance is still authentic; those are separate questions.",
    },
    DialogueChoiceDef {
        id: DialogueChoiceId::RejectEveryContract,
        label: "Claim contracts are always coercive and therefore no service compact can be voluntary.",
        advances: false,
        reaction: "Sable's Night Loop pass is a counterexample in the chapter data: refusal loses only the offered service benefit, not unrelated civic access.",
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DialogueNodeDef {
    pub id: DialogueNodeId,
    pub speaker: NamedActorId,
    pub claim: &'static str,
    pub premises: &'static [&'static str],
    pub evidence: &'static [EvidenceRefId],
    pub prompt: &'static str,
    pub choices: &'static [DialogueChoiceDef],
}

pub const REGISTRY_DIALOGUE: DialogueNodeDef = DialogueNodeDef {
    id: DialogueNodeId::RegistryEfficiencyScope,
    speaker: NamedActorId::MiraVoss,
    claim: "A shared credential substrate can improve administrative coherence, so the current bundled eligibility overlay is necessary.",
    premises: &[
        "duplicate identity checks consume time and can produce contradictory records",
        "the service-latency sample shows lower lookup duplication under the shared credential",
    ],
    evidence: &[
        EvidenceRefId::ServiceLatencyLedger03,
        EvidenceRefId::ExceptionNotice07,
        EvidenceRefId::AppealQueueAudit12,
    ],
    prompt: "Which response preserves the supported coordination premise while challenging the unsupported scope jump?",
    choices: &REGISTRY_DIALOGUE_CHOICES,
};

pub fn dialogue_choice(id: DialogueChoiceId) -> &'static DialogueChoiceDef {
    REGISTRY_DIALOGUE_CHOICES
        .iter()
        .find(|choice| choice.id == id)
        .expect("all stable dialogue choice ids have definitions")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KnowledgeRequirement {
    QuestComplete(QuestId),
    MasteryAtLeast(MasteryNodeId, u16),
}

pub const ACT_ONE_KNOWLEDGE_GATE: [KnowledgeRequirement; 4] = [
    KnowledgeRequirement::QuestComplete(QuestId::RsaWorkshop),
    KnowledgeRequirement::QuestComplete(QuestId::ElGamalRelay),
    KnowledgeRequirement::MasteryAtLeast(PKC_IDENTITY_TRUST, 6_000),
    KnowledgeRequirement::MasteryAtLeast(PKC_AUTHENTICATED_EXCHANGE, 6_000),
];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RewardDef {
    pub xp: u32,
    pub reputation: u32,
    pub insight: u32,
    pub cipher_parts: u32,
    pub trust_marks: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ArcUnlock {
    PublicAppealDesk,
    VoluntaryServiceExchange,
}

impl ArcUnlock {
    pub const fn key(self) -> &'static str {
        match self {
            Self::PublicAppealDesk => "unlock.public-appeal-desk",
            Self::VoluntaryServiceExchange => "unlock.voluntary-service-exchange",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ActOneBranchId {
    HarborPublicLedger,
    CharterCounterCompact,
}

impl ActOneBranchId {
    pub const ALL: [Self; 2] = [Self::HarborPublicLedger, Self::CharterCounterCompact];

    pub const fn key(self) -> &'static str {
        match self {
            Self::HarborPublicLedger => "branch.harbor-public-ledger",
            Self::CharterCounterCompact => "branch.charter-counter-compact",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        match key.to_ascii_lowercase().as_str() {
            "harbor" | "harbor-public-ledger" | "branch.harbor-public-ledger" => {
                Some(Self::HarborPublicLedger)
            }
            "charter" | "charter-counter-compact" | "branch.charter-counter-compact" => {
                Some(Self::CharterCounterCompact)
            }
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TendencyEffect {
    pub tendency: CivicTendencyId,
    pub trust_delta: i16,
    pub capacity_delta: i8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BranchDef {
    pub id: ActOneBranchId,
    pub actor: NamedActorId,
    pub location: LocationRef,
    pub contract: ActOneContractId,
    pub pitch: &'static str,
    pub tradeoff: &'static str,
    pub effects: &'static [TendencyEffect],
    pub reward: RewardDef,
    pub unlock: ArcUnlock,
    pub sequel_seed: &'static str,
}

pub const HARBOR_BRANCH_EFFECTS: [TendencyEffect; 4] = [
    TendencyEffect {
        tendency: CivicTendencyId::HarborMutual,
        trust_delta: 900,
        capacity_delta: 2,
    },
    TendencyEffect {
        tendency: CivicTendencyId::CharterLeague,
        trust_delta: -250,
        capacity_delta: 0,
    },
    TendencyEffect {
        tendency: CivicTendencyId::ReviewBench,
        trust_delta: 400,
        capacity_delta: 1,
    },
    TendencyEffect {
        tendency: CivicTendencyId::Meshwrights,
        trust_delta: 100,
        capacity_delta: 1,
    },
];

pub const CHARTER_BRANCH_EFFECTS: [TendencyEffect; 4] = [
    TendencyEffect {
        tendency: CivicTendencyId::HarborMutual,
        trust_delta: -300,
        capacity_delta: 0,
    },
    TendencyEffect {
        tendency: CivicTendencyId::CharterLeague,
        trust_delta: 1_500,
        capacity_delta: 2,
    },
    TendencyEffect {
        tendency: CivicTendencyId::ReviewBench,
        trust_delta: 250,
        capacity_delta: 1,
    },
    TendencyEffect {
        tendency: CivicTendencyId::Meshwrights,
        trust_delta: 500,
        capacity_delta: 2,
    },
];

pub const ACT_ONE_BRANCHES: [BranchDef; 2] = [
    BranchDef {
        id: ActOneBranchId::HarborPublicLedger,
        actor: NamedActorId::ImaniCross,
        location: LocationRef::HarborStudyCell,
        contract: ActOneContractId::MutualAppealCompact,
        pitch: "Publish the verified exception notice into a member-governed evidence-and-appeal desk so neighbors can contest bundled eligibility together.",
        tradeoff: "Harbor gains collective review capacity, while Charter worries that another default institution is forming around the coalition ledger.",
        effects: &HARBOR_BRANCH_EFFECTS,
        reward: RewardDef {
            xp: 60,
            reputation: 10,
            insight: 6,
            cipher_parts: 0,
            trust_marks: 1,
        },
        unlock: ArcUnlock::PublicAppealDesk,
        sequel_seed: "The appeal desk exposes a conflict between emergency eligibility rules and ordinary review limits.",
    },
    BranchDef {
        id: ActOneBranchId::CharterCounterCompact,
        actor: NamedActorId::SableQuine,
        location: LocationRef::ActOne(ActOneSiteId::CharterFreehouse),
        contract: ActOneContractId::NightLoopPass,
        pitch: "Use the verified notice to draft an opt-in service compact whose refusal costs only the offered benefit, then publish it as a working counterexample to bundled assent.",
        tradeoff: "Charter gains a concrete voluntary alternative, while Harbor argues that individual service choice alone does not equal collective bargaining power.",
        effects: &CHARTER_BRANCH_EFFECTS,
        reward: RewardDef {
            xp: 50,
            reputation: 8,
            insight: 2,
            cipher_parts: 2,
            trust_marks: 0,
        },
        unlock: ArcUnlock::VoluntaryServiceExchange,
        sequel_seed: "The counter-compact creates competing credential providers whose interoperability becomes the next technical and constitutional problem.",
    },
];

pub fn branch_definition(id: ActOneBranchId) -> &'static BranchDef {
    ACT_ONE_BRANCHES
        .iter()
        .find(|definition| definition.id == id)
        .expect("all stable Act-I branch ids have definitions")
}

pub const MAX_POST_ACT_ONE_ACTORS: usize = 6;
pub const MAX_PHASE_THREE_SCOPE_CHOICES: usize = 4;
pub const MAX_PHASE_THREE_BARGAIN_CHOICES: usize = 4;
pub const MAX_PHASE_THREE_BOUND: u8 = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PostActOneSiteId {
    TidegateSwitchyard,
}

impl PostActOneSiteId {
    pub const fn key(self) -> &'static str {
        match self {
            Self::TidegateSwitchyard => "site.tidegate-switchyard",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PostActOneSiteDef {
    pub id: PostActOneSiteId,
    pub coord: Coord,
    pub label: &'static str,
    pub district_note: &'static str,
}

pub const TIDEGATE_SWITCHYARD: PostActOneSiteDef = PostActOneSiteDef {
    id: PostActOneSiteId::TidegateSwitchyard,
    coord: Coord::new(32, 11),
    label: "Tidegate Switchyard Assembly",
    district_note: "a shared loading junction where emergency relief, shift labor, and competing credential providers must interoperate",
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PostActOneActorId {
    TamsinVale,
    RafiSoren,
    NiaCalder,
}

impl PostActOneActorId {
    pub const ALL: [Self; 3] = [Self::TamsinVale, Self::RafiSoren, Self::NiaCalder];

    pub const fn key(self) -> &'static str {
        match self {
            Self::TamsinVale => "npc.tamsin-vale",
            Self::RafiSoren => "npc.rafi-soren",
            Self::NiaCalder => "npc.nia-calder",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        match key.to_ascii_lowercase().as_str() {
            "tamsin" | "tamsin-vale" | "npc.tamsin-vale" => Some(Self::TamsinVale),
            "rafi" | "rafi-soren" | "npc.rafi-soren" => Some(Self::RafiSoren),
            "nia" | "nia-calder" | "npc.nia-calder" => Some(Self::NiaCalder),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PostActOneActorDef {
    pub id: PostActOneActorId,
    pub name: &'static str,
    pub affiliation: CivicTendencyId,
    pub role: &'static str,
    pub motivation: &'static str,
    pub disagreement: &'static str,
}

pub const POST_ACT_ONE_ACTORS: [PostActOneActorDef; 3] = [
    PostActOneActorDef {
        id: PostActOneActorId::TamsinVale,
        name: "Tamsin Vale",
        affiliation: CivicTendencyId::HarborMutual,
        role: "night-shift steward and relief-loading negotiator",
        motivation: "Workers who physically keep relief moving should hold enough collective capacity to bargain over unsafe emergency demands instead of receiving a formally voluntary order with no practical leverage.",
        disagreement: "Tamsin accepts bounded emergency lanes but rejects treating uninterrupted service as a trump card against every strike, refusal, or collective condition.",
    },
    PostActOneActorDef {
        id: PostActOneActorId::RafiSoren,
        name: "Rafi Soren",
        affiliation: CivicTendencyId::ReviewBench,
        role: "continuity clerk for the Tidegate emergency desk",
        motivation: "A short, reviewable emergency rule can preserve medicine and shelter throughput when ordinary bargaining stalls, provided its scope, sunset, and appeal path remain explicit.",
        disagreement: "Rafi rejects both permanent exception and the claim that every temporary coordination order is illegitimate merely because it limits some immediate choices.",
    },
    PostActOneActorDef {
        id: PostActOneActorId::NiaCalder,
        name: "Nia Calder",
        affiliation: CivicTendencyId::Meshwrights,
        role: "interoperability mediator and route maintainer",
        motivation: "Competing institutions can coexist only if relief credentials fail over across providers and if revolt leaves enough shared protocol intact for people outside the dispute to keep moving.",
        disagreement: "Nia resists both monopoly-by-emergency and sabotage that destroys the common verification layer needed by dissenters as well as administrators.",
    },
];

pub fn post_act_one_actor_definition(id: PostActOneActorId) -> &'static PostActOneActorDef {
    POST_ACT_ONE_ACTORS
        .iter()
        .find(|definition| definition.id == id)
        .expect("all stable post-Act-I actor ids have definitions")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PhaseThreeEvidenceRefId {
    EmergencyOrder19,
    ShiftCapacityLedger08,
    InteropRunbook04,
}

impl PhaseThreeEvidenceRefId {
    pub const fn key(self) -> &'static str {
        match self {
            Self::EmergencyOrder19 => "evidence.emergency-order-19",
            Self::ShiftCapacityLedger08 => "evidence.shift-capacity-08",
            Self::InteropRunbook04 => "evidence.interop-runbook-04",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PhaseThreeEvidenceDef {
    pub id: PhaseThreeEvidenceRefId,
    pub provenance: &'static str,
    pub supports: &'static str,
    pub does_not_establish: &'static str,
}

pub const PHASE_THREE_EVIDENCE: [PhaseThreeEvidenceDef; 3] = [
    PhaseThreeEvidenceDef {
        id: PhaseThreeEvidenceRefId::EmergencyOrder19,
        provenance: "fictional Review Bench order with a valid clerk signature, public revision, and explicit two-cycle sunset",
        supports: "the emergency desk actually authorized a temporary priority lane and recorded who issued it",
        does_not_establish: "that authenticity makes the order unlimited, voluntarily consented to, or institutionally legitimate",
    },
    PhaseThreeEvidenceDef {
        id: PhaseThreeEvidenceRefId::ShiftCapacityLedger08,
        provenance: "fictional jointly signed shift ledger recording crews, loading windows, and unavailable labor hours",
        supports: "relief throughput depends on scarce worker-controlled capacity that can be collectively withheld or committed",
        does_not_establish: "that either management continuity or a work stoppage automatically overrides every competing obligation",
    },
    PhaseThreeEvidenceDef {
        id: PhaseThreeEvidenceRefId::InteropRunbook04,
        provenance: "fictional Meshwright failover exercise with deterministic provider and route checks",
        supports: "two credential providers can share a bounded relief lane without surrendering their separate governance rules",
        does_not_establish: "that technical interoperability settles consent, bargaining fairness, or political legitimacy",
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PhaseThreeScopeChoiceId {
    BoundScopeSunsetAppeal,
    RejectAuthenticityBecauseUnjust,
    EmergencyErasesConsent,
}

impl PhaseThreeScopeChoiceId {
    pub const ALL: [Self; 3] = [
        Self::BoundScopeSunsetAppeal,
        Self::RejectAuthenticityBecauseUnjust,
        Self::EmergencyErasesConsent,
    ];

    pub const fn key(self) -> &'static str {
        match self {
            Self::BoundScopeSunsetAppeal => "choice.bound-scope-sunset-appeal",
            Self::RejectAuthenticityBecauseUnjust => "choice.unjust-means-forged",
            Self::EmergencyErasesConsent => "choice.emergency-erases-consent",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        match key.to_ascii_lowercase().as_str() {
            "bounded"
            | "scope"
            | "bound-scope-sunset-appeal"
            | "choice.bound-scope-sunset-appeal" => Some(Self::BoundScopeSunsetAppeal),
            "forged" | "unjust-means-forged" | "choice.unjust-means-forged" => {
                Some(Self::RejectAuthenticityBecauseUnjust)
            }
            "consent" | "emergency-erases-consent" | "choice.emergency-erases-consent" => {
                Some(Self::EmergencyErasesConsent)
            }
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PhaseThreeScopeChoiceDef {
    pub id: PhaseThreeScopeChoiceId,
    pub label: &'static str,
    pub advances: bool,
    pub reaction: &'static str,
}

pub const PHASE_THREE_SCOPE_CHOICES: [PhaseThreeScopeChoiceDef; 3] = [
    PhaseThreeScopeChoiceDef {
        id: PhaseThreeScopeChoiceId::BoundScopeSunsetAppeal,
        label: "Accept the authenticated emergency record and the continuity problem, but require narrow scope, a short sunset, and an appeal path instead of inferring unlimited authority.",
        advances: true,
        reaction: "Rafi concedes the distinction: authenticity and urgency support a bounded order, not the conclusion that exception can erase ordinary review indefinitely.",
    },
    PhaseThreeScopeChoiceDef {
        id: PhaseThreeScopeChoiceId::RejectAuthenticityBecauseUnjust,
        label: "Call the signed order forged because its policy may be unjust.",
        advances: false,
        reaction: "Nia rejects the shortcut. A record can be authentically signed and still support an invalid inference or an illegitimate institution.",
    },
    PhaseThreeScopeChoiceDef {
        id: PhaseThreeScopeChoiceId::EmergencyErasesConsent,
        label: "Treat emergency need as proof that affected workers already consented to any continuity condition.",
        advances: false,
        reaction: "Tamsin rejects the inference. Urgency changes bargaining conditions; it does not manufacture consent or eliminate responsibility for imposed costs.",
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PhaseThreeScopeDialogueDef {
    pub id: &'static str,
    pub speaker: PostActOneActorId,
    pub claim: &'static str,
    pub premises: &'static [&'static str],
    pub evidence: &'static [PhaseThreeEvidenceRefId],
    pub prompt: &'static str,
    pub choices: &'static [PhaseThreeScopeChoiceDef],
}

pub const PHASE_THREE_SCOPE_DIALOGUE: PhaseThreeScopeDialogueDef = PhaseThreeScopeDialogueDef {
    id: "dialogue.tidegate-emergency-scope",
    speaker: PostActOneActorId::RafiSoren,
    claim: "Because an authenticated emergency order preserves critical throughput, the emergency desk may suspend ordinary appeal and bargaining until it decides normal conditions have returned.",
    premises: &[
        "the signed emergency order is authentic and explicitly prioritizes a relief lane",
        "the shift ledger shows a real shortfall in available loading capacity",
    ],
    evidence: &[
        PhaseThreeEvidenceRefId::EmergencyOrder19,
        PhaseThreeEvidenceRefId::ShiftCapacityLedger08,
    ],
    prompt: "Which response preserves the authentic record and real emergency need while testing the inference from temporary necessity to open-ended authority?",
    choices: &PHASE_THREE_SCOPE_CHOICES,
};

pub fn phase_three_scope_choice(id: PhaseThreeScopeChoiceId) -> &'static PhaseThreeScopeChoiceDef {
    PHASE_THREE_SCOPE_CHOICES
        .iter()
        .find(|choice| choice.id == id)
        .expect("all stable Phase-3 scope choices have definitions")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PhaseThreeResolutionId {
    MutualCapacityReserve,
    SunsetInteroperableWaiver,
}

impl PhaseThreeResolutionId {
    pub const fn key(self) -> &'static str {
        match self {
            Self::MutualCapacityReserve => "resolution.mutual-capacity-reserve",
            Self::SunsetInteroperableWaiver => "resolution.sunset-interoperable-waiver",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PhaseThreeCapacityCost {
    ActOneCoalition(u8),
    Meshwrights(u8),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PhaseThreeResolutionDef {
    pub id: PhaseThreeResolutionId,
    pub title: &'static str,
    pub capacity_cost: PhaseThreeCapacityCost,
    pub relief_capacity: u8,
    pub collective_action_window: u8,
    pub temporary_exception_ticks: u8,
    pub material_tradeoff: &'static str,
    pub responsibility_limit: &'static str,
}

pub const PHASE_THREE_RESOLUTIONS: [PhaseThreeResolutionDef; 2] = [
    PhaseThreeResolutionDef {
        id: PhaseThreeResolutionId::MutualCapacityReserve,
        title: "Mutual capacity reserve with a bounded work-stoppage window",
        capacity_cost: PhaseThreeCapacityCost::ActOneCoalition(1),
        relief_capacity: 2,
        collective_action_window: 2,
        temporary_exception_ticks: 0,
        material_tradeoff: "the player's Act-I coalition commits one scarce capacity point to a worker-negotiated relief reserve; the reserve increases relief throughput but leaves less coalition capacity for other projects",
        responsibility_limit: "collective action is mechanically capped at two campaign ticks and must leave one shared relief lane intact",
    },
    PhaseThreeResolutionDef {
        id: PhaseThreeResolutionId::SunsetInteroperableWaiver,
        title: "Two-tick interoperable emergency waiver",
        capacity_cost: PhaseThreeCapacityCost::Meshwrights(1),
        relief_capacity: 1,
        collective_action_window: 0,
        temporary_exception_ticks: 2,
        material_tradeoff: "Meshwrights spend one scarce interoperability capacity point to keep two providers operating the same emergency lane without merging governance",
        responsibility_limit: "the exception is mechanically capped at two campaign ticks; extending it requires a later ordinary review rather than automatic emergency renewal",
    },
];

pub fn phase_three_resolution(id: PhaseThreeResolutionId) -> &'static PhaseThreeResolutionDef {
    PHASE_THREE_RESOLUTIONS
        .iter()
        .find(|definition| definition.id == id)
        .expect("all stable Phase-3 resolution ids have definitions")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PhaseThreeBargainChoiceId {
    MutualReserve,
    SunsetWaiver,
    PermanentEmergencyControl,
}

impl PhaseThreeBargainChoiceId {
    pub const ALL: [Self; 3] = [
        Self::MutualReserve,
        Self::SunsetWaiver,
        Self::PermanentEmergencyControl,
    ];

    pub const fn key(self) -> &'static str {
        match self {
            Self::MutualReserve => "choice.mutual-reserve",
            Self::SunsetWaiver => "choice.sunset-waiver",
            Self::PermanentEmergencyControl => "choice.permanent-emergency-control",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        match key.to_ascii_lowercase().as_str() {
            "reserve" | "mutual" | "mutual-reserve" | "choice.mutual-reserve" => {
                Some(Self::MutualReserve)
            }
            "waiver" | "sunset" | "sunset-waiver" | "choice.sunset-waiver" => {
                Some(Self::SunsetWaiver)
            }
            "permanent" | "permanent-control" | "choice.permanent-emergency-control" => {
                Some(Self::PermanentEmergencyControl)
            }
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PhaseThreeBargainChoiceDef {
    pub id: PhaseThreeBargainChoiceId,
    pub label: &'static str,
    pub resolution: Option<PhaseThreeResolutionId>,
    pub reaction: &'static str,
}

pub const PHASE_THREE_BARGAIN_CHOICES: [PhaseThreeBargainChoiceDef; 3] = [
    PhaseThreeBargainChoiceDef {
        id: PhaseThreeBargainChoiceId::MutualReserve,
        label: "Commit one point of the Act-I coalition's scarce capacity to a worker-negotiated relief reserve, permit a bounded collective-action window, and keep a shared emergency lane open.",
        resolution: Some(PhaseThreeResolutionId::MutualCapacityReserve),
        reaction: "Tamsin accepts: the bargain creates material leverage rather than symbolic consent, but the coalition visibly gives up capacity elsewhere and the stoppage has an explicit limit.",
    },
    PhaseThreeBargainChoiceDef {
        id: PhaseThreeBargainChoiceId::SunsetWaiver,
        label: "Spend one Meshwright capacity point on a two-tick interoperable waiver that keeps relief moving while preserving provider separation and an ordinary-review sunset.",
        resolution: Some(PhaseThreeResolutionId::SunsetInteroperableWaiver),
        reaction: "Nia accepts: continuity improves without institutional merger, but scarce protocol capacity is consumed and the temporary exception becomes an explicit responsibility to end on time.",
    },
    PhaseThreeBargainChoiceDef {
        id: PhaseThreeBargainChoiceId::PermanentEmergencyControl,
        label: "Keep emergency priority permanent because relief throughput is valuable and the order is authentic.",
        resolution: None,
        reaction: "Rafi refuses. Useful throughput and authentic provenance do not justify converting a bounded exception into ordinary unlimited authority.",
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PhaseThreeBargainDialogueDef {
    pub id: &'static str,
    pub speaker: PostActOneActorId,
    pub claim: &'static str,
    pub premises: &'static [&'static str],
    pub evidence: &'static [PhaseThreeEvidenceRefId],
    pub prompt: &'static str,
    pub choices: &'static [PhaseThreeBargainChoiceDef],
}

pub const PHASE_THREE_BARGAIN_DIALOGUE: PhaseThreeBargainDialogueDef =
    PhaseThreeBargainDialogueDef {
        id: "dialogue.tidegate-relief-bargain",
        speaker: PostActOneActorId::TamsinVale,
        claim: "The dispute can be resolved only by making either labor or emergency administration surrender its institutional independence.",
        premises: &[
            "the shift-capacity ledger shows scarce worker-controlled loading capacity",
            "the interoperability runbook shows that separate providers can share a relief lane",
            "the emergency order already contains a finite sunset rather than a permanent jurisdiction transfer",
        ],
        evidence: &[
            PhaseThreeEvidenceRefId::ShiftCapacityLedger08,
            PhaseThreeEvidenceRefId::InteropRunbook04,
            PhaseThreeEvidenceRefId::EmergencyOrder19,
        ],
        prompt: "Choose a bounded settlement. Both advancing choices preserve distinct institutions but spend a different scarce capacity and impose a different freedom/responsibility limit.",
        choices: &PHASE_THREE_BARGAIN_CHOICES,
    };

pub fn phase_three_bargain_choice(
    id: PhaseThreeBargainChoiceId,
) -> &'static PhaseThreeBargainChoiceDef {
    PHASE_THREE_BARGAIN_CHOICES
        .iter()
        .find(|choice| choice.id == id)
        .expect("all stable Phase-3 bargain choices have definitions")
}

pub const MAX_ACT_TWO_SITES: usize = 4;
pub const MAX_ACT_TWO_ACTORS: usize = 4;
pub const MAX_ACT_TWO_REVIEW_CHOICES: usize = 4;
pub const MAX_ACT_TWO_INSTITUTIONAL_CHOICES: usize = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ActTwoSiteId {
    BreakwaterForum,
}

impl ActTwoSiteId {
    pub const fn key(self) -> &'static str {
        match self {
            Self::BreakwaterForum => "site.breakwater-forum",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ActTwoSiteDef {
    pub id: ActTwoSiteId,
    pub coord: Coord,
    pub label: &'static str,
    pub district_note: &'static str,
}

pub const BREAKWATER_FORUM: ActTwoSiteDef = ActTwoSiteDef {
    id: ActTwoSiteId::BreakwaterForum,
    coord: Coord::new(24, 14),
    label: "Breakwater Forum / Lineweight Arcade",
    district_note: "an ordinary-review hall where Tidegate's temporary settlement is audited after emergency pressure recedes",
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ActTwoActorId {
    MaraKeene,
}

impl ActTwoActorId {
    pub const ALL: [Self; 1] = [Self::MaraKeene];

    pub const fn key(self) -> &'static str {
        match self {
            Self::MaraKeene => "npc.mara-keene",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        match key.to_ascii_lowercase().as_str() {
            "mara" | "mara-keene" | "npc.mara-keene" => Some(Self::MaraKeene),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ActTwoActorDef {
    pub id: ActTwoActorId,
    pub name: &'static str,
    pub affiliation: CivicTendencyId,
    pub site: ActTwoSiteId,
    pub role: &'static str,
    pub motivation: &'static str,
    pub disagreement: &'static str,
}

pub const ACT_TWO_ACTORS: [ActTwoActorDef; 1] = [ActTwoActorDef {
    id: ActTwoActorId::MaraKeene,
    name: "Mara Keene",
    affiliation: CivicTendencyId::ReviewBench,
    site: ActTwoSiteId::BreakwaterForum,
    role: "Breakwater ordinary-review convenor",
    motivation: "Emergency settlements should leave an inspectable trail showing whose capacity was spent, which refusal rights survived, and which temporary permissions actually expired.",
    disagreement: "Mara rejects both pretending prior choices left no institutional residue and turning a successful emergency arrangement into a permanent constitutional template.",
}];

pub fn act_two_actor_definition(id: ActTwoActorId) -> &'static ActTwoActorDef {
    ACT_TWO_ACTORS
        .iter()
        .find(|definition| definition.id == id)
        .expect("all stable Act-II actor ids have definitions")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ActTwoAlignmentId {
    HarborLed,
    CharterLed,
}

impl ActTwoAlignmentId {
    pub const fn key(self) -> &'static str {
        match self {
            Self::HarborLed => "alignment.harbor-led",
            Self::CharterLed => "alignment.charter-led",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ActTwoReviewChoiceId {
    PublicAuditSunset,
    ReciprocalExitGuarantee,
}

impl ActTwoReviewChoiceId {
    pub const ALL: [Self; 2] = [Self::PublicAuditSunset, Self::ReciprocalExitGuarantee];

    pub const fn key(self) -> &'static str {
        match self {
            Self::PublicAuditSunset => "choice.public-audit-sunset",
            Self::ReciprocalExitGuarantee => "choice.reciprocal-exit-guarantee",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        match key.to_ascii_lowercase().as_str() {
            "audit"
            | "sunset"
            | "public-audit"
            | "public-audit-sunset"
            | "choice.public-audit-sunset" => Some(Self::PublicAuditSunset),
            "exit"
            | "reciprocal"
            | "exit-guarantee"
            | "reciprocal-exit-guarantee"
            | "choice.reciprocal-exit-guarantee" => Some(Self::ReciprocalExitGuarantee),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ActTwoReviewChoiceDef {
    pub id: ActTwoReviewChoiceId,
    pub label: &'static str,
    pub primary_tendency: CivicTendencyId,
    pub institutional_tendency: CivicTendencyId,
    pub reaction: &'static str,
}

pub const ACT_TWO_REVIEW_CHOICES: [ActTwoReviewChoiceDef; 2] = [
    ActTwoReviewChoiceDef {
        id: ActTwoReviewChoiceId::PublicAuditSunset,
        label: "Publish the Tidegate capacity ledger and require ordinary Review Bench sunset findings before any emergency mechanism can be reused.",
        primary_tendency: CivicTendencyId::HarborMutual,
        institutional_tendency: CivicTendencyId::ReviewBench,
        reaction: "Mara records a public audit mandate: collective bargaining evidence remains visible, while the emergency mechanism must justify itself again under ordinary review rather than inheriting permanent authority.",
    },
    ActTwoReviewChoiceDef {
        id: ActTwoReviewChoiceId::ReciprocalExitGuarantee,
        label: "Require every interoperable relief compact to preserve provider exit, participant refusal, and a common failover route before it can be renewed.",
        primary_tendency: CivicTendencyId::CharterLeague,
        institutional_tendency: CivicTendencyId::Meshwrights,
        reaction: "Mara records a reciprocal exit mandate: useful coordination survives, but neither provider membership nor the emergency compact becomes the only route through the shared protocol.",
    },
];

pub fn act_two_review_choice(id: ActTwoReviewChoiceId) -> &'static ActTwoReviewChoiceDef {
    ACT_TWO_REVIEW_CHOICES
        .iter()
        .find(|choice| choice.id == id)
        .expect("all stable Act-II review choices have definitions")
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ContentValidationError {
    Capacity(&'static str),
    DuplicateKey(&'static str),
    DuplicateCoordinate(Coord),
    EmptyText(&'static str),
    InvalidVoluntaryRefusal(ActOneContractId),
    DialogueShape,
    BranchShape(ActOneBranchId),
    PhaseThreeShape(&'static str),
    ActTwoShape(&'static str),
}

impl fmt::Display for ContentValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid campaign content: {self:?}")
    }
}

impl std::error::Error for ContentValidationError {}

pub fn validate_act_one_content() -> Result<(), ContentValidationError> {
    if ACT_ONE_SITES.len() > MAX_ACT_ONE_SITES {
        return Err(ContentValidationError::Capacity("sites"));
    }
    if NAMED_ACTORS.len() > MAX_ACT_ONE_ACTORS {
        return Err(ContentValidationError::Capacity("actors"));
    }
    if VOLUNTARY_CONTRACTS.len() > MAX_ACT_ONE_CONTRACTS {
        return Err(ContentValidationError::Capacity("contracts"));
    }
    if REGISTRY_DIALOGUE_CHOICES.len() > MAX_DIALOGUE_CHOICES {
        return Err(ContentValidationError::Capacity("dialogue choices"));
    }

    let mut keys = BTreeSet::new();
    let mut coords = BTreeSet::new();
    for site in ACT_ONE_SITES {
        if !keys.insert(site.id.key()) {
            return Err(ContentValidationError::DuplicateKey(site.id.key()));
        }
        if !coords.insert(site.coord) {
            return Err(ContentValidationError::DuplicateCoordinate(site.coord));
        }
        require_text("site label", site.label)?;
        require_text("district note", site.district_note)?;
    }
    for actor in NAMED_ACTORS {
        if !keys.insert(actor.id.key()) {
            return Err(ContentValidationError::DuplicateKey(actor.id.key()));
        }
        require_text("actor name", actor.name)?;
        require_text("actor role", actor.role)?;
        require_text("actor motivation", actor.motivation)?;
        require_text("actor disagreement", actor.disagreement)?;
    }
    for evidence in EVIDENCE_CONTENT {
        if !keys.insert(evidence.id.key()) {
            return Err(ContentValidationError::DuplicateKey(evidence.id.key()));
        }
        require_text("evidence provenance", evidence.provenance)?;
        require_text("evidence support", evidence.supports)?;
        require_text("evidence scope", evidence.does_not_establish)?;
    }
    for contract in VOLUNTARY_CONTRACTS {
        if !keys.insert(contract.id.key()) {
            return Err(ContentValidationError::DuplicateKey(contract.id.key()));
        }
        if !contract.refusal.preserves_unrelated_civic_access() {
            return Err(ContentValidationError::InvalidVoluntaryRefusal(contract.id));
        }
        require_text("contract title", contract.title)?;
        require_text("contract benefit", contract.service_or_benefit)?;
        require_text("contract signature meaning", contract.signature_meaning)?;
        require_text("contract contest path", contract.contest_path)?;
    }

    if !keys.insert(REGISTRY_DIALOGUE.id.key()) {
        return Err(ContentValidationError::DuplicateKey(
            REGISTRY_DIALOGUE.id.key(),
        ));
    }
    if REGISTRY_DIALOGUE.choices.is_empty()
        || REGISTRY_DIALOGUE.choices.len() > MAX_DIALOGUE_CHOICES
        || REGISTRY_DIALOGUE
            .choices
            .iter()
            .filter(|choice| choice.advances)
            .count()
            != 1
    {
        return Err(ContentValidationError::DialogueShape);
    }
    for choice in REGISTRY_DIALOGUE.choices {
        if !keys.insert(choice.id.key()) {
            return Err(ContentValidationError::DuplicateKey(choice.id.key()));
        }
        require_text("dialogue choice", choice.label)?;
        require_text("dialogue reaction", choice.reaction)?;
    }

    for branch in ACT_ONE_BRANCHES {
        if !keys.insert(branch.id.key()) {
            return Err(ContentValidationError::DuplicateKey(branch.id.key()));
        }
        if branch.effects.is_empty() || branch.effects.len() > MAX_BRANCH_EFFECTS {
            return Err(ContentValidationError::BranchShape(branch.id));
        }
        let mut tendencies = BTreeSet::new();
        for effect in branch.effects {
            if !tendencies.insert(effect.tendency) {
                return Err(ContentValidationError::BranchShape(branch.id));
            }
        }
        require_text("branch pitch", branch.pitch)?;
        require_text("branch tradeoff", branch.tradeoff)?;
        require_text("branch sequel seed", branch.sequel_seed)?;
    }

    Ok(())
}

pub fn validate_act_two_content() -> Result<(), ContentValidationError> {
    let sites = [BREAKWATER_FORUM];
    if sites.len() > MAX_ACT_TWO_SITES {
        return Err(ContentValidationError::Capacity("Act-II sites"));
    }
    if ACT_TWO_ACTORS.len() > MAX_ACT_TWO_ACTORS {
        return Err(ContentValidationError::Capacity("Act-II actors"));
    }
    if ACT_TWO_REVIEW_CHOICES.is_empty()
        || ACT_TWO_REVIEW_CHOICES.len() > MAX_ACT_TWO_REVIEW_CHOICES
    {
        return Err(ContentValidationError::ActTwoShape(
            "ordinary review needs bounded choices",
        ));
    }
    if ACT_TWO_INSTITUTIONAL_CHOICES.len() < 2
        || ACT_TWO_INSTITUTIONAL_CHOICES.len() > MAX_ACT_TWO_INSTITUTIONAL_CHOICES
    {
        return Err(ContentValidationError::ActTwoShape(
            "institutional branch needs at least two bounded choices",
        ));
    }

    let mut keys = BTreeSet::new();
    for site in sites {
        if !keys.insert(site.id.key()) {
            return Err(ContentValidationError::DuplicateKey(site.id.key()));
        }
        require_text("Act-II site label", site.label)?;
        require_text("Act-II district note", site.district_note)?;
    }
    for actor in ACT_TWO_ACTORS {
        if !keys.insert(actor.id.key()) {
            return Err(ContentValidationError::DuplicateKey(actor.id.key()));
        }
        if actor.site != ActTwoSiteId::BreakwaterForum {
            return Err(ContentValidationError::ActTwoShape(
                "Act-II actor must reference a stable site",
            ));
        }
        require_text("Act-II actor name", actor.name)?;
        require_text("Act-II actor role", actor.role)?;
        require_text("Act-II actor motivation", actor.motivation)?;
        require_text("Act-II actor disagreement", actor.disagreement)?;
    }
    for choice in ACT_TWO_REVIEW_CHOICES {
        if !keys.insert(choice.id.key()) {
            return Err(ContentValidationError::DuplicateKey(choice.id.key()));
        }
        if choice.primary_tendency == choice.institutional_tendency {
            return Err(ContentValidationError::ActTwoShape(
                "review choice must join two distinct civic tendencies",
            ));
        }
        require_text("Act-II review choice", choice.label)?;
        require_text("Act-II review reaction", choice.reaction)?;
    }
    require_text(
        "Act-II institutional conflict",
        ACT_TWO_INSTITUTIONAL_CONFLICT,
    )?;
    for choice in ACT_TWO_INSTITUTIONAL_CHOICES {
        if !keys.insert(choice.id.key()) {
            return Err(ContentValidationError::DuplicateKey(choice.id.key()));
        }
        if choice.primary_tendency == choice.institutional_tendency
            || choice.appeal_scope == 0
            || !choice.voluntary_exit_guarantee
        {
            return Err(ContentValidationError::ActTwoShape(
                "institutional choice must preserve distinct constituencies, bounded review, and meaningful exit",
            ));
        }
        require_text("Act-II institutional choice", choice.label)?;
        require_text("Act-II institutional consequence", choice.consequence)?;
    }
    if ACT_TWO_HANDOFF_DECISIONS.len()
        != ActTwoInstitutionalChoiceId::ALL.len() * ActTwoHandoffDispositionId::ALL.len()
    {
        return Err(ContentValidationError::ActTwoShape(
            "credential handoff must define both dispositions for both institutional designs",
        ));
    }
    require_text(
        "Act-II credential handoff case",
        ACT_TWO_CREDENTIAL_HANDOFF_CASE,
    )?;
    let mut handoff_pairs = BTreeSet::new();
    let mut handoff_mechanisms = BTreeSet::new();
    for decision in ACT_TWO_HANDOFF_DECISIONS {
        if !handoff_pairs.insert((decision.institutional_choice, decision.disposition))
            || !handoff_mechanisms.insert(decision.mechanism)
        {
            return Err(ContentValidationError::ActTwoShape(
                "credential handoff decisions need unique choice/disposition pairs and mechanisms",
            ));
        }
        if decision.appeal_scope_cost > 1
            || decision.emergency_authority_cost > 1
            || decision.institutional_capacity_cost > 1
        {
            return Err(ContentValidationError::ActTwoShape(
                "credential handoff costs must remain one-case bounded",
            ));
        }
        if decision.institutional_choice == ActTwoInstitutionalChoiceId::ReciprocalCredentialExit
            && decision.emergency_authority_cost != 0
        {
            return Err(ContentValidationError::ActTwoShape(
                "reciprocal exit cannot manufacture unilateral emergency authority",
            ));
        }
        require_text("Act-II handoff consequence", decision.consequence)?;
    }

    require_text(
        "Act-II implementation-day case",
        ACT_TWO_IMPLEMENTATION_DAY_CASE,
    )?;
    let mut implementation_pairs = BTreeSet::new();
    let mut implementation_aftermaths = BTreeSet::new();
    for decision in ACT_TWO_IMPLEMENTATION_DECISIONS {
        if !implementation_pairs.insert((decision.aftermath_service_state, decision.operation)) {
            return Err(ContentValidationError::ActTwoShape(
                "implementation-day decisions need unique aftermath/operation pairs",
            ));
        }
        implementation_aftermaths.insert(decision.aftermath_service_state);
        if decision.appeal_scope_cost > 1 || decision.institutional_capacity_cost > 1 {
            return Err(ContentValidationError::ActTwoShape(
                "implementation-day costs must remain one-case bounded",
            ));
        }
        if !matches!(
            decision.location,
            LocationRef::HarborStudyCell | LocationRef::ActOne(ActOneSiteId::RegistryAnnex)
        ) {
            return Err(ContentValidationError::ActTwoShape(
                "Relay-17 implementation day must reuse Harbor Study Cell or Registry Annex",
            ));
        }
        require_text("Act-II implementation route", decision.route_label)?;
        require_text("Act-II implementation consequence", decision.consequence)?;
    }
    if implementation_aftermaths.len() != ActTwoAftermathServiceId::ALL.len() {
        return Err(ContentValidationError::ActTwoShape(
            "every qualified Phase-8 aftermath must have an implementation-day operation",
        ));
    }
    Ok(())
}

pub fn validate_phase_three_content() -> Result<(), ContentValidationError> {
    require_text("Phase-3 site label", TIDEGATE_SWITCHYARD.label)?;
    require_text("Phase-3 district note", TIDEGATE_SWITCHYARD.district_note)?;
    if POST_ACT_ONE_ACTORS.len() > MAX_POST_ACT_ONE_ACTORS {
        return Err(ContentValidationError::Capacity("Phase-3 actors"));
    }
    let mut actor_names = BTreeSet::new();
    let mut actor_keys = BTreeSet::new();
    for actor in POST_ACT_ONE_ACTORS {
        if !actor_names.insert(actor.name) || !actor_keys.insert(actor.id.key()) {
            return Err(ContentValidationError::PhaseThreeShape("duplicate actor"));
        }
        require_text("Phase-3 actor role", actor.role)?;
        require_text("Phase-3 actor motivation", actor.motivation)?;
        require_text("Phase-3 actor disagreement", actor.disagreement)?;
    }
    for evidence in PHASE_THREE_EVIDENCE {
        require_text("Phase-3 evidence provenance", evidence.provenance)?;
        require_text("Phase-3 evidence support", evidence.supports)?;
        require_text("Phase-3 evidence scope", evidence.does_not_establish)?;
    }
    require_text("Phase-3 scope claim", PHASE_THREE_SCOPE_DIALOGUE.claim)?;
    require_text("Phase-3 scope prompt", PHASE_THREE_SCOPE_DIALOGUE.prompt)?;
    if PHASE_THREE_SCOPE_DIALOGUE.premises.is_empty()
        || PHASE_THREE_SCOPE_DIALOGUE.evidence.is_empty()
    {
        return Err(ContentValidationError::PhaseThreeShape(
            "scope dialogue needs premises and evidence",
        ));
    }
    for choice in PHASE_THREE_SCOPE_CHOICES {
        require_text("Phase-3 scope choice", choice.label)?;
        require_text("Phase-3 scope reaction", choice.reaction)?;
    }
    if PHASE_THREE_SCOPE_CHOICES.len() > MAX_PHASE_THREE_SCOPE_CHOICES
        || PHASE_THREE_SCOPE_CHOICES
            .iter()
            .filter(|choice| choice.advances)
            .count()
            != 1
    {
        return Err(ContentValidationError::PhaseThreeShape(
            "scope dialogue must have exactly one advancing distinction",
        ));
    }
    require_text("Phase-3 bargain claim", PHASE_THREE_BARGAIN_DIALOGUE.claim)?;
    require_text(
        "Phase-3 bargain prompt",
        PHASE_THREE_BARGAIN_DIALOGUE.prompt,
    )?;
    if PHASE_THREE_BARGAIN_DIALOGUE.premises.is_empty()
        || PHASE_THREE_BARGAIN_DIALOGUE.evidence.is_empty()
    {
        return Err(ContentValidationError::PhaseThreeShape(
            "bargain dialogue needs premises and evidence",
        ));
    }
    for choice in PHASE_THREE_BARGAIN_CHOICES {
        require_text("Phase-3 bargain choice", choice.label)?;
        require_text("Phase-3 bargain reaction", choice.reaction)?;
    }
    if PHASE_THREE_BARGAIN_CHOICES.len() > MAX_PHASE_THREE_BARGAIN_CHOICES
        || PHASE_THREE_BARGAIN_CHOICES
            .iter()
            .filter(|choice| choice.resolution.is_some())
            .count()
            != 2
    {
        return Err(ContentValidationError::PhaseThreeShape(
            "bargain dialogue must have exactly two defensible resolutions",
        ));
    }
    let resolutions: BTreeSet<PhaseThreeResolutionId> = PHASE_THREE_BARGAIN_CHOICES
        .iter()
        .filter_map(|choice| choice.resolution)
        .collect();
    if resolutions.len() != PHASE_THREE_RESOLUTIONS.len() {
        return Err(ContentValidationError::PhaseThreeShape(
            "bargain resolutions must be unique and complete",
        ));
    }
    for resolution in PHASE_THREE_RESOLUTIONS {
        require_text("Phase-3 resolution title", resolution.title)?;
        require_text("Phase-3 material tradeoff", resolution.material_tradeoff)?;
        require_text(
            "Phase-3 responsibility limit",
            resolution.responsibility_limit,
        )?;
        if resolution.relief_capacity > MAX_PHASE_THREE_BOUND
            || resolution.collective_action_window > MAX_PHASE_THREE_BOUND
            || resolution.temporary_exception_ticks > MAX_PHASE_THREE_BOUND
        {
            return Err(ContentValidationError::PhaseThreeShape(
                "resolution counters exceed bounded Phase-3 range",
            ));
        }
    }
    Ok(())
}

fn require_text(label: &'static str, value: &str) -> Result<(), ContentValidationError> {
    if value.trim().is_empty() {
        Err(ContentValidationError::EmptyText(label))
    } else {
        Ok(())
    }
}
