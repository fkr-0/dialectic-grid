use crate::campaign::{
    ArgumentId, CampaignContractId, EvidenceId, InferenceVerdict, VoluntaryContractDecision,
};
use crate::campaign_content::{
    ActOneBranchId, ActOneContractId, ActTwoActorId, ActTwoCivicConsequenceOperationId,
    ActTwoCivicDocketOperationId, ActTwoCivicSynthesisOperationId, ActTwoCivicWatchOperationId,
    ActTwoCounterpartyResponseId, ActTwoDownstreamOperationId, ActTwoHandoffDispositionId,
    ActTwoHearingRemedyId, ActTwoImplementationOperationId, ActTwoInstitutionalChoiceId,
    ActTwoLaborSettlementOperationId, ActTwoPublicAnnotationOperationId,
    ActTwoPublicAnswerabilityOperationId, ActTwoPublicNoticeOperationId,
    ActTwoPublicReasoningOperationId, ActTwoPublicResourceOperationId, ActTwoReviewChoiceId,
    DialogueChoiceId, NamedActorId, PhaseThreeBargainChoiceId, PhaseThreeScopeChoiceId,
    PostActOneActorId,
};
use crate::governance::{ProposalId, RuleChange, VoteChoice};
use crate::knowledge::{KnowledgeTopic, QuestId};
use crate::world::{Coord, StampId};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Command {
    Help,
    Render,
    Quit,
    Move(i32, i32),
    Builder(Option<bool>),
    SelectMaterial(String),
    Put(Coord),
    Remove(Coord),
    Line(Coord, Coord),
    Rectangle(Coord, Coord, bool),
    FloodFill(Coord),
    Stamp(StampId, Coord),
    Events,
    Rules,
    Pulse,
    Objectives,
    Inventory,
    SessionInfo,
    Districts,
    Hazards,
    Encounters,
    Tutorial,
    Topics,
    Focus(KnowledgeTopic),
    Curriculum,
    Mastery,
    Nearby,
    Interact,
    Visit,
    UseEntity(String),
    InteractionEvents,
    Quests,
    StartQuest(QuestId),
    Answer { response: String, confidence: u8 },
    Review,
    Progress,
    LearningEvents,
    Proposals,
    Propose(RuleChange),
    Vote(ProposalId, VoteChoice),
    Resolve(ProposalId),
    CampaignSummary,
    CampaignSites,
    CampaignPeople,
    CampaignCompacts,
    CampaignTalk(NamedActorId),
    CampaignPostTalk(PostActOneActorId),
    CampaignActTwoTalk(ActTwoActorId),
    CampaignDialogue(DialogueChoiceId),
    CampaignPhaseThreeScope(PhaseThreeScopeChoiceId),
    CampaignPhaseThreeBargain(PhaseThreeBargainChoiceId),
    CampaignActTwoReview(ActTwoReviewChoiceId),
    CampaignActTwoInstitutionalDecision(ActTwoInstitutionalChoiceId),
    CampaignActTwoHandoff(ActTwoHandoffDispositionId),
    CampaignActTwoHearing(ActTwoHearingRemedyId),
    CampaignActTwoImplementation(ActTwoImplementationOperationId),
    CampaignActTwoCounterpartyReliance(ActTwoCounterpartyResponseId),
    CampaignActTwoDownstreamObligation(ActTwoDownstreamOperationId),
    CampaignActTwoCivicConsequence(ActTwoCivicConsequenceOperationId),
    CampaignActTwoLaborSettlement(ActTwoLaborSettlementOperationId),
    CampaignActTwoPublicResource(ActTwoPublicResourceOperationId),
    CampaignActTwoCivicDocket(ActTwoCivicDocketOperationId),
    CampaignActTwoPublicNotice(ActTwoPublicNoticeOperationId),
    CampaignActTwoCivicWatch(ActTwoCivicWatchOperationId),
    CampaignActTwoPublicAnnotation(ActTwoPublicAnnotationOperationId),
    CampaignActTwoPublicReasoning(ActTwoPublicReasoningOperationId),
    CampaignActTwoPublicAnswerability(ActTwoPublicAnswerabilityOperationId),
    CampaignActTwoCivicSynthesis(ActTwoCivicSynthesisOperationId),
    VoluntaryContractInspect(ActOneContractId),
    VoluntaryContractDecide(ActOneContractId, VoluntaryContractDecision),
    CampaignBranch(ActOneBranchId),
    ContractInspect(CampaignContractId),
    ContractSign(CampaignContractId),
    CampaignReason(ArgumentId, InferenceVerdict),
    EvidenceSummary,
    EvidenceVerify(EvidenceId),
    CivicPresent(EvidenceId),
    Factions,
}

impl Command {
    pub const fn observer_safe(&self) -> bool {
        matches!(
            self,
            Self::Help
                | Self::Render
                | Self::Quit
                | Self::Move(_, _)
                | Self::Events
                | Self::Rules
                | Self::Pulse
                | Self::Objectives
                | Self::Inventory
                | Self::SessionInfo
                | Self::Districts
                | Self::Hazards
                | Self::Encounters
                | Self::Tutorial
                | Self::Topics
                | Self::Curriculum
                | Self::Mastery
                | Self::Nearby
                | Self::InteractionEvents
                | Self::Quests
                | Self::Review
                | Self::Progress
                | Self::LearningEvents
                | Self::Proposals
                | Self::CampaignSummary
                | Self::CampaignSites
                | Self::CampaignPeople
                | Self::CampaignCompacts
                | Self::VoluntaryContractInspect(_)
                | Self::ContractInspect(_)
                | Self::EvidenceSummary
                | Self::Factions
        )
    }
}

fn parse_answer(parts: &[&str]) -> Result<Command, String> {
    let mut confidence = 50_u8;
    let mut response = Vec::new();
    for part in parts.iter().skip(1) {
        let lower = part.to_ascii_lowercase();
        if let Some(raw) = lower
            .strip_prefix("confidence=")
            .or_else(|| lower.strip_prefix("conf="))
        {
            confidence = raw
                .parse::<u8>()
                .map_err(|_| "confidence must be an integer 0..=100".to_string())?;
            if confidence > 100 {
                return Err("confidence must be 0..=100".into());
            }
        } else {
            response.push(*part);
        }
    }
    if response.is_empty() {
        return Err("usage: answer <response> [confidence=N]".into());
    }
    Ok(Command::Answer {
        response: response.join(" "),
        confidence,
    })
}

pub fn parse(input: &str) -> Result<Command, String> {
    let parts: Vec<&str> = input.split_whitespace().collect();
    let Some(head) = parts.first().map(|part| part.to_ascii_lowercase()) else {
        return Ok(Command::Render);
    };

    match head.as_str() {
        "help" | "?" => Ok(Command::Help),
        "render" | "look" | "l" => Ok(Command::Render),
        "quit" | "exit" | "q" => Ok(Command::Quit),
        "w" | "north" | "n" => Ok(Command::Move(0, -1)),
        "s" | "south" => Ok(Command::Move(0, 1)),
        "a" | "west" => Ok(Command::Move(-1, 0)),
        "d" | "east" | "e" => Ok(Command::Move(1, 0)),
        "build" | "builder" => match parts.get(1).map(|value| value.to_ascii_lowercase()) {
            None => Ok(Command::Builder(None)),
            Some(value) if value == "on" => Ok(Command::Builder(Some(true))),
            Some(value) if value == "off" => Ok(Command::Builder(Some(false))),
            _ => Err("usage: build [on|off]".into()),
        },
        "mat" | "material" => parts
            .get(1)
            .map(|value| Command::SelectMaterial((*value).to_string()))
            .ok_or_else(|| "usage: mat <material-key>".into()),
        "put" | "place" => Ok(Command::Put(coord(&parts, 1)?)),
        "rm" | "remove" | "erase" => Ok(Command::Remove(coord(&parts, 1)?)),
        "line" => Ok(Command::Line(coord(&parts, 1)?, coord(&parts, 3)?)),
        "rect" => Ok(Command::Rectangle(
            coord(&parts, 1)?,
            coord(&parts, 3)?,
            parts.get(5).is_some_and(|value| {
                value.eq_ignore_ascii_case("fill") || value.eq_ignore_ascii_case("filled")
            }),
        )),
        "fill" => Ok(Command::FloodFill(coord(&parts, 1)?)),
        "stamp" => {
            let stamp_key = parts
                .get(1)
                .ok_or_else(|| "usage: stamp <cypher|nook|trust> <x> <y>".to_string())?;
            let stamp = StampId::from_key(stamp_key)
                .ok_or_else(|| format!("unknown stamp '{stamp_key}'"))?;
            Ok(Command::Stamp(stamp, coord(&parts, 2)?))
        }
        "events" | "log" => Ok(Command::Events),
        "rules" => Ok(Command::Rules),
        "pulse" | "ambient" | "time" => Ok(Command::Pulse),
        "objectives" | "objective" | "route" => Ok(Command::Objectives),
        "inventory" | "inv" | "resources" => Ok(Command::Inventory),
        "whoami" | "session" => Ok(Command::SessionInfo),
        "districts" | "district" | "zones" => Ok(Command::Districts),
        "hazards" | "hazard" | "danger" => Ok(Command::Hazards),
        "encounters" | "encounter" | "signals" | "roam" => Ok(Command::Encounters),
        "tutorial" | "guide" | "hint" => Ok(Command::Tutorial),
        "topics" | "knowledge" => Ok(Command::Topics),
        "curriculum" | "syllabus" => Ok(Command::Curriculum),
        "mastery" | "mastery-graph" => Ok(Command::Mastery),
        "nearby" | "entities" => Ok(Command::Nearby),
        "visit" | "inspect-site" => Ok(Command::Visit),
        "interact" | "use" => match parts.get(1) {
            Some(entity) => Ok(Command::UseEntity((*entity).to_string())),
            None => Ok(Command::Interact),
        },
        "interactlog" | "interaction-events" => Ok(Command::InteractionEvents),
        "focus" | "study" => {
            let key = parts
                .get(1)
                .ok_or_else(|| "usage: focus <pubkey|rsa|elgamal|institutional>".to_string())?;
            KnowledgeTopic::from_key(key)
                .map(Command::Focus)
                .ok_or_else(|| format!("unknown knowledge topic '{key}'"))
        }
        "quests" | "questlog" => Ok(Command::Quests),
        "quest" => {
            let key = parts
                .get(1)
                .ok_or_else(|| "usage: quest <rsa|elgamal|synthesis|institutional>".to_string())?;
            QuestId::from_key(key)
                .map(Command::StartQuest)
                .ok_or_else(|| format!("unknown quest '{key}'"))
        }
        "answer" | "ans" => parse_answer(&parts),
        "review" | "reviews" | "schedule" => Ok(Command::Review),
        "progress" | "xp" => Ok(Command::Progress),
        "learnlog" | "learning-events" => Ok(Command::LearningEvents),
        "proposals" | "polls" => Ok(Command::Proposals),
        "propose" => {
            let rule = parts
                .get(1)
                .ok_or_else(|| "usage: propose <rule> <value>".to_string())?;
            let value = parts
                .get(2)
                .ok_or_else(|| "usage: propose <rule> <value>".to_string())?;
            RuleChange::parse(rule, value)
                .map(Command::Propose)
                .map_err(|error| error.to_string())
        }
        "vote" => {
            let id = proposal_id(&parts, 1)?;
            let choice = parts
                .get(2)
                .and_then(|value| VoteChoice::from_key(value))
                .ok_or_else(|| "usage: vote <proposal-id> <yes|no|abstain>".to_string())?;
            Ok(Command::Vote(id, choice))
        }
        "resolve" | "tally" => Ok(Command::Resolve(proposal_id(&parts, 1)?)),
        "story" | "campaign" => match parts.get(1).map(|value| value.to_ascii_lowercase()) {
            None => Ok(Command::CampaignSummary),
            Some(value) if value == "sites" || value == "locations" => Ok(Command::CampaignSites),
            Some(value) if value == "people" || value == "actors" => Ok(Command::CampaignPeople),
            Some(value) if value == "compacts" || value == "contracts" => {
                Ok(Command::CampaignCompacts)
            }
            _ => Err("usage: story [sites|people|compacts]".into()),
        },
        "talk" => {
            let key = parts
                .get(1)
                .ok_or_else(|| "usage: talk <mira|imani|sable|jun|rafi|tamsin|nia>".to_string())?;
            if let Some(actor) = NamedActorId::from_key(key) {
                Ok(Command::CampaignTalk(actor))
            } else {
                PostActOneActorId::from_key(key)
                    .map(Command::CampaignPostTalk)
                    .or_else(|| ActTwoActorId::from_key(key).map(Command::CampaignActTwoTalk))
                    .ok_or_else(|| format!("unknown campaign actor '{key}'"))
            }
        }
        "challenge" | "dialogue" => {
            let node = parts
                .get(1)
                .ok_or_else(|| "usage: challenge <registry|exception> <choice>".to_string())?;
            let key = parts
                .get(2)
                .ok_or_else(|| "usage: challenge <registry|exception> <choice>".to_string())?;
            if node.eq_ignore_ascii_case("registry") {
                DialogueChoiceId::from_key(key)
                    .map(Command::CampaignDialogue)
                    .ok_or_else(|| format!("unknown Registry argument choice '{key}'"))
            } else if node.eq_ignore_ascii_case("exception")
                || node.eq_ignore_ascii_case("emergency")
                || node.eq_ignore_ascii_case("tidegate")
            {
                PhaseThreeScopeChoiceId::from_key(key)
                    .map(Command::CampaignPhaseThreeScope)
                    .ok_or_else(|| format!("unknown Tidegate scope choice '{key}'"))
            } else {
                Err("usage: challenge <registry|exception> <choice>".into())
            }
        }
        "settle" | "bargain" => {
            let (node, key) = match (parts.get(1), parts.get(2)) {
                (Some(node), Some(key)) => (*node, *key),
                (Some(key), None) => ("tidegate", *key),
                _ => return Err("usage: settle [tidegate] <reserve|waiver|permanent>".into()),
            };
            if !node.eq_ignore_ascii_case("tidegate") {
                return Err("usage: settle [tidegate] <reserve|waiver|permanent>".into());
            }
            PhaseThreeBargainChoiceId::from_key(key)
                .map(Command::CampaignPhaseThreeBargain)
                .ok_or_else(|| format!("unknown Tidegate bargain choice '{key}'"))
        }
        "mandate" => {
            let (node, key) = match (parts.get(1), parts.get(2)) {
                (Some(node), Some(key)) => (*node, *key),
                (Some(key), None) => ("breakwater", *key),
                _ => return Err("usage: mandate [breakwater] <audit|exit>".into()),
            };
            if !node.eq_ignore_ascii_case("breakwater") {
                return Err("usage: mandate [breakwater] <audit|exit>".into());
            }
            ActTwoReviewChoiceId::from_key(key)
                .map(Command::CampaignActTwoReview)
                .ok_or_else(|| format!("unknown Breakwater review choice '{key}'"))
        }
        "institution" | "redesign" => {
            let (node, key) = match (parts.get(1), parts.get(2)) {
                (Some(node), Some(key)) => (*node, *key),
                (Some(key), None) => ("registry", *key),
                _ => return Err("usage: institution [registry] <appeal|exit>".into()),
            };
            if !node.eq_ignore_ascii_case("registry") {
                return Err("usage: institution [registry] <appeal|exit>".into());
            }
            ActTwoInstitutionalChoiceId::from_key(key)
                .map(Command::CampaignActTwoInstitutionalDecision)
                .ok_or_else(|| format!("unknown institutional design choice '{key}'"))
        }
        "handoff" => {
            let key = parts
                .get(1)
                .ok_or_else(|| "usage: handoff <continuity|boundary>".to_string())?;
            ActTwoHandoffDispositionId::from_key(key)
                .map(Command::CampaignActTwoHandoff)
                .ok_or_else(|| format!("unknown credential handoff disposition '{key}'"))
        }
        "hearing" | "remedy" => {
            let key = parts
                .get(1)
                .ok_or_else(|| "usage: hearing <reviewed|recovery>".to_string())?;
            ActTwoHearingRemedyId::from_key(key)
                .map(Command::CampaignActTwoHearing)
                .ok_or_else(|| format!("unknown accountability hearing remedy '{key}'"))
        }
        "relay" | "implementation" => {
            let key = parts
                .get(1)
                .ok_or_else(|| "usage: relay <fulfill|recover>".to_string())?;
            ActTwoImplementationOperationId::from_key(key)
                .map(Command::CampaignActTwoImplementation)
                .ok_or_else(|| format!("unknown Relay-17 implementation operation '{key}'"))
        }
        "counterparty" | "reliance" => {
            let key = parts
                .get(1)
                .ok_or_else(|| "usage: counterparty <rely|decline>".to_string())?;
            ActTwoCounterpartyResponseId::from_key(key)
                .map(Command::CampaignActTwoCounterpartyReliance)
                .ok_or_else(|| format!("unknown Relay-17 counterparty response '{key}'"))
        }
        "harbor" | "downstream" => {
            let key = parts
                .get(1)
                .ok_or_else(|| "usage: harbor <coordinate|reroute>".to_string())?;
            ActTwoDownstreamOperationId::from_key(key)
                .map(Command::CampaignActTwoDownstreamObligation)
                .ok_or_else(|| format!("unknown Harbor downstream operation '{key}'"))
        }
        "interop" | "civic-settlement" => {
            let key = parts
                .get(1)
                .ok_or_else(|| "usage: interop <route|record>".to_string())?;
            ActTwoCivicConsequenceOperationId::from_key(key)
                .map(Command::CampaignActTwoCivicConsequence)
                .ok_or_else(|| format!("unknown Tidegate civic-settlement operation '{key}'"))
        }
        "labor" | "shift" | "loading" => {
            let key = parts
                .get(1)
                .ok_or_else(|| "usage: labor <staff|record>".to_string())?;
            ActTwoLaborSettlementOperationId::from_key(key)
                .map(Command::CampaignActTwoLaborSettlement)
                .ok_or_else(|| format!("unknown Tidegate labor-settlement operation '{key}'"))
        }
        "public" | "public-resource" | "public-queue" => {
            let key = parts
                .get(1)
                .ok_or_else(|| "usage: public <allocate|record>".to_string())?;
            ActTwoPublicResourceOperationId::from_key(key)
                .map(Command::CampaignActTwoPublicResource)
                .ok_or_else(|| format!("unknown Breakwater public-resource operation '{key}'"))
        }
        "docket" | "civic-docket" | "registry-docket" => {
            let key = parts
                .get(1)
                .ok_or_else(|| "usage: docket <admit|record>".to_string())?;
            ActTwoCivicDocketOperationId::from_key(key)
                .map(Command::CampaignActTwoCivicDocket)
                .ok_or_else(|| format!("unknown Registry civic-docket operation '{key}'"))
        }
        "notice" | "public-notice" | "audit-index" => {
            let key = parts
                .get(1)
                .ok_or_else(|| "usage: notice <review|index>".to_string())?;
            ActTwoPublicNoticeOperationId::from_key(key)
                .map(Command::CampaignActTwoPublicNotice)
                .ok_or_else(|| format!("unknown Public Key Lab publication operation '{key}'"))
        }
        "watch" | "civic-watch" | "bulletin" => {
            let key = parts
                .get(1)
                .ok_or_else(|| "usage: watch <review|index>".to_string())?;
            ActTwoCivicWatchOperationId::from_key(key)
                .map(Command::CampaignActTwoCivicWatch)
                .ok_or_else(|| format!("unknown Harbor civic-watch operation '{key}'"))
        }
        "annotate" | "public-annotation" | "reply" => {
            let key = parts
                .get(1)
                .ok_or_else(|| "usage: annotate <review|index>".to_string())?;
            ActTwoPublicAnnotationOperationId::from_key(key)
                .map(Command::CampaignActTwoPublicAnnotation)
                .ok_or_else(|| format!("unknown Charter public-annotation operation '{key}'"))
        }
        "acknowledge" | "public-reasoning" | "reasoning-register" => {
            let key = parts
                .get(1)
                .ok_or_else(|| "usage: acknowledge <review|dissent>".to_string())?;
            ActTwoPublicReasoningOperationId::from_key(key)
                .map(Command::CampaignActTwoPublicReasoning)
                .ok_or_else(|| format!("unknown Tidegate public-reasoning operation '{key}'"))
        }
        "dissent-register" => Ok(Command::CampaignActTwoPublicReasoning(
            ActTwoPublicReasoningOperationId::RegisterDissent,
        )),
        "answerability" | "deliberative-response" => {
            let key = parts
                .get(1)
                .ok_or_else(|| "usage: answerability <review|dissent>".to_string())?;
            ActTwoPublicAnswerabilityOperationId::from_key(key)
                .map(Command::CampaignActTwoPublicAnswerability)
                .ok_or_else(|| format!("unknown Harbor public-answerability operation '{key}'"))
        }
        "civic-memory" => {
            if parts.len() != 1 {
                return Err("usage: civic-memory".to_string());
            }
            Ok(Command::CampaignActTwoPublicAnswerability(
                ActTwoPublicAnswerabilityOperationId::PreserveDissentMemory,
            ))
        }
        "synthesize" | "civic-synthesis" | "public-teaching" => {
            let key = parts
                .get(1)
                .ok_or_else(|| "usage: synthesize <review|dissent>".to_string())?;
            ActTwoCivicSynthesisOperationId::from_key(key)
                .map(Command::CampaignActTwoCivicSynthesis)
                .ok_or_else(|| format!("unknown Breakwater civic-synthesis operation '{key}'"))
        }
        "compact" | "counter-contract" => {
            let Some(action_or_id) = parts.get(1) else {
                return Err(
                    "usage: compact <night-loop-pass|mutual-appeal-compact> | compact <accept|refuse> <id>"
                        .into(),
                );
            };
            if let Some(decision) = VoluntaryContractDecision::from_key(action_or_id) {
                let key = parts.get(2).ok_or_else(|| {
                    "usage: compact <accept|refuse> <night-loop-pass|mutual-appeal-compact>"
                        .to_string()
                })?;
                ActOneContractId::from_key(key)
                    .map(|contract| Command::VoluntaryContractDecide(contract, decision))
                    .ok_or_else(|| format!("unknown voluntary contract '{key}'"))
            } else {
                ActOneContractId::from_key(action_or_id)
                    .map(Command::VoluntaryContractInspect)
                    .ok_or_else(|| format!("unknown voluntary contract '{action_or_id}'"))
            }
        }
        "branch" | "coalition" => {
            let key = parts
                .get(1)
                .ok_or_else(|| "usage: branch <harbor|charter>".to_string())?;
            ActOneBranchId::from_key(key)
                .map(Command::CampaignBranch)
                .ok_or_else(|| format!("unknown Act-I branch '{key}'"))
        }
        "contract" | "contracts" => {
            let Some(action_or_id) = parts.get(1) else {
                return Err("usage: contract <access-01> | contract sign <access-01>".into());
            };
            if action_or_id.eq_ignore_ascii_case("sign") {
                let key = parts
                    .get(2)
                    .ok_or_else(|| "usage: contract sign <access-01>".to_string())?;
                CampaignContractId::from_key(key)
                    .map(Command::ContractSign)
                    .ok_or_else(|| format!("unknown campaign contract '{key}'"))
            } else {
                CampaignContractId::from_key(action_or_id)
                    .map(Command::ContractInspect)
                    .ok_or_else(|| format!("unknown campaign contract '{action_or_id}'"))
            }
        }
        "reason" | "argue" => {
            let argument = parts
                .get(1)
                .and_then(|key| ArgumentId::from_key(key))
                .ok_or_else(|| "usage: reason <signature-consent> <valid|invalid>".to_string())?;
            let verdict = parts
                .get(2)
                .and_then(|key| InferenceVerdict::from_key(key))
                .ok_or_else(|| "usage: reason <signature-consent> <valid|invalid>".to_string())?;
            Ok(Command::CampaignReason(argument, verdict))
        }
        "evidence" => match parts.get(1) {
            None => Ok(Command::EvidenceSummary),
            Some(action) if action.eq_ignore_ascii_case("verify") => {
                let key = parts
                    .get(2)
                    .ok_or_else(|| "usage: evidence verify <exception-07>".to_string())?;
                EvidenceId::from_key(key)
                    .map(Command::EvidenceVerify)
                    .ok_or_else(|| format!("unknown campaign evidence '{key}'"))
            }
            _ => Err("usage: evidence [verify <exception-07>]".into()),
        },
        "verify" => {
            let key = parts
                .get(1)
                .ok_or_else(|| "usage: verify <exception-07>".to_string())?;
            EvidenceId::from_key(key)
                .map(Command::EvidenceVerify)
                .ok_or_else(|| format!("unknown campaign evidence '{key}'"))
        }
        "civic" => {
            if !parts
                .get(1)
                .is_some_and(|value| value.eq_ignore_ascii_case("present"))
            {
                return Err("usage: civic present <exception-07>".into());
            }
            let key = parts
                .get(2)
                .ok_or_else(|| "usage: civic present <exception-07>".to_string())?;
            EvidenceId::from_key(key)
                .map(Command::CivicPresent)
                .ok_or_else(|| format!("unknown campaign evidence '{key}'"))
        }
        "factions" | "allies" => Ok(Command::Factions),
        _ => Err(format!("unknown command '{head}'; type help")),
    }
}

fn proposal_id(parts: &[&str], offset: usize) -> Result<ProposalId, String> {
    parts
        .get(offset)
        .ok_or_else(|| "missing proposal id".to_string())?
        .parse::<u64>()
        .map(ProposalId)
        .map_err(|_| "proposal id must be an integer".to_string())
}

fn coord(parts: &[&str], offset: usize) -> Result<Coord, String> {
    let x = parts
        .get(offset)
        .ok_or_else(|| "missing x coordinate".to_string())?
        .parse::<i32>()
        .map_err(|_| "x coordinate must be an integer".to_string())?;
    let y = parts
        .get(offset + 1)
        .ok_or_else(|| "missing y coordinate".to_string())?
        .parse::<i32>()
        .map_err(|_| "y coordinate must be an integer".to_string())?;
    Ok(Coord::new(x, y))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_rectangle_fill() {
        assert_eq!(
            parse("rect 2 3 8 9 fill").unwrap(),
            Command::Rectangle(Coord::new(2, 3), Coord::new(8, 9), true)
        );
    }

    #[test]
    fn rejects_bad_coordinate() {
        assert!(parse("put nope 4").is_err());
    }

    #[test]
    fn parses_governance_commands() {
        assert_eq!(
            parse("propose max-edit 12").unwrap(),
            Command::Propose(RuleChange::MaxEditCells(12))
        );
        assert_eq!(
            parse("vote 7 yes").unwrap(),
            Command::Vote(ProposalId(7), VoteChoice::Yes)
        );
        assert_eq!(parse("resolve 7").unwrap(), Command::Resolve(ProposalId(7)));
    }

    #[test]
    fn parses_semantic_entity_commands_without_breaking_bare_interact() {
        assert_eq!(parse("mastery").unwrap(), Command::Mastery);
        assert_eq!(parse("nearby").unwrap(), Command::Nearby);
        assert_eq!(parse("interact").unwrap(), Command::Interact);
        assert_eq!(parse("use").unwrap(), Command::Interact);
        assert_eq!(
            parse("use keeper.switchboard").unwrap(),
            Command::UseEntity("keeper.switchboard".into())
        );
        assert_eq!(parse("interactlog").unwrap(), Command::InteractionEvents);
    }

    #[test]
    fn parses_public_key_crypto_focus() {
        assert_eq!(
            parse("focus rsa").unwrap(),
            Command::Focus(KnowledgeTopic::Rsa)
        );
        assert_eq!(
            parse("study el-gamal").unwrap(),
            Command::Focus(KnowledgeTopic::ElGamal)
        );
    }

    #[test]
    fn parses_crypto_quest_answers_with_confidence() {
        assert_eq!(
            parse("quest rsa").unwrap(),
            Command::StartQuest(QuestId::RsaWorkshop)
        );
        assert_eq!(
            parse("answer 55 40 27 confidence=82").unwrap(),
            Command::Answer {
                response: "55 40 27".into(),
                confidence: 82,
            }
        );
        assert!(parse("answer 55 conf=101").is_err());
        assert_eq!(
            parse("quest synthesis").unwrap(),
            Command::StartQuest(QuestId::PublicKeySynthesis)
        );
        assert_eq!(
            parse("quest institutional").unwrap(),
            Command::StartQuest(QuestId::InstitutionalReasoning)
        );
        assert_eq!(parse("review").unwrap(), Command::Review);
        assert_eq!(parse("interact").unwrap(), Command::Interact);
    }

    #[test]
    fn empty_and_special_character_input_fail_safely() {
        assert_eq!(parse("").unwrap(), Command::Render);
        assert_eq!(parse("   \t  ").unwrap(), Command::Render);

        let error = parse("@#$%^&*").unwrap_err();
        assert!(error.contains("unknown command '@#$%^&*'"), "{error}");
    }

    #[test]
    fn parses_phase1_campaign_commands_as_stable_semantic_ids() {
        assert_eq!(parse("story").unwrap(), Command::CampaignSummary);
        assert_eq!(parse("story sites").unwrap(), Command::CampaignSites);
        assert_eq!(
            parse("contract access-01").unwrap(),
            Command::ContractInspect(CampaignContractId::BasicAccess)
        );
        assert_eq!(
            parse("contract sign contract.access-01").unwrap(),
            Command::ContractSign(CampaignContractId::BasicAccess)
        );
        assert_eq!(
            parse("reason signature-consent invalid").unwrap(),
            Command::CampaignReason(
                ArgumentId::SignatureImpliesConsent,
                InferenceVerdict::Invalid
            )
        );
        assert_eq!(
            parse("verify exception-07").unwrap(),
            Command::EvidenceVerify(EvidenceId::ExceptionNotice07)
        );
        assert_eq!(
            parse("civic present exception-07").unwrap(),
            Command::CivicPresent(EvidenceId::ExceptionNotice07)
        );
        assert_eq!(parse("factions").unwrap(), Command::Factions);
    }

    #[test]
    fn parses_act_two_breakwater_commands_as_stable_semantic_ids() {
        assert_eq!(
            parse("talk mara").unwrap(),
            Command::CampaignActTwoTalk(ActTwoActorId::MaraKeene)
        );
        assert_eq!(
            parse("mandate breakwater audit").unwrap(),
            Command::CampaignActTwoReview(ActTwoReviewChoiceId::PublicAuditSunset)
        );
        assert_eq!(
            parse("mandate exit").unwrap(),
            Command::CampaignActTwoReview(ActTwoReviewChoiceId::ReciprocalExitGuarantee)
        );
        assert!(parse("mandate registry audit").is_err());
    }
}
