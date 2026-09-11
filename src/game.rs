use crate::campaign::{
    CampaignObjectiveId, CampaignState, VoluntaryContractDecision, EXCEPTION_NOTICE_07,
    SIGNATURE_CONSENT_ARGUMENT,
};
use crate::campaign_content::{
    act_two_actor_definition, act_two_civic_consequence_decision, act_two_civic_docket_decision,
    act_two_civic_synthesis_decision, act_two_civic_watch_decision, act_two_counterparty_decision,
    act_two_downstream_decision, act_two_handoff_decision, act_two_hearing_decision,
    act_two_implementation_decision, act_two_institutional_choice,
    act_two_labor_settlement_decision, act_two_public_annotation_decision,
    act_two_public_answerability_decision, act_two_public_notice_decision,
    act_two_public_reasoning_decision, act_two_public_resource_decision, act_two_review_choice,
    actor_definition, branch_definition, contract_definition, dialogue_choice,
    phase_three_resolution, phase_three_scope_choice, post_act_one_actor_definition,
    ActOneBranchId, ActOneContractId, ActTwoActorId, KnowledgeRequirement, NamedActorId,
    PostActOneActorId, RewardDef, ACT_ONE_KNOWLEDGE_GATE, BREAKWATER_FORUM, TIDEGATE_SWITCHYARD,
};
use crate::command::Command;
use crate::exploration::{
    hazard_pressure, roaming_encounter, validate_session_identity, ExplorationState,
    RoamingEncounter, SessionIdentityError, SessionRole, MAX_FIELD_NOTES, MAX_SIGNAL_INTEGRITY,
    TOTAL_EXPLORATION_SITES,
};
use crate::governance::{GovernanceState, ProposalStatus, VotingRule};
use crate::interaction::{
    InteractionActor, InteractionError, InteractionEvent, InteractionState, SemanticEntityId,
    MAX_INTERACTION_EVENTS, SEMANTIC_ENTITIES,
};
use crate::knowledge::{
    curriculum_summary, topic_catalog, CryptoQuestState, KnowledgeTopic, LearningEvent,
    QuestAttempt, QuestId, ReviewSchedule,
};
use crate::mastery::{
    MasteryGraph, MasteryNodeId, MasteryState, INSTITUTIONAL_REASONED_AUTHORITY,
    PKC_AUTHENTICATED_EXCHANGE, PKC_IDENTITY_TRUST, SYNTH_CONTEXTUAL_TRUST,
    SYNTH_VERIFIABLE_PUBLICATION,
};
use crate::world::{
    Coord, DistrictId, EditEvent, EditOperation, KnowledgeDomain, MaterialId, StampId, World,
    WorldFixtureKind, DISTRICTS,
};

const EVENT_LOG_LIMIT: usize = 64;
const KNOWLEDGE_INTERACTION_RADIUS: i32 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameMode {
    Explore,
    Builder,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KnowledgeProfile {
    levels: [u8; 9],
    mastery_basis_points: [u16; 9],
    confidence_basis_points: [u16; 9],
    attempts: [u16; 9],
}

impl KnowledgeProfile {
    pub fn starter() -> Self {
        let mut profile = Self {
            levels: [0; 9],
            mastery_basis_points: [0; 9],
            confidence_basis_points: [0; 9],
            attempts: [0; 9],
        };
        for domain in [
            KnowledgeDomain::Coding,
            KnowledgeDomain::UrbanArt,
            KnowledgeDomain::NinetiesRap,
        ] {
            profile.unlock(domain, 1);
        }
        profile
    }

    pub fn level(&self, domain: KnowledgeDomain) -> u8 {
        self.levels[domain as usize]
    }

    pub fn unlock(&mut self, domain: KnowledgeDomain, level: u8) {
        self.levels[domain as usize] = self.levels[domain as usize].max(level);
        let floor = match level {
            0 => 0,
            1 => 3_500,
            2 => 6_500,
            _ => 9_000,
        };
        self.mastery_basis_points[domain as usize] =
            self.mastery_basis_points[domain as usize].max(floor);
    }

    pub fn mastery_basis_points(&self, domain: KnowledgeDomain) -> u16 {
        self.mastery_basis_points[domain as usize]
    }

    pub fn confidence_basis_points(&self, domain: KnowledgeDomain) -> u16 {
        self.confidence_basis_points[domain as usize]
    }

    fn record_learning(&mut self, domain: KnowledgeDomain, reward_score: u8, confidence: u8) {
        let index = domain as usize;
        let gain = u16::from(reward_score) * 25;
        self.mastery_basis_points[index] = self.mastery_basis_points[index]
            .saturating_add(gain)
            .min(10_000);

        let prior_attempts = u32::from(self.attempts[index]);
        let prior_confidence = u32::from(self.confidence_basis_points[index]);
        let incoming = u32::from(confidence) * 100;
        let denominator = prior_attempts + 1;
        self.confidence_basis_points[index] =
            u16::try_from((prior_confidence * prior_attempts + incoming) / denominator)
                .unwrap_or(10_000)
                .min(10_000);
        self.attempts[index] = self.attempts[index].saturating_add(1);

        self.levels[index] = match self.mastery_basis_points[index] {
            9_000..=10_000 => 3,
            6_500..=8_999 => 2,
            3_500..=6_499 => 1,
            _ => 0,
        };
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct KnowledgeResources {
    pub insight: u32,
    pub cipher_parts: u32,
    pub trust_marks: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Player {
    pub id: String,
    pub pos: Coord,
    pub knowledge: KnowledgeProfile,
    pub topic_focus: KnowledgeTopic,
    pub xp: u32,
    pub reputation: u32,
    pub resources: KnowledgeResources,
    pub crypto_quests: CryptoQuestState,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Game {
    pub world: World,
    pub player: Player,
    pub mode: GameMode,
    pub selected_material: MaterialId,
    pub status: String,
    pub events: Vec<EditEvent>,
    pub learning_events: Vec<LearningEvent>,
    pub review_schedule: ReviewSchedule,
    pub mastery: MasteryState,
    pub interactions: InteractionState,
    pub interaction_events: Vec<InteractionEvent>,
    pub governance: GovernanceState,
    pub campaign: CampaignState,
    pub exploration: ExplorationState,
    pub session_role: SessionRole,
    next_learning_event: u64,
    next_interaction_event: u64,
}

impl Game {
    pub fn starter() -> Self {
        Self::starter_session("local-player", SessionRole::Player)
            .expect("built-in local player identity is valid")
    }

    pub fn starter_session(
        player_id: &str,
        session_role: SessionRole,
    ) -> Result<Self, SessionIdentityError> {
        validate_session_identity(player_id)?;
        let knowledge = KnowledgeProfile::starter();
        let graph = MasteryGraph::canonical().expect("canonical mastery graph is valid");
        let mastery =
            MasteryState::genesis(&graph, |domain| knowledge.mastery_basis_points(domain));
        Ok(Self {
            world: World::starter(),
            player: Player {
                id: player_id.into(),
                pos: Coord::new(4, 4),
                knowledge,
                topic_focus: KnowledgeTopic::PublicKeyCryptography,
                xp: 0,
                reputation: 0,
                resources: KnowledgeResources::default(),
                crypto_quests: CryptoQuestState::new(),
            },
            mode: GameMode::Explore,
            selected_material: MaterialId::Brick,
            status: "DROP IN: explore the Grid; type help for the deck.".into(),
            events: Vec::new(),
            learning_events: Vec::new(),
            review_schedule: ReviewSchedule::new(),
            mastery,
            interactions: InteractionState::starter(),
            interaction_events: Vec::new(),
            governance: GovernanceState::new([player_id]),
            campaign: CampaignState::starter(),
            exploration: ExplorationState::new(),
            session_role,
            next_learning_event: 1,
            next_interaction_event: 1,
        })
    }

    fn campaign_act_two_talk(&mut self, actor: ActTwoActorId) {
        let definition = act_two_actor_definition(actor);
        if !within_interaction_radius(self.player.pos, BREAKWATER_FORUM.coord) {
            self.status = format!(
                "STORY LOCK: {} is at {},{}; move into reach before talk {}.",
                definition.name,
                BREAKWATER_FORUM.coord.x,
                BREAKWATER_FORUM.coord.y,
                actor.key(),
            );
            return;
        }
        if self.campaign.phase_three_resolution().is_none() {
            self.status = format!(
                "{}: STORY LOCK: finish the Tidegate settlement before ordinary review can audit its consequences.",
                definition.name.to_ascii_uppercase(),
            );
            return;
        }

        if !self.campaign.act_two_entered() {
            if let Err(error) = self
                .campaign
                .enter_act_two(actor, &self.player.id, self.player.pos)
            {
                self.status = format!("STORY LOCK: {error}");
                return;
            }
        }

        let alignment = self
            .campaign
            .act_two_alignment()
            .map(|alignment| alignment.key())
            .unwrap_or("not-recorded");
        if self.campaign.act_two_civic_synthesis_artifact().is_some() {
            self.status = self
                .campaign
                .civic_synthesis_result_summary()
                .unwrap_or_else(|| self.campaign.civic_synthesis_summary());
        } else if self
            .campaign
            .act_two_public_answerability_artifact()
            .is_some()
        {
            self.status = self.campaign.civic_synthesis_summary();
        } else if self.campaign.act_two_labor_settlement_artifact().is_some() {
            self.status = self
                .campaign
                .public_resource_result_summary()
                .unwrap_or_else(|| self.campaign.public_resource_summary());
        } else if self.campaign.act_two_handoff_disposition().is_some() {
            self.status = self
                .campaign
                .accountability_hearing_result_summary()
                .unwrap_or_else(|| self.campaign.accountability_hearing_summary());
        } else if self.campaign.act_two_review().is_none() {
            self.status = format!(
                "MARA KEENE: {} // disagreement={} // accumulated={} // reaction={} // {} // {}",
                definition.motivation,
                definition.disagreement,
                alignment,
                self.campaign.breakwater_actor_reaction(),
                self.campaign.breakwater_consequence_summary(),
                self.campaign.breakwater_review_summary(),
            );
        } else {
            self.status = format!(
                "MARA KEENE: ordinary review is recorded; prior choices remain inspectable rather than erased // accumulated={} // {}",
                alignment,
                self.campaign.breakwater_consequence_summary(),
            );
        }
    }

    fn interact(&mut self) {
        let Some(lab) = self.key_exchange_lab() else {
            self.status = "INTERACTION: no Key Exchange Lab exists in this world.".into();
            return;
        };
        if within_interaction_radius(self.player.pos, lab.coord) {
            self.status = format!(
                "KEY EXCHANGE LAB @ {},{}: nodes rsa | elgamal | synthesis; use quest <node>. review shows deterministic spaced-repetition cards.",
                lab.coord.x, lab.coord.y
            );
        } else {
            self.status = format!(
                "INTERACTION: no learning node in reach; Key Exchange Lab K is at {},{}.",
                lab.coord.x, lab.coord.y
            );
        }
    }

    fn visit_landmark(&mut self) {
        if self.visit_roaming_encounter() {
            return;
        }
        if self.visit_world_fixture() {
            return;
        }
        let nearby = self
            .world
            .landmarks
            .iter()
            .find(|landmark| within_interaction_radius(self.player.pos, landmark.coord))
            .map(|landmark| (landmark.coord, landmark.name, landmark.domain));
        let Some((coord, name, domain)) = nearby else {
            self.status = "INTERACTION: no learning node in reach; use story sites or explore landmark glyphs for archive booths.".into();
            return;
        };
        let discovery = self.exploration.discover(domain);
        if domain == KnowledgeDomain::PublicKeyCrypto {
            self.status = format!(
                "KEY EXCHANGE LAB @ {},{}: nodes rsa | elgamal | synthesis; use quest <node>. review shows deterministic spaced-repetition cards.",
                coord.x, coord.y
            );
            if discovery.is_some() {
                self.status.push_str(" // ARCHIVE FRAGMENT logged");
            }
        } else if domain == KnowledgeDomain::NinetiesRap {
            match self.exploration.claim_cypher_session() {
                Ok(reward) => {
                    self.status = format!(
                        "CYPHER SESSION @ {name}: cycle={} cypher-token+{} street-cred+{} // the Commons reward is now spent for this cycle",
                        reward.cycle, reward.cypher_tokens, reward.street_cred
                    );
                }
                Err(reason) => {
                    self.status = format!(
                        "BREAKBEAT COMMONS @ {},{}: {reason}; pulse={} prime-in={} ticks",
                        coord.x,
                        coord.y,
                        self.exploration.phase().key(),
                        self.exploration.ticks_until_prime_cypher()
                    );
                }
            }
        } else {
            self.status = format!(
                "ARCHIVE BOOTH @ {name} {},{}: {} // fragment={}/{}",
                coord.x,
                coord.y,
                landmark_lore(domain),
                self.exploration.discovered_sites(),
                TOTAL_EXPLORATION_SITES
            );
        }
    }

    fn key_exchange_lab(&self) -> Option<&crate::world::Landmark> {
        self.world
            .landmarks
            .iter()
            .find(|landmark| landmark.domain == KnowledgeDomain::PublicKeyCrypto)
    }

    pub fn execute(&mut self, command: Command) -> bool {
        if self.session_role == SessionRole::Observer && !command.observer_safe() {
            self.status = format!(
                "OBSERVER LOCK: session '{}' is read-only; movement is viewpoint-only and semantic mutations are denied.",
                self.player.id
            );
            return false;
        }
        match command {
            Command::Help => self.status = help_text().into(),
            Command::Render => self.status = "MAP CHECK: world state is current.".into(),
            Command::Quit => return true,
            Command::Move(dx, dy) => self.move_player(dx, dy),
            Command::Builder(enabled) => {
                self.mode = match enabled {
                    Some(true) => GameMode::Builder,
                    Some(false) => GameMode::Explore,
                    None => match self.mode {
                        GameMode::Explore => GameMode::Builder,
                        GameMode::Builder => GameMode::Explore,
                    },
                };
                self.status = format!("MODE FLIP: {:?}", self.mode);
            }
            Command::SelectMaterial(key) => self.select_material(&key),
            Command::Put(coord) => {
                self.build(EditOperation::Set {
                    coord,
                    material: self.selected_material,
                });
            }
            Command::Remove(coord) => {
                self.build(EditOperation::Set {
                    coord,
                    material: MaterialId::Concrete,
                });
            }
            Command::Line(start, end) => {
                self.build(EditOperation::Line {
                    start,
                    end,
                    material: self.selected_material,
                });
            }
            Command::Rectangle(a, b, filled) => {
                self.build(EditOperation::Rectangle {
                    a,
                    b,
                    material: self.selected_material,
                    filled,
                });
            }
            Command::FloodFill(start) => {
                self.build(EditOperation::FloodFill {
                    start,
                    material: self.selected_material,
                });
            }
            Command::Stamp(stamp, origin) => self.build_stamp(stamp, origin),
            Command::Events => self.status = self.event_summary(),
            Command::Rules => {
                let rules = self.world.rules;
                self.status = format!(
                    "RULE DECK: world-rev={} gov-rev={} max-edit={} max-fill={} margin={} public-build={}",
                    self.world.revision(),
                    self.governance.revision(),
                    rules.max_edit_cells,
                    rules.max_fill_cells,
                    rules.protected_margin,
                    rules.public_build
                );
            }
            Command::Pulse => self.status = self.pulse_summary(),
            Command::Objectives => self.status = self.exploration.objective_summary(),
            Command::Inventory => self.status = self.inventory_summary(),
            Command::SessionInfo => self.status = self.session_summary(),
            Command::Districts => self.status = self.district_summary(),
            Command::Hazards => self.status = self.hazard_summary(),
            Command::Encounters => self.status = self.encounter_summary(),
            Command::Tutorial => self.status = self.tutorial_summary(),
            Command::Topics => self.status = format!("TOPIC DECK: {}", topic_catalog()),
            Command::Focus(topic) => {
                self.player.topic_focus = topic;
                self.status = format!(
                    "STUDY FOCUS: {} // {}",
                    topic.label(),
                    topic.learning_focus()
                );
            }
            Command::Curriculum => self.status = curriculum_summary().into(),
            Command::Mastery => self.status = self.mastery_summary(),
            Command::Nearby => self.status = self.nearby_summary(),
            Command::Interact => self.interact(),
            Command::Visit => self.visit_landmark(),
            Command::UseEntity(key) => self.use_entity(&key),
            Command::InteractionEvents => self.status = self.interaction_event_summary(),
            Command::Quests => self.status = self.quest_summary(),
            Command::StartQuest(quest) => self.start_quest(quest),
            Command::Answer {
                response,
                confidence,
            } => {
                self.answer_quest(&response, confidence);
            }
            Command::Review => self.status = self.review_summary(),
            Command::Progress => self.status = self.progress_summary(),
            Command::LearningEvents => self.status = self.learning_event_summary(),
            Command::Proposals => self.status = self.proposal_summary(),
            Command::Propose(change) => {
                match self
                    .governance
                    .propose(&self.player.id, change, VotingRule::default_local())
                {
                    Ok(id) => {
                        self.status = format!(
                            "BALLOT OPEN: #{id} {} -> {}; electorate={} quorum=1",
                            change.key(),
                            change.value_label(),
                            self.governance.electorate().len()
                        );
                    }
                    Err(error) => self.status = format!("PROPOSAL DENIED: {error}"),
                }
            }
            Command::CampaignActTwoCivicSynthesis(operation) => {
                let answerability_artifact = self.campaign.act_two_public_answerability_artifact();
                let review_before = self
                    .campaign
                    .faction(crate::campaign::FactionId::ReviewBench);
                let mesh_before = self
                    .campaign
                    .faction(crate::campaign::FactionId::Meshwrights);
                let charter_before = self
                    .campaign
                    .faction(crate::campaign::FactionId::CharterLeague);
                let harbor_before = self
                    .campaign
                    .faction(crate::campaign::FactionId::HarborMutual);
                let harbor_coordination_before =
                    self.campaign.act_two_harbor_coordination_capacity();
                let relief_before = self.campaign.phase_three_relief_capacity();
                match self.campaign.complete_act_two_civic_synthesis(
                    &self.player.id,
                    self.player.pos,
                    operation,
                    &self.learning_events,
                ) {
                    Ok(()) => {
                        let answerability_artifact = answerability_artifact.expect(
                            "successful Breakwater civic synthesis preserves Phase-20 artifact",
                        );
                        let decision =
                            act_two_civic_synthesis_decision(answerability_artifact, operation)
                                .expect(
                                "successful Breakwater civic synthesis uses an available operation",
                            );
                        self.status = format!(
                            "BREAKWATER CIVIC SYNTHESIS COMPLETE: case.relay-17-breakwater-civic-synthesis-record operation={} synthesis-actor=npc.mara-keene phase20-artifact={} local-artifact={} review-answerability-synthesized={} dissent-context-taught={} public-civic-synthesis-visible={} review-answerability-replied={} dissent-civic-memory-recorded={} public-answerability-visible={} emergency-authority-ticks={} // {}",
                            operation.key(),
                            answerability_artifact.key(),
                            decision.local_artifact.key(),
                            self.campaign.act_two_review_answerability_synthesized(),
                            self.campaign.act_two_dissent_context_taught(),
                            self.campaign.act_two_public_civic_synthesis_visible(),
                            self.campaign.act_two_review_answerability_replied(),
                            self.campaign.act_two_dissent_civic_memory_recorded(),
                            self.campaign.act_two_public_answerability_visible(),
                            self.campaign.act_two_emergency_authority_ticks(),
                            decision.consequence,
                        );
                        debug_assert_eq!(
                            self.campaign
                                .faction(crate::campaign::FactionId::ReviewBench),
                            review_before,
                            "Phase-21 must not spend or change Review Bench standing",
                        );
                        debug_assert_eq!(
                            self.campaign
                                .faction(crate::campaign::FactionId::Meshwrights),
                            mesh_before,
                            "Phase-21 must not spend or change Meshwright standing",
                        );
                        debug_assert_eq!(
                            self.campaign
                                .faction(crate::campaign::FactionId::CharterLeague),
                            charter_before,
                            "Phase-21 must not spend or change Charter League standing",
                        );
                        debug_assert_eq!(
                            self.campaign
                                .faction(crate::campaign::FactionId::HarborMutual),
                            harbor_before,
                            "Phase-21 must not spend or change Harbor Mutual standing",
                        );
                        debug_assert_eq!(
                            self.campaign.act_two_harbor_coordination_capacity(),
                            harbor_coordination_before,
                            "Phase-21 must not reuse Phase-11 Harbor coordination capacity",
                        );
                        debug_assert_eq!(
                            self.campaign.phase_three_relief_capacity(),
                            relief_before,
                            "Phase-21 must not reuse Tidegate relief/loading capacity",
                        );
                    }
                    Err(error) => self.status = format!("BREAKWATER CIVIC SYNTHESIS FAIL: {error}"),
                }
            }
            Command::CampaignActTwoCivicWatch(operation) => {
                let notice_artifact = self.campaign.act_two_public_notice_artifact();
                let review_capacity_before = self
                    .campaign
                    .faction(crate::campaign::FactionId::ReviewBench)
                    .capacity;
                let meshwright_capacity_before = self
                    .campaign
                    .faction(crate::campaign::FactionId::Meshwrights)
                    .capacity;
                let harbor_coordination_before =
                    self.campaign.act_two_harbor_coordination_capacity();
                match self.campaign.complete_act_two_civic_watch_bulletin(
                    &self.player.id,
                    self.player.pos,
                    operation,
                    &self.learning_events,
                ) {
                    Ok(()) => {
                        let notice_artifact = notice_artifact
                            .expect("successful Harbor civic watch preserves Phase-16 artifact");
                        let decision = act_two_civic_watch_decision(notice_artifact, operation)
                            .expect("successful Harbor civic watch uses an available operation");
                        self.status = format!(
                            "HARBOR CIVIC WATCH COMPLETE: case.relay-17-harbor-civic-watch-bulletin operation={} civic-actor=npc.imani-cross phase16-operation={} phase16-artifact={} local-artifact={} review-watch-completed={} accountability-watch-completed={} civic-readership-visible={} civic-review-admitted={} civic-accountability-recorded={} review-notice-published={} accountability-index-published={} public-visibility-recorded={} review-bench-capacity-remaining={} meshwright-capacity-remaining={} harbor-coordination-capacity-remaining={} emergency-authority-ticks={} // {}",
                            operation.key(),
                            self.campaign
                                .act_two_public_notice_operation()
                                .expect("Phase-17 preserves Phase-16 operation")
                                .key(),
                            notice_artifact.key(),
                            decision.local_artifact.key(),
                            self.campaign.act_two_review_watch_completed(),
                            self.campaign.act_two_accountability_watch_completed(),
                            self.campaign.act_two_civic_readership_visible(),
                            self.campaign.act_two_civic_docket_review_admitted(),
                            self.campaign.act_two_civic_docket_accountability_recorded(),
                            self.campaign.act_two_public_review_notice_published(),
                            self.campaign.act_two_public_accountability_index_published(),
                            self.campaign.act_two_public_visibility_recorded(),
                            self.campaign
                                .faction(crate::campaign::FactionId::ReviewBench)
                                .capacity,
                            self.campaign
                                .faction(crate::campaign::FactionId::Meshwrights)
                                .capacity,
                            self.campaign.act_two_harbor_coordination_capacity(),
                            self.campaign.act_two_emergency_authority_ticks(),
                            decision.consequence,
                        );
                        debug_assert_eq!(
                            self.campaign
                                .faction(crate::campaign::FactionId::ReviewBench)
                                .capacity,
                            review_capacity_before,
                            "Phase-17 must not spend Review Bench capacity",
                        );
                        debug_assert_eq!(
                            self.campaign
                                .faction(crate::campaign::FactionId::Meshwrights)
                                .capacity,
                            meshwright_capacity_before,
                            "Phase-17 must not spend Meshwright capacity",
                        );
                        debug_assert_eq!(
                            self.campaign.act_two_harbor_coordination_capacity(),
                            harbor_coordination_before,
                            "Phase-17 civic readership must not reuse Phase-11 Harbor coordination capacity",
                        );
                    }
                    Err(error) => self.status = format!("HARBOR CIVIC WATCH FAIL: {error}"),
                }
            }
            Command::CampaignActTwoPublicAnnotation(operation) => {
                let watch_artifact = self.campaign.act_two_civic_watch_artifact();
                let review_capacity_before = self
                    .campaign
                    .faction(crate::campaign::FactionId::ReviewBench)
                    .capacity;
                let meshwright_capacity_before = self
                    .campaign
                    .faction(crate::campaign::FactionId::Meshwrights)
                    .capacity;
                let harbor_coordination_before =
                    self.campaign.act_two_harbor_coordination_capacity();
                match self.campaign.complete_act_two_public_annotation(
                    &self.player.id,
                    self.player.pos,
                    operation,
                    &self.learning_events,
                ) {
                    Ok(()) => {
                        let watch_artifact = watch_artifact.expect(
                            "successful Charter public annotation preserves Phase-17 artifact",
                        );
                        let decision =
                            act_two_public_annotation_decision(watch_artifact, operation).expect(
                                "successful Charter public annotation uses an available operation",
                            );
                        self.status = format!(
                            "CHARTER PUBLIC ANNOTATION COMPLETE: case.relay-17-charter-freehouse-public-annotation operation={} annotation-actor=npc.sable-quine phase17-operation={} phase17-artifact={} local-artifact={} review-annotation-completed={} accountability-annotation-completed={} cross-tendency-public-discourse-visible={} review-watch-completed={} accountability-watch-completed={} civic-readership-visible={} civic-review-admitted={} civic-accountability-recorded={} review-bench-capacity-remaining={} meshwright-capacity-remaining={} harbor-coordination-capacity-remaining={} emergency-authority-ticks={} // {}",
                            operation.key(),
                            self.campaign
                                .act_two_civic_watch_operation()
                                .expect("Phase-18 preserves Phase-17 operation")
                                .key(),
                            watch_artifact.key(),
                            decision.local_artifact.key(),
                            self.campaign.act_two_review_annotation_completed(),
                            self.campaign.act_two_accountability_annotation_completed(),
                            self.campaign
                                .act_two_cross_tendency_public_discourse_visible(),
                            self.campaign.act_two_review_watch_completed(),
                            self.campaign.act_two_accountability_watch_completed(),
                            self.campaign.act_two_civic_readership_visible(),
                            self.campaign.act_two_civic_docket_review_admitted(),
                            self.campaign.act_two_civic_docket_accountability_recorded(),
                            self.campaign
                                .faction(crate::campaign::FactionId::ReviewBench)
                                .capacity,
                            self.campaign
                                .faction(crate::campaign::FactionId::Meshwrights)
                                .capacity,
                            self.campaign.act_two_harbor_coordination_capacity(),
                            self.campaign.act_two_emergency_authority_ticks(),
                            decision.consequence,
                        );
                        debug_assert_eq!(
                            self.campaign
                                .faction(crate::campaign::FactionId::ReviewBench)
                                .capacity,
                            review_capacity_before,
                            "Phase-18 must not spend Review Bench capacity",
                        );
                        debug_assert_eq!(
                            self.campaign
                                .faction(crate::campaign::FactionId::Meshwrights)
                                .capacity,
                            meshwright_capacity_before,
                            "Phase-18 must not spend Meshwright capacity",
                        );
                        debug_assert_eq!(
                            self.campaign.act_two_harbor_coordination_capacity(),
                            harbor_coordination_before,
                            "Phase-18 public annotation must not reuse Phase-11 Harbor coordination capacity",
                        );
                    }
                    Err(error) => self.status = format!("CHARTER PUBLIC ANNOTATION FAIL: {error}"),
                }
            }
            Command::CampaignActTwoPublicReasoning(operation) => {
                let annotation_artifact = self.campaign.act_two_public_annotation_artifact();
                let review_capacity_before = self
                    .campaign
                    .faction(crate::campaign::FactionId::ReviewBench)
                    .capacity;
                let mesh_capacity_before = self
                    .campaign
                    .faction(crate::campaign::FactionId::Meshwrights)
                    .capacity;
                let charter_capacity_before = self
                    .campaign
                    .faction(crate::campaign::FactionId::CharterLeague)
                    .capacity;
                let harbor_coordination_before =
                    self.campaign.act_two_harbor_coordination_capacity();
                match self.campaign.complete_act_two_public_reasoning(
                    &self.player.id,
                    self.player.pos,
                    operation,
                    &self.learning_events,
                ) {
                    Ok(()) => {
                        let annotation_artifact = annotation_artifact.expect(
                            "successful Tidegate public reasoning preserves Phase-18 artifact",
                        );
                        let decision =
                            act_two_public_reasoning_decision(annotation_artifact, operation)
                                .expect(
                                "successful Tidegate public reasoning uses an available operation",
                            );
                        self.status = format!(
                            "TIDEGATE PUBLIC REASONING COMPLETE: case.relay-17-tidegate-public-reasoning-register operation={} reasoning-actor=npc.rafi-soren local-artifact={} review-contestability-acknowledged={} accountability-dissent-registered={} public-reasoning-visible={} phase18-operation={} phase18-artifact={} review-annotation-completed={} accountability-annotation-completed={} cross-tendency-public-discourse-visible={} civic-review-admitted={} civic-accountability-recorded={} review-bench-capacity-remaining={} meshwright-capacity-remaining={} charter-capacity-remaining={} harbor-coordination-capacity-remaining={} emergency-authority-ticks={} // {}",
                            operation.key(),
                            decision.local_artifact.key(),
                            self.campaign.act_two_review_contestability_acknowledged(),
                            self.campaign.act_two_accountability_dissent_registered(),
                            self.campaign.act_two_public_reasoning_visible(),
                            self.campaign
                                .act_two_public_annotation_operation()
                                .expect("Phase-19 preserves Phase-18 operation")
                                .key(),
                            annotation_artifact.key(),
                            self.campaign.act_two_review_annotation_completed(),
                            self.campaign.act_two_accountability_annotation_completed(),
                            self.campaign
                                .act_two_cross_tendency_public_discourse_visible(),
                            self.campaign.act_two_civic_docket_review_admitted(),
                            self.campaign.act_two_civic_docket_accountability_recorded(),
                            self.campaign
                                .faction(crate::campaign::FactionId::ReviewBench)
                                .capacity,
                            self.campaign
                                .faction(crate::campaign::FactionId::Meshwrights)
                                .capacity,
                            self.campaign
                                .faction(crate::campaign::FactionId::CharterLeague)
                                .capacity,
                            self.campaign.act_two_harbor_coordination_capacity(),
                            self.campaign.act_two_emergency_authority_ticks(),
                            decision.consequence,
                        );
                        debug_assert_eq!(
                            self.campaign
                                .faction(crate::campaign::FactionId::ReviewBench)
                                .capacity,
                            review_capacity_before,
                            "Phase-19 must not spend Review Bench capacity",
                        );
                        debug_assert_eq!(
                            self.campaign
                                .faction(crate::campaign::FactionId::Meshwrights)
                                .capacity,
                            mesh_capacity_before,
                            "Phase-19 must not spend Meshwright capacity",
                        );
                        debug_assert_eq!(
                            self.campaign
                                .faction(crate::campaign::FactionId::CharterLeague)
                                .capacity,
                            charter_capacity_before,
                            "Phase-19 must not spend Charter League capacity",
                        );
                        debug_assert_eq!(
                            self.campaign.act_two_harbor_coordination_capacity(),
                            harbor_coordination_before,
                            "Phase-19 must not reuse Phase-11 Harbor coordination capacity",
                        );
                    }
                    Err(error) => self.status = format!("TIDEGATE PUBLIC REASONING FAIL: {error}"),
                }
            }
            Command::CampaignActTwoPublicAnswerability(operation) => {
                let reasoning_artifact = self.campaign.act_two_public_reasoning_artifact();
                let review_capacity_before = self
                    .campaign
                    .faction(crate::campaign::FactionId::ReviewBench)
                    .capacity;
                let mesh_capacity_before = self
                    .campaign
                    .faction(crate::campaign::FactionId::Meshwrights)
                    .capacity;
                let charter_capacity_before = self
                    .campaign
                    .faction(crate::campaign::FactionId::CharterLeague)
                    .capacity;
                let harbor_capacity_before = self
                    .campaign
                    .faction(crate::campaign::FactionId::HarborMutual)
                    .capacity;
                let harbor_coordination_before =
                    self.campaign.act_two_harbor_coordination_capacity();
                let relief_before = self.campaign.phase_three_relief_capacity();
                match self.campaign.complete_act_two_public_answerability(
                    &self.player.id,
                    self.player.pos,
                    operation,
                    &self.learning_events,
                ) {
                    Ok(()) => {
                        let reasoning_artifact = reasoning_artifact.expect(
                            "successful Harbor public answerability preserves Phase-19 artifact",
                        );
                        let decision = act_two_public_answerability_decision(
                            reasoning_artifact,
                            operation,
                        )
                        .expect(
                            "successful Harbor public answerability uses an available operation",
                        );
                        self.status = format!(
                            "HARBOR PUBLIC ANSWERABILITY COMPLETE: case.relay-17-harbor-public-answerability-response operation={} response-actor=npc.imani-cross phase19-artifact={} local-artifact={} review-answerability-replied={} dissent-civic-memory-recorded={} public-answerability-visible={} review-contestability-acknowledged={} accountability-dissent-registered={} public-reasoning-visible={} emergency-authority-ticks={} // {}",
                            operation.key(),
                            reasoning_artifact.key(),
                            decision.local_artifact.key(),
                            self.campaign.act_two_review_answerability_replied(),
                            self.campaign.act_two_dissent_civic_memory_recorded(),
                            self.campaign.act_two_public_answerability_visible(),
                            self.campaign.act_two_review_contestability_acknowledged(),
                            self.campaign.act_two_accountability_dissent_registered(),
                            self.campaign.act_two_public_reasoning_visible(),
                            self.campaign.act_two_emergency_authority_ticks(),
                            decision.consequence,
                        );
                        debug_assert_eq!(
                            self.campaign
                                .faction(crate::campaign::FactionId::HarborMutual)
                                .capacity,
                            harbor_capacity_before,
                            "Phase-20 must not spend Harbor Mutual capacity",
                        );
                        debug_assert_eq!(
                            self.campaign
                                .faction(crate::campaign::FactionId::ReviewBench)
                                .capacity,
                            review_capacity_before,
                            "Phase-20 must not spend Review Bench capacity",
                        );
                        debug_assert_eq!(
                            self.campaign
                                .faction(crate::campaign::FactionId::Meshwrights)
                                .capacity,
                            mesh_capacity_before,
                            "Phase-20 must not spend Meshwright capacity",
                        );
                        debug_assert_eq!(
                            self.campaign
                                .faction(crate::campaign::FactionId::CharterLeague)
                                .capacity,
                            charter_capacity_before,
                            "Phase-20 must not spend Charter League capacity",
                        );
                        debug_assert_eq!(
                            self.campaign.act_two_harbor_coordination_capacity(),
                            harbor_coordination_before,
                            "Phase-20 must not reuse Phase-11 Harbor coordination capacity",
                        );
                        debug_assert_eq!(
                            self.campaign.phase_three_relief_capacity(),
                            relief_before,
                            "Phase-20 must not reuse Tidegate relief/loading capacity",
                        );
                    }
                    Err(error) => {
                        self.status = format!("HARBOR PUBLIC ANSWERABILITY FAIL: {error}")
                    }
                }
            }
            Command::Vote(id, choice) => match self.governance.vote(id, &self.player.id, choice) {
                Ok(()) => self.status = format!("VOTE CAST: #{id} {choice:?}"),
                Err(error) => self.status = format!("VOTE DENIED: {error}"),
            },
            Command::Resolve(id) => match self.governance.resolve(id, &mut self.world.rules) {
                Ok(event) => {
                    self.status = format!(
                        "GOV DELTA: #{id} {} yes={} no={} abstain={} -> gov-rev {} ({})",
                        if event.accepted {
                            "ACCEPTED"
                        } else {
                            "REJECTED"
                        },
                        event.tally.yes,
                        event.tally.no,
                        event.tally.abstain,
                        event.revision,
                        if event.accepted {
                            format!("{}={}", event.change.key(), event.change.value_label())
                        } else {
                            "world rules unchanged".into()
                        }
                    );
                }
                Err(error) => self.status = format!("TALLY DENIED: {error}"),
            },
            Command::CampaignSummary => self.status = self.campaign_summary(),
            Command::CampaignSites => self.status = self.campaign.sites_summary(),
            Command::CampaignPeople => {
                self.status = format!("STORY PEOPLE: {}", self.campaign.people_summary())
            }
            Command::CampaignCompacts => {
                self.status = format!(
                    "COUNTER-CONTRACTS: {}",
                    self.campaign.voluntary_contract_summary()
                )
            }
            Command::CampaignTalk(actor) => self.campaign_talk(actor),
            Command::CampaignPostTalk(actor) => self.campaign_post_talk(actor),
            Command::CampaignActTwoTalk(actor) => self.campaign_act_two_talk(actor),
            Command::CampaignDialogue(choice) => {
                match self.campaign.resolve_registry_dialogue(
                    &self.player.id,
                    self.player.pos,
                    choice,
                ) {
                    Ok(()) => {
                        self.status = format!(
                            "ARGUMENT PASS: {} // {} // next=complete RSA + ElGamal and pkc.identity-trust/pkc.authenticated-exchange, then talk jun",
                            choice.key(),
                            dialogue_choice(choice).reaction,
                        );
                    }
                    Err(error) => self.status = format!("ARGUMENT FAIL: {error}"),
                }
            }
            Command::CampaignPhaseThreeScope(choice) => {
                match self.campaign.resolve_phase_three_scope(
                    &self.player.id,
                    self.player.pos,
                    choice,
                ) {
                    Ok(()) => {
                        self.status = format!(
                            "EMERGENCY SCOPE PASS: {} // authenticity=valid inference=bounded material-consent=unsettled legitimacy=unsettled // {} // next=talk tamsin|nia then settle tidegate reserve|waiver",
                            choice.key(),
                            phase_three_scope_choice(choice).reaction,
                        );
                    }
                    Err(error) => self.status = format!("EMERGENCY SCOPE FAIL: {error}"),
                }
            }
            Command::CampaignPhaseThreeBargain(choice) => {
                match self.campaign.resolve_phase_three_bargain(
                    &self.player.id,
                    self.player.pos,
                    choice,
                ) {
                    Ok(resolution) => {
                        let definition = phase_three_resolution(resolution);
                        self.status = format!(
                            "TIDEGATE SETTLED: {} // choice={} // branch={} preserved // relief-capacity={} action-window={} exception-ticks={} // material={} // limit={}",
                            resolution.key(),
                            choice.key(),
                            self.campaign
                                .branch()
                                .map(ActOneBranchId::key)
                                .unwrap_or("none"),
                            definition.relief_capacity,
                            definition.collective_action_window,
                            definition.temporary_exception_ticks,
                            definition.material_tradeoff,
                            definition.responsibility_limit,
                        );
                    }
                    Err(error) => self.status = format!("BARGAIN FAIL: {error}"),
                }
            }
            Command::CampaignActTwoReview(choice) => {
                match self
                    .campaign
                    .commit_act_two_review(&self.player.id, self.player.pos, choice)
                {
                    Ok(()) => {
                        let definition = act_two_review_choice(choice);
                        self.status = format!(
                            "BREAKWATER REVIEW COMMITTED: {} // alignment={} // {} // {}",
                            choice.key(),
                            self.campaign
                                .act_two_alignment()
                                .map(|alignment| alignment.key())
                                .unwrap_or("not-recorded"),
                            definition.reaction,
                            self.campaign.breakwater_consequence_summary(),
                        );
                    }
                    Err(error) => self.status = format!("REVIEW FAIL: {error}"),
                }
            }
            Command::CampaignActTwoInstitutionalDecision(choice) => {
                match self.campaign.commit_act_two_institutional_decision(
                    &self.player.id,
                    self.player.pos,
                    choice,
                    &self.learning_events,
                ) {
                    Ok(()) => {
                        let definition = act_two_institutional_choice(choice);
                        let receipt = self
                            .campaign
                            .act_two_knowledge_receipt()
                            .expect("committed institutional branch preserves its receipt");
                        self.status = format!(
                            "INSTITUTIONAL BRANCH COMMITTED: {} prerequisite={} learning-cursor={} mastery-node={} // appeal-scope={} exit-guarantee={} emergency-authority-ticks={} // {}",
                            choice.key(),
                            receipt.id.key(),
                            receipt.learning_event_sequence,
                            receipt.mastery_node.0,
                            self.campaign.act_two_appeal_scope(),
                            self.campaign.act_two_voluntary_exit_guarantee(),
                            self.campaign.act_two_emergency_authority_ticks(),
                            definition.consequence,
                        );
                    }
                    Err(error) => self.status = format!("INSTITUTIONAL BRANCH FAIL: {error}"),
                }
            }
            Command::CampaignActTwoHandoff(disposition) => {
                let choice = self.campaign.act_two_institutional_choice();
                match self.campaign.resolve_act_two_credential_handoff(
                    &self.player.id,
                    self.player.pos,
                    disposition,
                    &self.learning_events,
                ) {
                    Ok(()) => {
                        let choice = choice.expect("successful handoff preserves Phase-6 choice");
                        let decision = act_two_handoff_decision(choice, disposition);
                        self.status = format!(
                            "CREDENTIAL HANDOFF RESOLVED: case.registry-relay-handoff-17 disposition={} mechanism={} service-state={} provider-exit-exercised={} appeal-scope-remaining={} emergency-authority-ticks={} // {}",
                            disposition.key(),
                            decision.mechanism.key(),
                            decision.service_state.key(),
                            self.campaign.act_two_provider_exit_exercised(),
                            self.campaign.act_two_appeal_scope(),
                            self.campaign.act_two_emergency_authority_ticks(),
                            decision.consequence,
                        );
                    }
                    Err(error) => self.status = format!("CREDENTIAL HANDOFF FAIL: {error}"),
                }
            }
            Command::CampaignActTwoHearing(remedy) => {
                let prior_service = self.campaign.act_two_service_continuity();
                match self.campaign.resolve_act_two_accountability_hearing(
                    &self.player.id,
                    self.player.pos,
                    remedy,
                    &self.learning_events,
                ) {
                    Ok(()) => {
                        let prior_service = prior_service
                            .expect("successful hearing preserves Phase-7 service input");
                        let decision = act_two_hearing_decision(prior_service, remedy);
                        self.status = format!(
                            "ACCOUNTABILITY HEARING RESOLVED: hearing.relay-17-accountability remedy={} prior-service={} aftermath-service={} recovery-state={} appeal-scope-remaining={} emergency-authority-ticks={} // {}",
                            remedy.key(),
                            prior_service.key(),
                            decision.aftermath_service_state.key(),
                            decision.recovery_state.key(),
                            self.campaign.act_two_appeal_scope(),
                            self.campaign.act_two_emergency_authority_ticks(),
                            decision.consequence,
                        );
                    }
                    Err(error) => self.status = format!("ACCOUNTABILITY HEARING FAIL: {error}"),
                }
            }
            Command::CampaignActTwoImplementation(operation) => {
                let aftermath_service = self.campaign.act_two_aftermath_service();
                match self.campaign.complete_act_two_implementation_day(
                    &self.player.id,
                    self.player.pos,
                    operation,
                    &self.learning_events,
                ) {
                    Ok(()) => {
                        let aftermath_service = aftermath_service
                            .expect("successful implementation preserves Phase-8 aftermath input");
                        let decision =
                            act_two_implementation_decision(aftermath_service, operation).expect(
                                "successful implementation uses an available aftermath operation",
                            );
                        self.status = format!(
                            "RELAY-17 IMPLEMENTATION COMPLETE: case.relay-17-implementation-day operation={} artifact={} aftermath-service={} recovery-state={} appeal-scope-remaining={} emergency-authority-ticks={} // {}",
                            operation.key(),
                            decision.artifact.key(),
                            aftermath_service.key(),
                            decision.required_recovery_state.key(),
                            self.campaign.act_two_appeal_scope(),
                            self.campaign.act_two_emergency_authority_ticks(),
                            decision.consequence,
                        );
                    }
                    Err(error) => self.status = format!("RELAY-17 IMPLEMENTATION FAIL: {error}"),
                }
            }
            Command::CampaignActTwoCounterpartyReliance(response) => {
                let implementation_artifact = self.campaign.act_two_implementation_artifact();
                match self.campaign.resolve_act_two_counterparty_reliance(
                    &self.player.id,
                    self.player.pos,
                    response,
                    &self.learning_events,
                ) {
                    Ok(()) => {
                        let implementation_artifact = implementation_artifact
                            .expect("successful counterparty reliance preserves Phase-9 artifact");
                        let decision =
                            act_two_counterparty_decision(implementation_artifact, response)
                                .expect(
                                    "successful counterparty reliance uses an available response",
                                );
                        self.status = format!(
                            "COUNTERPARTY RELIANCE RESOLVED: case.relay-17-charter-freehouse-reliance response={} phase9-artifact={} acknowledgment-artifact={} aftermath-service={} recovery-state={} counterparty-capacity-remaining={} refusal-or-exit-observed={} emergency-authority-ticks={} // {}",
                            response.key(),
                            implementation_artifact.key(),
                            decision.acknowledgment_artifact.key(),
                            self.campaign
                                .act_two_aftermath_service()
                                .expect("Phase-10 preserves Phase-8 aftermath")
                                .key(),
                            self.campaign
                                .act_two_recovery_state()
                                .expect("Phase-10 preserves Phase-8 recovery state")
                                .key(),
                            self.campaign.act_two_counterparty_capacity(),
                            self.campaign.act_two_counterparty_refusal_or_exit_observed(),
                            self.campaign.act_two_emergency_authority_ticks(),
                            decision.consequence,
                        );
                    }
                    Err(error) => self.status = format!("COUNTERPARTY RELIANCE FAIL: {error}"),
                }
            }
            Command::CampaignActTwoDownstreamObligation(operation) => {
                let counterparty_artifact = self.campaign.act_two_counterparty_artifact();
                match self.campaign.complete_act_two_downstream_obligation(
                    &self.player.id,
                    self.player.pos,
                    operation,
                    &self.learning_events,
                ) {
                    Ok(()) => {
                        let counterparty_artifact = counterparty_artifact.expect(
                            "successful Harbor downstream obligation preserves Phase-10 artifact",
                        );
                        let decision = act_two_downstream_decision(
                            counterparty_artifact,
                            operation,
                        )
                        .expect(
                            "successful Harbor downstream obligation uses an available operation",
                        );
                        self.status = format!(
                            "HARBOR DOWNSTREAM OBLIGATION COMPLETE: case.relay-17-harbor-downstream-obligation operation={} phase10-response={} phase10-artifact={} local-artifact={} aftermath-service={} recovery-state={} harbor-coordination-capacity-remaining={} refusal-or-reroute-observed={} emergency-authority-ticks={} // {}",
                            operation.key(),
                            self.campaign
                                .act_two_counterparty_response()
                                .expect("Phase-11 preserves Phase-10 response")
                                .key(),
                            counterparty_artifact.key(),
                            decision.local_artifact.key(),
                            self.campaign
                                .act_two_aftermath_service()
                                .expect("Phase-11 preserves Phase-8 aftermath")
                                .key(),
                            self.campaign
                                .act_two_recovery_state()
                                .expect("Phase-11 preserves Phase-8 recovery")
                                .key(),
                            self.campaign.act_two_harbor_coordination_capacity(),
                            self.campaign.act_two_downstream_refusal_or_reroute_observed(),
                            self.campaign.act_two_emergency_authority_ticks(),
                            decision.consequence,
                        );
                    }
                    Err(error) => {
                        self.status = format!("HARBOR DOWNSTREAM OBLIGATION FAIL: {error}")
                    }
                }
            }
            Command::CampaignActTwoCivicConsequence(operation) => {
                let downstream_artifact = self.campaign.act_two_downstream_artifact();
                match self.campaign.complete_act_two_civic_consequence(
                    &self.player.id,
                    self.player.pos,
                    operation,
                    &self.learning_events,
                ) {
                    Ok(()) => {
                        let downstream_artifact = downstream_artifact.expect(
                            "successful Tidegate civic settlement preserves Phase-11 artifact",
                        );
                        let decision =
                            act_two_civic_consequence_decision(downstream_artifact, operation)
                                .expect(
                                "successful Tidegate civic settlement uses an available operation",
                            );
                        self.status = format!(
                            "TIDEGATE CIVIC SETTLEMENT COMPLETE: case.relay-17-tidegate-civic-settlement operation={} phase11-operation={} phase11-artifact={} local-artifact={} meshwright-capacity-remaining={} nonfulfillment-or-nonservice-observed={} emergency-authority-ticks={} // {}",
                            operation.key(),
                            self.campaign
                                .act_two_downstream_operation()
                                .expect("Phase-12 preserves Phase-11 operation")
                                .key(),
                            downstream_artifact.key(),
                            decision.local_artifact.key(),
                            self.campaign
                                .faction(crate::campaign::FactionId::Meshwrights)
                                .capacity,
                            self.campaign
                                .act_two_civic_nonfulfillment_or_nonservice_observed(),
                            self.campaign.act_two_emergency_authority_ticks(),
                            decision.consequence,
                        );
                    }
                    Err(error) => self.status = format!("TIDEGATE CIVIC SETTLEMENT FAIL: {error}"),
                }
            }
            Command::CampaignActTwoLaborSettlement(operation) => {
                let civic_artifact = self.campaign.act_two_civic_consequence_artifact();
                match self.campaign.complete_act_two_labor_settlement(
                    &self.player.id,
                    self.player.pos,
                    operation,
                    &self.learning_events,
                ) {
                    Ok(()) => {
                        let civic_artifact = civic_artifact.expect(
                            "successful Tidegate labor settlement preserves Phase-12 artifact",
                        );
                        let decision = act_two_labor_settlement_decision(civic_artifact, operation)
                            .expect(
                                "successful Tidegate labor settlement uses an available operation",
                            );
                        self.status = format!(
                            "TIDEGATE LABOR SETTLEMENT COMPLETE: case.relay-17-tidegate-shift-settlement operation={} phase12-operation={} phase12-artifact={} local-artifact={} relief-loading-capacity-remaining={} labor-duty-completed={} unresolved-load-observed={} emergency-authority-ticks={} // {}",
                            operation.key(),
                            self.campaign
                                .act_two_civic_consequence_operation()
                                .expect("Phase-13 preserves Phase-12 operation")
                                .key(),
                            civic_artifact.key(),
                            decision.local_artifact.key(),
                            self.campaign.phase_three_relief_capacity(),
                            self.campaign.act_two_labor_duty_completed(),
                            self.campaign.act_two_unresolved_load_observed(),
                            self.campaign.act_two_emergency_authority_ticks(),
                            decision.consequence,
                        );
                    }
                    Err(error) => self.status = format!("TIDEGATE LABOR SETTLEMENT FAIL: {error}"),
                }
            }
            Command::CampaignActTwoPublicResource(operation) => {
                let labor_artifact = self.campaign.act_two_labor_settlement_artifact();
                match self.campaign.complete_act_two_public_resource_consequence(
                    &self.player.id,
                    self.player.pos,
                    operation,
                    &self.learning_events,
                ) {
                    Ok(()) => {
                        let labor_artifact = labor_artifact.expect(
                            "successful Breakwater public-resource consequence preserves Phase-13 artifact",
                        );
                        let decision = act_two_public_resource_decision(labor_artifact, operation)
                            .expect(
                                "successful Breakwater public-resource consequence uses an available operation",
                            );
                        self.status = format!(
                            "BREAKWATER PUBLIC RESOURCE COMPLETE: case.relay-17-breakwater-public-resource operation={} civic-actor=npc.mara-keene phase13-operation={} phase13-artifact={} local-artifact={} review-bench-capacity-remaining={} public-allocation-completed={} public-accountability-observed={} labor-duty-completed={} unresolved-load-observed={} emergency-authority-ticks={} // {}",
                            operation.key(),
                            self.campaign
                                .act_two_labor_settlement_operation()
                                .expect("Phase-14 preserves Phase-13 operation")
                                .key(),
                            labor_artifact.key(),
                            decision.local_artifact.key(),
                            self.campaign
                                .faction(crate::campaign::FactionId::ReviewBench)
                                .capacity,
                            self.campaign.act_two_public_resource_allocation_completed(),
                            self.campaign.act_two_public_accountability_observed(),
                            self.campaign.act_two_labor_duty_completed(),
                            self.campaign.act_two_unresolved_load_observed(),
                            self.campaign.act_two_emergency_authority_ticks(),
                            decision.consequence,
                        );
                    }
                    Err(error) => self.status = format!("BREAKWATER PUBLIC RESOURCE FAIL: {error}"),
                }
            }
            Command::CampaignActTwoCivicDocket(operation) => {
                let public_artifact = self.campaign.act_two_public_resource_artifact();
                let capacity_before = self
                    .campaign
                    .faction(crate::campaign::FactionId::ReviewBench)
                    .capacity;
                match self.campaign.complete_act_two_civic_docket_consequence(
                    &self.player.id,
                    self.player.pos,
                    operation,
                    &self.learning_events,
                ) {
                    Ok(()) => {
                        let public_artifact = public_artifact
                            .expect("successful Registry civic docket preserves Phase-14 artifact");
                        let decision = act_two_civic_docket_decision(public_artifact, operation)
                            .expect("successful Registry civic docket uses an available operation");
                        self.status = format!(
                            "REGISTRY CIVIC DOCKET COMPLETE: case.relay-17-registry-civic-docket operation={} registry-actor=npc.mira-voss phase14-operation={} phase14-artifact={} local-artifact={} review-bench-capacity-remaining={} civic-review-admitted={} civic-accountability-recorded={} public-allocation-completed={} public-accountability-observed={} emergency-authority-ticks={} // {}",
                            operation.key(),
                            self.campaign
                                .act_two_public_resource_operation()
                                .expect("Phase-15 preserves Phase-14 operation")
                                .key(),
                            public_artifact.key(),
                            decision.local_artifact.key(),
                            self.campaign
                                .faction(crate::campaign::FactionId::ReviewBench)
                                .capacity,
                            self.campaign.act_two_civic_docket_review_admitted(),
                            self.campaign.act_two_civic_docket_accountability_recorded(),
                            self.campaign.act_two_public_resource_allocation_completed(),
                            self.campaign.act_two_public_accountability_observed(),
                            self.campaign.act_two_emergency_authority_ticks(),
                            decision.consequence,
                        );
                        debug_assert_eq!(
                            self.campaign
                                .faction(crate::campaign::FactionId::ReviewBench)
                                .capacity,
                            capacity_before,
                            "Phase-15 must not double-spend the Phase-14 Review Bench allocation",
                        );
                    }
                    Err(error) => self.status = format!("REGISTRY CIVIC DOCKET FAIL: {error}"),
                }
            }
            Command::CampaignActTwoPublicNotice(operation) => {
                let docket_artifact = self.campaign.act_two_civic_docket_artifact();
                let review_capacity_before = self
                    .campaign
                    .faction(crate::campaign::FactionId::ReviewBench)
                    .capacity;
                let meshwright_capacity_before = self
                    .campaign
                    .faction(crate::campaign::FactionId::Meshwrights)
                    .capacity;
                match self.campaign.complete_act_two_public_notice_consequence(
                    &self.player.id,
                    self.player.pos,
                    operation,
                    &self.learning_events,
                ) {
                    Ok(()) => {
                        let docket_artifact = docket_artifact.expect(
                            "successful Public Key Lab publication preserves Phase-15 artifact",
                        );
                        let decision = act_two_public_notice_decision(docket_artifact, operation)
                            .expect(
                                "successful Public Key Lab publication uses an available operation",
                            );
                        self.status = format!(
                            "PUBLIC KEY LAB CIVIC NOTICE COMPLETE: case.relay-17-public-key-lab-audit-index operation={} public-actor=npc.jun-park phase15-operation={} phase15-artifact={} local-artifact={} review-bench-capacity-remaining={} meshwright-capacity-remaining={} civic-review-admitted={} civic-accountability-recorded={} review-notice-published={} accountability-index-published={} public-visibility-recorded={} emergency-authority-ticks={} // {}",
                            operation.key(),
                            self.campaign
                                .act_two_civic_docket_operation()
                                .expect("Phase-16 preserves Phase-15 operation")
                                .key(),
                            docket_artifact.key(),
                            decision.local_artifact.key(),
                            self.campaign
                                .faction(crate::campaign::FactionId::ReviewBench)
                                .capacity,
                            self.campaign
                                .faction(crate::campaign::FactionId::Meshwrights)
                                .capacity,
                            self.campaign.act_two_civic_docket_review_admitted(),
                            self.campaign.act_two_civic_docket_accountability_recorded(),
                            self.campaign.act_two_public_review_notice_published(),
                            self.campaign.act_two_public_accountability_index_published(),
                            self.campaign.act_two_public_visibility_recorded(),
                            self.campaign.act_two_emergency_authority_ticks(),
                            decision.consequence,
                        );
                        debug_assert_eq!(
                            self.campaign
                                .faction(crate::campaign::FactionId::ReviewBench)
                                .capacity,
                            review_capacity_before,
                            "Phase-16 must not spend Review Bench capacity",
                        );
                        debug_assert_eq!(
                            self.campaign
                                .faction(crate::campaign::FactionId::Meshwrights)
                                .capacity,
                            meshwright_capacity_before,
                            "Phase-16 civic publication changes Meshwright trust, not capacity",
                        );
                    }
                    Err(error) => {
                        self.status = format!("PUBLIC KEY LAB CIVIC NOTICE FAIL: {error}")
                    }
                }
            }
            Command::VoluntaryContractInspect(contract) => {
                self.inspect_voluntary_contract(contract)
            }
            Command::VoluntaryContractDecide(contract, decision) => {
                self.decide_voluntary_contract(contract, decision)
            }
            Command::CampaignBranch(branch) => self.commit_campaign_branch(branch),
            Command::ContractInspect(contract) => {
                match self
                    .campaign
                    .inspect_contract(&self.player.id, self.player.pos, contract)
                {
                    Ok(_) => self.status = self.campaign.contract_detail(contract),
                    Err(error) => self.status = format!("STORY LOCK: {error}"),
                }
            }
            Command::ContractSign(contract) => {
                match self
                    .campaign
                    .sign_contract(&self.player.id, self.player.pos, contract)
                {
                    Ok(()) => {
                        self.status = format!(
                            "CONTRACT SIGNED: {} authenticity=valid consent=structurally-constrained // a valid signature proves the record was signed, not that refusal was materially free",
                            contract.key()
                        );
                    }
                    Err(error) => self.status = format!("STORY LOCK: {error}"),
                }
            }
            Command::CampaignReason(argument, verdict) => {
                match self.campaign.classify_inference(
                    &self.player.id,
                    self.player.pos,
                    argument,
                    verdict,
                ) {
                    Ok(()) => {
                        self.status = format!(
                            "ARGUMENT PASS: {} verdict={} score=100 // {} // acquired {} as unverified signed evidence",
                            argument.key(),
                            verdict.key(),
                            SIGNATURE_CONSENT_ARGUMENT.explanation,
                            EXCEPTION_NOTICE_07.id.key()
                        );
                    }
                    Err(error) => self.status = format!("ARGUMENT FAIL: score=0 // {error}"),
                }
            }
            Command::EvidenceSummary => self.status = self.campaign.evidence_summary(),
            Command::EvidenceVerify(evidence) => {
                match self
                    .campaign
                    .verify_evidence(&self.player.id, self.player.pos, evidence)
                {
                    Ok(()) => {
                        self.status = format!(
                            "EVIDENCE VERIFIED: {} signer={} fingerprint={} authenticity=valid // cryptographic authenticity does not itself prove consent, justice, or policy legitimacy",
                            evidence.key(),
                            EXCEPTION_NOTICE_07.signer,
                            EXCEPTION_NOTICE_07.fingerprint
                        );
                    }
                    Err(error) => self.status = format!("VERIFY DENIED: {error}"),
                }
            }
            Command::CivicPresent(evidence) => {
                match self
                    .campaign
                    .present_evidence(&self.player.id, self.player.pos, evidence)
                {
                    Ok(()) => {
                        let harbor = self
                            .campaign
                            .faction(crate::campaign::FactionId::HarborMutual);
                        let charter = self
                            .campaign
                            .faction(crate::campaign::FactionId::CharterLeague);
                        self.status = format!(
                            "CIVIC DELTA: {} presented to faction.harbor-mutual; study-cell=open harbor-trust={} coalition=true charter-trust={} unchanged // first public contest complete",
                            evidence.key(), harbor.trust_basis_points, charter.trust_basis_points
                        );
                    }
                    Err(error) => self.status = format!("CIVIC LOCK: {error}"),
                }
            }
            Command::Factions => {
                self.status = format!("FACTIONS: {}", self.campaign.faction_summary())
            }
        }
        false
    }

    fn campaign_summary(&self) -> String {
        let base = self.campaign.summary();
        match self.campaign.current_objective() {
            CampaignObjectiveId::CompleteKnowledgeCircuit => {
                let missing = self.campaign_knowledge_missing();
                if missing.is_empty() {
                    format!("{base} | crypto-gate=ready; talk jun at 36,16")
                } else {
                    format!("{base} | crypto-gate missing=[{}]", missing.join(","))
                }
            }
            CampaignObjectiveId::BreakwaterReviewComplete => {
                let missing = self.institutional_learning_missing();
                if missing.is_empty() {
                    format!(
                        "{base} | later-branch-prerequisite=missing:{}; institutional-learning=ready at K",
                        crate::campaign::CampaignKnowledgeReceiptId::InstitutionalReasoning.key()
                    )
                } else {
                    format!(
                        "{base} | later-branch-prerequisite=missing:{}; institutional-learning missing=[{}]",
                        crate::campaign::CampaignKnowledgeReceiptId::InstitutionalReasoning.key(),
                        missing.join(",")
                    )
                }
            }
            CampaignObjectiveId::LaterActTwoBranchReady => {
                let receipt = self
                    .campaign
                    .act_two_knowledge_receipt()
                    .expect("ready objective carries institutional receipt");
                format!(
                    "{base} | later-branch-prerequisite=ready:{} learning-cursor={} mastery-node={}",
                    receipt.id.key(),
                    receipt.learning_event_sequence,
                    receipt.mastery_node.0,
                )
            }
            _ => base,
        }
    }

    fn campaign_talk(&mut self, actor: NamedActorId) {
        let definition = actor_definition(actor);
        if !within_interaction_radius(self.player.pos, definition.location.coord()) {
            self.status = format!(
                "STORY LOCK: {} is at {},{}; move into reach before talk {}.",
                definition.name,
                definition.location.coord().x,
                definition.location.coord().y,
                actor.key(),
            );
            return;
        }

        match actor {
            NamedActorId::MiraVoss => {
                if self.campaign.act_two_public_resource_artifact().is_some() {
                    self.status = self
                        .campaign
                        .civic_docket_result_summary()
                        .unwrap_or_else(|| self.campaign.civic_docket_summary());
                    return;
                }
                if self.campaign.act_two_hearing_remedy().is_some() {
                    self.status = self
                        .campaign
                        .implementation_day_result_summary()
                        .unwrap_or_else(|| self.campaign.implementation_day_summary());
                    return;
                }
                if self.campaign.act_two_knowledge_receipt().is_some() {
                    if let Some(choice) = self.campaign.act_two_institutional_choice() {
                        let definition = act_two_institutional_choice(choice);
                        self.status = format!(
                            "MIRA VOSS: institutional design already committed as {} // {} // appeal-scope={} exit-guarantee={} emergency-authority-ticks={} // Jun Park has authenticated Relay-17's handoff record at the Public Key Lab; his case tests whether this design preserves continuity without turning provenance into entitlement.",
                            choice.key(),
                            definition.consequence,
                            self.campaign.act_two_appeal_scope(),
                            self.campaign.act_two_voluntary_exit_guarantee(),
                            self.campaign.act_two_emergency_authority_ticks(),
                        );
                    } else {
                        self.status = format!(
                            "MIRA VOSS: {} // disagreement={} // {}",
                            definition.motivation,
                            definition.disagreement,
                            self.campaign.institutional_design_summary(),
                        );
                    }
                    return;
                }
                match self
                    .campaign
                    .meet_actor(actor, &self.player.id, self.player.pos)
                {
                    Ok(_) => {
                        self.status = format!(
                            "MIRA VOSS: {} // disagreement={} // {}",
                            definition.motivation,
                            definition.disagreement,
                            self.campaign.dialogue_summary(),
                        );
                    }
                    Err(error) => self.status = format!("STORY LOCK: {error}"),
                }
            }
            NamedActorId::JunPark => {
                if self.campaign.act_two_civic_docket_artifact().is_some() {
                    self.status = self
                        .campaign
                        .public_notice_result_summary()
                        .unwrap_or_else(|| self.campaign.public_notice_summary());
                    return;
                }
                if self.campaign.act_two_institutional_choice().is_some() {
                    self.status = self
                        .campaign
                        .credential_handoff_result_summary()
                        .unwrap_or_else(|| self.campaign.credential_handoff_case_summary());
                    return;
                }
                if !self.campaign.registry_dialogue_resolved() {
                    self.status =
                        "STORY LOCK: resolve Mira's Registry scope argument before Jun audits the crypto circuit."
                            .into();
                    return;
                }
                if self.campaign.knowledge_gate_learning_sequence().is_some() {
                    self.status = format!(
                        "JUN PARK: crypto circuit receipt already recorded at learning cursor {:?}; counter-contract review is open.",
                        self.campaign.knowledge_gate_learning_sequence(),
                    );
                    return;
                }
                let missing = self.campaign_knowledge_missing();
                if !missing.is_empty() {
                    self.status = format!(
                        "KNOWLEDGE LOCK: Jun needs existing learning authority [{}]; use quest rsa, quest elgamal, and quest synthesis at K. No campaign-only mastery score exists.",
                        missing.join(","),
                    );
                    return;
                }
                let cursor = self.mastery.last_learning_event_sequence();
                match self
                    .campaign
                    .record_knowledge_gate(&self.player.id, self.player.pos, cursor)
                {
                    Ok(()) => {
                        self.status = format!(
                            "JUN PARK: CRYPTO CIRCUIT VERIFIED learning-cursor={} // RSA+ElGamal complete; identity-trust+authenticated-exchange mastered // inspect story compacts, then visit Imani or Sable.",
                            cursor,
                        );
                    }
                    Err(error) => self.status = format!("STORY LOCK: {error}"),
                }
            }
            NamedActorId::ImaniCross | NamedActorId::SableQuine => {
                if actor == NamedActorId::ImaniCross
                    && self.campaign.act_two_public_reasoning_artifact().is_some()
                {
                    self.status = self
                        .campaign
                        .public_answerability_result_summary()
                        .unwrap_or_else(|| self.campaign.public_answerability_summary());
                    return;
                }
                if actor == NamedActorId::SableQuine
                    && self.campaign.act_two_civic_watch_artifact().is_some()
                {
                    self.status = self
                        .campaign
                        .public_annotation_result_summary()
                        .unwrap_or_else(|| self.campaign.public_annotation_summary());
                    return;
                }
                if actor == NamedActorId::ImaniCross
                    && self.campaign.act_two_public_notice_artifact().is_some()
                {
                    self.status = self
                        .campaign
                        .civic_watch_result_summary()
                        .unwrap_or_else(|| self.campaign.civic_watch_summary());
                    return;
                }
                if actor == NamedActorId::SableQuine
                    && self.campaign.act_two_implementation_artifact().is_some()
                {
                    self.status = self
                        .campaign
                        .counterparty_reliance_result_summary()
                        .unwrap_or_else(|| self.campaign.counterparty_reliance_summary());
                    return;
                }
                if actor == NamedActorId::ImaniCross
                    && self.campaign.act_two_counterparty_response().is_some()
                {
                    self.status = self
                        .campaign
                        .downstream_obligation_result_summary()
                        .unwrap_or_else(|| self.campaign.downstream_obligation_summary());
                    return;
                }
                if actor == NamedActorId::ImaniCross
                    && self.campaign.act_two_hearing_remedy().is_some()
                {
                    self.status = self
                        .campaign
                        .implementation_day_result_summary()
                        .unwrap_or_else(|| self.campaign.implementation_day_summary());
                    return;
                }
                if self.campaign.knowledge_gate_learning_sequence().is_none() {
                    self.status = format!(
                        "{}: {} // STORY LOCK: finish Jun's crypto circuit before this counter-contract can become actionable.",
                        definition.name.to_ascii_uppercase(),
                        definition.motivation,
                    );
                    return;
                }
                let branch = match actor {
                    NamedActorId::ImaniCross => ActOneBranchId::HarborPublicLedger,
                    NamedActorId::SableQuine => ActOneBranchId::CharterCounterCompact,
                    _ => unreachable!(),
                };
                let branch_def = branch_definition(branch);
                let compact = contract_definition(branch_def.contract);
                self.status = format!(
                    "{}: {} // pitch={} // tradeoff={} // compact={} benefit={} refusal={:?}",
                    definition.name.to_ascii_uppercase(),
                    definition.motivation,
                    branch_def.pitch,
                    branch_def.tradeoff,
                    compact.id.key(),
                    compact.service_or_benefit,
                    compact.refusal,
                );
            }
        }
    }

    fn campaign_post_talk(&mut self, actor: PostActOneActorId) {
        let definition = post_act_one_actor_definition(actor);
        if !within_interaction_radius(self.player.pos, TIDEGATE_SWITCHYARD.coord) {
            self.status = format!(
                "STORY LOCK: {} is at {},{}; move into reach before talk {}.",
                definition.name,
                TIDEGATE_SWITCHYARD.coord.x,
                TIDEGATE_SWITCHYARD.coord.y,
                actor.key(),
            );
            return;
        }
        if self.campaign.branch().is_none() {
            self.status = format!(
                "{}: STORY LOCK: finish either qualified Act-I branch before Tidegate.",
                definition.name.to_ascii_uppercase(),
            );
            return;
        }

        match actor {
            PostActOneActorId::RafiSoren => {
                if self.campaign.act_two_public_annotation_artifact().is_some() {
                    self.status = self
                        .campaign
                        .public_reasoning_result_summary()
                        .unwrap_or_else(|| self.campaign.public_reasoning_summary());
                    return;
                }
                if !self.campaign.post_act_one_entered() {
                    match self
                        .campaign
                        .enter_post_act_one(actor, &self.player.id, self.player.pos)
                    {
                        Ok(_) => {
                            self.status = format!(
                                "RAFI SOREN: {} // disagreement={} // {}",
                                definition.motivation,
                                definition.disagreement,
                                self.campaign.phase_three_scope_dialogue_summary(),
                            );
                        }
                        Err(error) => self.status = format!("STORY LOCK: {error}"),
                    }
                } else if !self.campaign.phase_three_scope_resolved() {
                    self.status = format!(
                        "RAFI SOREN: {} // disagreement={} // {}",
                        definition.motivation,
                        definition.disagreement,
                        self.campaign.phase_three_scope_dialogue_summary(),
                    );
                } else {
                    self.status = format!(
                        "RAFI SOREN: emergency scope is bounded; ordinary legitimacy remains contestable // {}",
                        self.campaign.phase_three_bargain_dialogue_summary(),
                    );
                }
            }
            PostActOneActorId::TamsinVale | PostActOneActorId::NiaCalder => {
                if actor == PostActOneActorId::TamsinVale
                    && self.campaign.act_two_civic_consequence_artifact().is_some()
                {
                    self.status = self
                        .campaign
                        .labor_settlement_result_summary()
                        .unwrap_or_else(|| self.campaign.labor_settlement_summary());
                    return;
                }
                if actor == PostActOneActorId::NiaCalder
                    && self.campaign.act_two_downstream_artifact().is_some()
                {
                    self.status = self
                        .campaign
                        .civic_consequence_result_summary()
                        .unwrap_or_else(|| self.campaign.civic_consequence_summary());
                    return;
                }
                if !self.campaign.post_act_one_entered() {
                    self.status = format!(
                        "{}: STORY LOCK: talk Rafi first so the emergency order and its scope are on the record.",
                        definition.name.to_ascii_uppercase(),
                    );
                    return;
                }
                let next = if self.campaign.phase_three_scope_resolved() {
                    self.campaign.phase_three_bargain_dialogue_summary()
                } else {
                    "Resolve dialogue.tidegate-emergency-scope first; material bargaining does not erase the record/inference distinction.".into()
                };
                self.status = format!(
                    "{}: {} // disagreement={} // {}",
                    definition.name.to_ascii_uppercase(),
                    definition.motivation,
                    definition.disagreement,
                    next,
                );
            }
        }
    }

    fn campaign_knowledge_missing(&self) -> Vec<String> {
        let graph = MasteryGraph::canonical().expect("canonical mastery graph is valid");
        ACT_ONE_KNOWLEDGE_GATE
            .iter()
            .filter_map(|requirement| match *requirement {
                KnowledgeRequirement::QuestComplete(quest) => {
                    (!self.player.crypto_quests.progress(quest).completed())
                        .then(|| quest.key().to_string())
                }
                KnowledgeRequirement::MasteryAtLeast(node, threshold) => {
                    let progress = self.mastery.progress(node);
                    let ready = progress.is_some_and(|progress| {
                        progress.evidence_basis_points >= threshold
                            && self.mastery.node_mastered(&graph, node)
                    });
                    (!ready).then(|| {
                        let key = graph.node(node).map(|node| node.key).unwrap_or("unknown");
                        format!("{key}>={threshold}")
                    })
                }
            })
            .collect()
    }

    fn institutional_learning_missing(&self) -> Vec<String> {
        let graph = MasteryGraph::canonical().expect("canonical mastery graph is valid");
        let mut missing = Vec::new();
        for quest in [QuestId::RsaWorkshop, QuestId::ElGamalRelay] {
            if !self.player.crypto_quests.progress(quest).completed() {
                missing.push(quest.key().to_string());
            }
        }
        for node in [PKC_IDENTITY_TRUST, PKC_AUTHENTICATED_EXCHANGE] {
            if !self.mastery.node_mastered(&graph, node) {
                missing.push(
                    graph
                        .node(node)
                        .expect("canonical institutional prerequisite exists")
                        .key
                        .to_string(),
                );
            }
        }
        missing
    }

    fn inspect_voluntary_contract(&mut self, contract: ActOneContractId) {
        let definition = contract_definition(contract);
        match self
            .campaign
            .inspect_voluntary_contract(&self.player.id, self.player.pos, contract)
        {
            Ok(_) => {
                self.status = format!(
                    "COMPACT {} [{}]: issuer={} benefit={} // signature={} // refusal={:?} // contest={} // state={}",
                    definition.id.key(),
                    definition.title,
                    definition.issuer,
                    definition.service_or_benefit,
                    definition.signature_meaning,
                    definition.refusal,
                    definition.contest_path,
                    self.campaign.voluntary_contract_state(contract).label(),
                );
            }
            Err(error) => self.status = format!("STORY LOCK: {error}"),
        }
    }

    fn decide_voluntary_contract(
        &mut self,
        contract: ActOneContractId,
        decision: VoluntaryContractDecision,
    ) {
        let definition = contract_definition(contract);
        match self.campaign.decide_voluntary_contract(
            &self.player.id,
            self.player.pos,
            contract,
            decision,
        ) {
            Ok(()) => {
                self.status = format!(
                    "COMPACT DECISION: {}={} // refusal preserves unrelated civic access={} // consequence={:?} // next=branch harbor|charter at the matching actor site",
                    definition.id.key(),
                    decision.key(),
                    definition.refusal.preserves_unrelated_civic_access(),
                    definition.refusal,
                );
            }
            Err(error) => self.status = format!("STORY LOCK: {error}"),
        }
    }

    fn commit_campaign_branch(&mut self, branch: ActOneBranchId) {
        let definition = branch_definition(branch);
        match self
            .campaign
            .commit_branch(&self.player.id, self.player.pos, branch)
        {
            Ok(reward) => {
                self.apply_campaign_reward(reward);
                let effects = definition
                    .effects
                    .iter()
                    .map(|effect| {
                        format!(
                            "{} trust{:+} cap{:+}",
                            effect.tendency.key(),
                            effect.trust_delta,
                            effect.capacity_delta,
                        )
                    })
                    .collect::<Vec<_>>()
                    .join(",");
                self.status = format!(
                    "ACT I COMPLETE: {} // unlock={} // reward xp+{} rep+{} insight+{} parts+{} trust+{} // effects=[{}] // sequel={}",
                    branch.key(),
                    definition.unlock.key(),
                    reward.xp,
                    reward.reputation,
                    reward.insight,
                    reward.cipher_parts,
                    reward.trust_marks,
                    effects,
                    definition.sequel_seed,
                );
            }
            Err(error) => self.status = format!("STORY LOCK: {error}"),
        }
    }

    fn apply_campaign_reward(&mut self, reward: RewardDef) {
        self.player.xp = self.player.xp.saturating_add(reward.xp);
        self.player.reputation = self.player.reputation.saturating_add(reward.reputation);
        self.player.resources.insight =
            self.player.resources.insight.saturating_add(reward.insight);
        self.player.resources.cipher_parts = self
            .player
            .resources
            .cipher_parts
            .saturating_add(reward.cipher_parts);
        self.player.resources.trust_marks = self
            .player
            .resources
            .trust_marks
            .saturating_add(reward.trust_marks);
    }

    fn move_player(&mut self, dx: i32, dy: i32) {
        let next = self.player.pos.offset(dx, dy);
        let before_district = self.world.district(self.player.pos);
        let next_district = self.world.district(next);
        if self.session_role == SessionRole::Player
            && before_district == Some(DistrictId::ArchiveAnnex)
            && next_district == Some(DistrictId::SignalVault)
            && !self.exploration.signal_gate_unlocked()
        {
            self.status = "SIGNAL GATE LOCK: collect both ! signal caches in Archive Annex, then use visit beside = to spend two signal-shards.".into();
            return;
        }
        if self.world.is_passable(next) {
            self.player.pos = next;
            if self.session_role == SessionRole::Observer {
                self.status = format!(
                    "OBSERVE STEP: {},{} district={} // semantic clock unchanged",
                    next.x,
                    next.y,
                    next_district.map_or("outside", DistrictId::key)
                );
                return;
            }
            let phase = self.exploration.advance();
            self.status = format!("STEP: {},{}", next.x, next.y);
            if phase.changed() {
                self.status.push_str(&format!(
                    " // PULSE SHIFT: {} -> {}",
                    phase.before.key(),
                    phase.after.key()
                ));
            }
            if before_district != next_district {
                if let Some(district) = next_district {
                    if let Some(reward) = self.exploration.enter_district(district) {
                        self.status = format!(
                            "DISTRICT TRANSIT: {} // visited={}/{} street-cred+{} // {}",
                            district.label(),
                            reward.visited_districts,
                            DistrictId::ALL.len(),
                            reward.street_cred,
                            district.atmosphere()
                        );
                    } else {
                        self.status
                            .push_str(&format!(" // DISTRICT {}", district.label()));
                    }
                }
            }
            if let Some(hazard) = self.world.hazard_at(next).copied() {
                let outcome = self.exploration.apply_hazard(hazard.kind);
                if outcome.pressure == 0 {
                    self.status.push_str(&format!(
                        " // HAZARD DORMANT: {} [{}] phase={}",
                        hazard.name,
                        hazard.kind.key(),
                        outcome.phase.key()
                    ));
                } else if outcome.desynced {
                    let district = next_district.unwrap_or(DistrictId::CypherYard);
                    let recovery = desync_recovery_coord(district);
                    self.player.pos = recovery;
                    self.status = format!(
                        "HAZARD DESYNC: {} [{}] pressure={} integrity {}->{} // pulse={} // rerouted to {},{}; seek ~ study mats or : neon grid for +1 integrity per safe step",
                        hazard.name,
                        hazard.kind.key(),
                        outcome.pressure,
                        outcome.integrity_before,
                        outcome.integrity_after,
                        outcome.phase.key(),
                        recovery.x,
                        recovery.y
                    );
                    return;
                } else {
                    self.status.push_str(&format!(
                        " // HAZARD HIT: {} [{}] pressure={} integrity {}->{}",
                        hazard.name,
                        hazard.kind.key(),
                        outcome.pressure,
                        outcome.integrity_before,
                        outcome.integrity_after
                    ));
                }
            } else if matches!(
                self.world.tile(next),
                Some(MaterialId::StudyMat | MaterialId::NeonGrid)
            ) {
                let restored = self.exploration.recharge_signal_integrity(1);
                if restored > 0 {
                    self.status.push_str(&format!(
                        " // SIGNAL GROUND +{restored} integrity={}/{}",
                        self.exploration.signal_integrity(),
                        MAX_SIGNAL_INTEGRITY
                    ));
                }
            }
            self.discover_current_landmark();
        } else {
            self.status = format!("BLOCKED: {},{} is solid.", next.x, next.y);
        }
    }

    fn select_material(&mut self, key: &str) {
        let Some(material) = MaterialId::from_key(key) else {
            self.status = format!("UNKNOWN MATERIAL: '{key}'");
            return;
        };
        if !material.def().buildable {
            self.status = format!("LOCKED: {} is world-owned.", material.def().key);
            return;
        }
        if let Some((domain, required)) = material.def().unlock {
            let level = self.player.knowledge.level(domain);
            if level < required {
                self.status = format!(
                    "KNOWLEDGE LOCK: {} needs {} mastery {} (you have {}).",
                    material.def().key,
                    domain.label(),
                    required,
                    level
                );
                return;
            }
        }
        self.selected_material = material;
        self.status = format!("KIT SELECT: {}", material.def().key);
    }

    fn build_stamp(&mut self, stamp: StampId, origin: Coord) {
        for material in stamp_required_materials(stamp) {
            if let Some((domain, required)) = material.def().unlock {
                if self.player.knowledge.level(domain) < required {
                    self.status = format!(
                        "KNOWLEDGE LOCK: stamp {} needs {} mastery {}.",
                        stamp.key(),
                        domain.label(),
                        required
                    );
                    return;
                }
            }
        }
        if stamp == StampId::TrustSigil && self.player.resources.trust_marks == 0 {
            self.status = "RESOURCE LOCK: trust-sigil needs one trust-mark earned by completing a crypto quest.".into();
            return;
        }
        if self.build(EditOperation::Stamp { origin, stamp }) && stamp == StampId::TrustSigil {
            self.player.resources.trust_marks -= 1;
            self.status
                .push_str("; spent 1 trust-mark on signed-wall provenance");
        }
    }

    fn build(&mut self, operation: EditOperation) -> bool {
        if self.mode != GameMode::Builder {
            self.status = "BUILDER OFF: use 'build on' first.".into();
            return false;
        }
        match self.world.apply_edit_authorized(
            &self.player.id,
            operation,
            &[self.player.pos],
            self.governance.revision(),
        ) {
            Ok(event) => {
                let count = event.changes.len();
                let event_id = event.event_id;
                let revision = event.revision;
                let governance_revision = event
                    .governance_revision
                    .expect("new local edits always carry governance provenance");
                self.events.push(event);
                if self.events.len() > EVENT_LOG_LIMIT {
                    self.events.remove(0);
                }
                self.status = format!(
                    "WORLD DELTA: node {} event {} -> world-rev {} under gov-rev {} ({} cells)",
                    event_id.node, event_id.sequence, revision, governance_revision, count
                );
                let phase = self.exploration.advance();
                if phase.changed() {
                    self.status
                        .push_str(&format!(" // PULSE {}", phase.after.key()));
                }
                true
            }
            Err(error) => {
                self.status = format!("EDIT DENIED: {error}");
                false
            }
        }
    }

    fn start_quest(&mut self, quest: QuestId) {
        let Some(lab) = self.key_exchange_lab() else {
            self.status = "LOCATION LOCK: Key Exchange Lab is missing from this world.".into();
            return;
        };
        if !within_interaction_radius(self.player.pos, lab.coord) {
            self.status = format!(
                "LOCATION LOCK: {} starts at Key Exchange Lab K {},{}; move onto/next to K and use interact.",
                quest.label(), lab.coord.x, lab.coord.y
            );
            return;
        }
        if quest == QuestId::InstitutionalReasoning {
            if self.campaign.act_two_review().is_none() {
                self.status = "STORY LOCK: institutional reasoning unlocks only after Breakwater ordinary review; no campaign-local quiz shortcut exists.".into();
                return;
            }
            if self.campaign.act_two_knowledge_receipt().is_some() {
                self.status = "QUEST COMPLETE: the institutional reasoning receipt is already authoritative for the later Act-II prerequisite.".into();
                return;
            }
            let missing = self.institutional_learning_missing();
            if !missing.is_empty() {
                self.status = format!(
                    "MASTERY LOCK: institutional reasoning requires canonical RSA+ElGamal completion and PKC identity/exchange mastery; missing=[{}]",
                    missing.join(",")
                );
                return;
            }
        }
        self.player.topic_focus = quest.topic();
        match self.player.crypto_quests.activate(quest) {
            Some(stage) => {
                self.status = format!(
                    "QUEST {} [{}/4] {} // {} // {}",
                    quest.label(),
                    stage.index + 1,
                    stage.title,
                    stage.prompt,
                    stage.synthesis
                );
            }
            None => {
                self.status = format!("QUEST COMPLETE: {} already cleared.", quest.label());
            }
        }
    }

    fn answer_quest(&mut self, answer: &str, confidence: u8) {
        match self.player.crypto_quests.submit(answer, confidence) {
            Ok(attempt) => self.apply_learning_attempt(attempt),
            Err(error) => self.status = format!("ANSWER DENIED: {error}"),
        }
    }

    fn apply_learning_attempt(&mut self, attempt: QuestAttempt) {
        let domain = KnowledgeDomain::PublicKeyCrypto;
        let mastery_before = self.player.knowledge.mastery_basis_points(domain);
        self.player
            .knowledge
            .record_learning(domain, attempt.reward_score, attempt.confidence);
        let mastery_after = self.player.knowledge.mastery_basis_points(domain);

        let xp_delta = u32::from(attempt.reward_score);
        let insight_delta = u32::from(attempt.reward_score) / 20;
        let cipher_parts_delta = if attempt.advanced { 1 } else { 0 };
        let trust_marks_delta = if attempt.completed_now { 1 } else { 0 };
        let reputation_delta = if attempt.completed_now { 5 } else { 0 };

        self.player.xp = self.player.xp.saturating_add(xp_delta);
        self.player.resources.insight = self.player.resources.insight.saturating_add(insight_delta);
        self.player.resources.cipher_parts = self
            .player
            .resources
            .cipher_parts
            .saturating_add(cipher_parts_delta);
        self.player.resources.trust_marks = self
            .player
            .resources
            .trust_marks
            .saturating_add(trust_marks_delta);
        self.player.reputation = self.player.reputation.saturating_add(reputation_delta);

        let event = LearningEvent {
            event_sequence: self.next_learning_event,
            quest: attempt.quest,
            stage_index: attempt.stage_index,
            score: attempt.score,
            confidence: attempt.confidence,
            mastery_before,
            mastery_after,
            xp_delta,
            insight_delta,
            cipher_parts_delta,
            trust_marks_delta,
            reputation_delta,
            advanced: attempt.advanced,
            quest_completed: attempt.completed_now,
        };
        self.review_schedule
            .apply_learning_event(&event)
            .expect("locally generated learning events are monotonic and bounded");
        self.mastery
            .apply_learning_event(
                &MasteryGraph::canonical().expect("canonical mastery graph is valid"),
                &event,
            )
            .expect("locally generated learning events project monotonically into mastery");
        self.learning_events.push(event);
        self.next_learning_event += 1;
        if self.learning_events.len() > EVENT_LOG_LIMIT {
            self.learning_events.remove(0);
        }

        let receipt_status = if attempt.quest == QuestId::InstitutionalReasoning
            && attempt.completed_now
            && self.campaign.act_two_knowledge_receipt().is_none()
        {
            match self.campaign.record_act_two_knowledge_receipt(
                &self.player.id,
                self.player.pos,
                &self.learning_events,
            ) {
                Ok(receipt) => format!(
                    " // CAMPAIGN RECEIPT: {} learning-cursor={} mastery={} later-branch-prerequisite=ready",
                    receipt.id.key(),
                    receipt.learning_event_sequence,
                    INSTITUTIONAL_REASONED_AUTHORITY.0,
                ),
                Err(error) => format!(" // CAMPAIGN RECEIPT REJECTED: {error}"),
            }
        } else {
            String::new()
        };

        let progression = format!(
            "score={} confidence={} mastery={:.1}% xp+{} insight+{} parts+{} trust+{} rep+{}",
            attempt.score,
            attempt.confidence,
            f32::from(mastery_after) / 100.0,
            xp_delta,
            insight_delta,
            cipher_parts_delta,
            trust_marks_delta,
            reputation_delta
        );
        self.status = if attempt.completed_now {
            format!(
                "QUEST CLEAR: {} // {} // crypto build unlocks follow mastery; trust-sigil resource awarded{}",
                attempt.quest.label(), progression, receipt_status
            )
        } else if attempt.advanced {
            let next = attempt
                .next_stage
                .expect("advanced non-final quest has next stage");
            format!(
                "STAGE PASS: {} // {} // NEXT [{}/4] {}: {}",
                attempt.stage_title,
                progression,
                next.index + 1,
                next.title,
                next.prompt
            )
        } else {
            format!(
                "PARTIAL CREDIT: {} // {} // need score >=60; retry current stage",
                attempt.stage_title, progression
            )
        };
    }

    fn use_entity(&mut self, key: &str) {
        let Some(entity) = SemanticEntityId::from_key(key) else {
            self.status = format!("UNKNOWN ENTITY: '{key}'; use nearby for stable entity ids.");
            return;
        };
        let graph = MasteryGraph::canonical().expect("canonical mastery graph is valid");
        let event = match self.interactions.plan_use(
            &graph,
            &self.mastery,
            entity,
            InteractionActor {
                id: &self.player.id,
                coord: self.player.pos,
                trust_marks: self.player.resources.trust_marks,
            },
            self.next_interaction_event,
        ) {
            Ok(event) => event,
            Err(error) => {
                self.status = self.interaction_error_status(&graph, error);
                return;
            }
        };

        if let Err(error) = self.interactions.apply_event(
            &graph,
            &mut self.mastery,
            &mut self.player.resources.trust_marks,
            &event,
        ) {
            self.status = format!("INTERACTION DENIED: {error}");
            return;
        }
        self.next_interaction_event = self.next_interaction_event.saturating_add(1);
        self.interaction_events.push(event.clone());
        if self.interaction_events.len() > MAX_INTERACTION_EVENTS {
            self.interaction_events.remove(0);
        }
        let synthesis = event
            .synthesis_completion
            .and_then(|id| graph.node(id))
            .map(|node| node.key)
            .unwrap_or("none");
        self.status = format!(
            "INTERACTION DELTA: #{} {} {}=>{} synthesis={} trust={}=>{}",
            event.event_sequence,
            event.entity.key(),
            event.prior_state.label(),
            event.new_state.label(),
            synthesis,
            event.trust_marks_before,
            event.trust_marks_after
        );
    }

    fn interaction_error_status(&self, graph: &MasteryGraph, error: InteractionError) -> String {
        match error {
            InteractionError::Location {
                entity,
                target,
                radius,
                ..
            } => format!(
                "LOCATION LOCK: {} @ {},{} radius={}; move into reach before use {}.",
                entity.label(),
                target.x,
                target.y,
                radius,
                entity.key()
            ),
            InteractionError::MissingPrerequisites { entity, missing } => {
                let labels = mastery_keys(graph, &missing).join(",");
                format!("GRAPH LOCK: {} missing=[{}]", entity.key(), labels)
            }
            InteractionError::ResourceLock {
                entity,
                resource,
                needed,
            } => format!(
                "RESOURCE LOCK: {} needs {} {}",
                entity.key(),
                needed,
                resource
            ),
            other => format!("INTERACTION DENIED: {other}"),
        }
    }

    fn mastery_summary(&self) -> String {
        let graph = MasteryGraph::canonical().expect("canonical mastery graph is valid");
        let nodes = graph
            .nodes()
            .map(|definition| {
                let progress = self
                    .mastery
                    .progress(definition.id)
                    .expect("canonical mastery state has every node");
                let state = if self.mastery.node_mastered(&graph, definition.id) {
                    "complete".to_string()
                } else {
                    let missing = self.mastery.missing_prerequisites(&graph, definition.id);
                    if !missing.is_empty() {
                        format!("locked({})", mastery_keys(&graph, &missing).join("+"))
                    } else if matches!(definition.source, crate::mastery::EvidenceSource::Synthesis)
                    {
                        "ready".into()
                    } else {
                        format!("evidence={}", progress.evidence_basis_points)
                    }
                };
                format!("{}={state}", definition.key)
            })
            .collect::<Vec<_>>();
        let due = self
            .mastery
            .due_nodes(&graph, self.next_learning_event)
            .len();
        format!(
            "MASTERY GRAPH: nodes={} edges={} due={} | {}",
            graph.len(),
            graph.edge_count(),
            due,
            nodes.join(" | ")
        )
    }

    fn nearby_summary(&self) -> String {
        let nearby = self.interactions.nearby(self.player.pos);
        if nearby.is_empty() {
            let locations = SEMANTIC_ENTITIES
                .iter()
                .map(|definition| {
                    format!(
                        "{}@{},{}",
                        definition.key(),
                        definition.coord.x,
                        definition.coord.y
                    )
                })
                .collect::<Vec<_>>()
                .join(" | ");
            return format!("NEARBY: none in reach; semantic stations {locations}");
        }
        let graph = MasteryGraph::canonical().expect("canonical mastery graph is valid");
        let entries = nearby
            .into_iter()
            .map(|(definition, state)| {
                let lock = match definition.id {
                    SemanticEntityId::SwitchboardKeeper => self
                        .mastery
                        .missing_prerequisites(&graph, SYNTH_VERIFIABLE_PUBLICATION),
                    SemanticEntityId::ProvenanceRelay
                        if state == crate::interaction::SemanticEntityState::RelayDormant
                            && !self
                                .mastery
                                .node_mastered(&graph, SYNTH_VERIFIABLE_PUBLICATION) =>
                    {
                        vec![SYNTH_VERIFIABLE_PUBLICATION]
                    }
                    SemanticEntityId::ProvenanceRelay => self
                        .mastery
                        .missing_prerequisites(&graph, SYNTH_CONTEXTUAL_TRUST),
                };
                let gap = if lock.is_empty() {
                    "ready".to_string()
                } else {
                    format!("missing={}", mastery_keys(&graph, &lock).join("+"))
                };
                format!("{}:{}:{gap}", definition.key(), state.label())
            })
            .collect::<Vec<_>>()
            .join(" | ");
        format!("NEARBY: {entries}")
    }

    fn interaction_event_summary(&self) -> String {
        match self.interaction_events.last() {
            Some(event) => format!(
                "INTERACTION LOG: {} kept; cursor={} latest #{} {} {}=>{} synth={} trust={}=>{}",
                self.interaction_events.len(),
                self.next_interaction_event,
                event.event_sequence,
                event.entity.key(),
                event.prior_state.label(),
                event.new_state.label(),
                event
                    .synthesis_completion
                    .map(|id| id.0.to_string())
                    .unwrap_or_else(|| "none".into()),
                event.trust_marks_before,
                event.trust_marks_after
            ),
            None => "INTERACTION LOG: no semantic entity transitions yet.".into(),
        }
    }

    fn quest_summary(&self) -> String {
        let mut parts = Vec::new();
        for quest in QuestId::ALL {
            let progress = self.player.crypto_quests.progress(quest);
            let state = if progress.completed() {
                "complete".to_string()
            } else {
                format!("stage {}/4", progress.stage() + 1)
            };
            parts.push(format!("{}={state}", quest.key()));
        }
        let active = self
            .player
            .crypto_quests
            .active()
            .map(|quest| quest.key())
            .unwrap_or("none");
        format!("QUEST BOARD: {} | active={active}", parts.join(" | "))
    }

    fn progress_summary(&self) -> String {
        let domain = KnowledgeDomain::PublicKeyCrypto;
        format!(
            "PLAYER DELTA STATE: xp={} rep={} insight={} cipher-parts={} trust-marks={} fragments={}/{} pulse={} pkc-mastery={:.1}% confidence={:.1}% level={} review-cards={}",
            self.player.xp,
            self.player.reputation,
            self.player.resources.insight,
            self.player.resources.cipher_parts,
            self.player.resources.trust_marks,
            self.exploration.discovered_sites(),
            TOTAL_EXPLORATION_SITES,
            self.exploration.phase().key(),
            f32::from(self.player.knowledge.mastery_basis_points(domain)) / 100.0,
            f32::from(self.player.knowledge.confidence_basis_points(domain)) / 100.0,
            self.player.knowledge.level(domain),
            self.review_schedule.len()
        )
    }

    fn review_summary(&self) -> String {
        let cursor = self.next_learning_event;
        let due = self.review_schedule.due_at(cursor);
        if due.is_empty() {
            match self.review_schedule.next(cursor) {
                Some(card) => format!(
                    "REVIEW SCHEDULE: cursor={} cards={} due=0 next={}:{}@{} interval={} events",
                    cursor,
                    self.review_schedule.len(),
                    card.id.quest.key(),
                    card.id.stage_index + 1,
                    card.due_event_sequence,
                    card.interval_events
                ),
                None => "REVIEW SCHEDULE: no learning cards yet; complete a Key Exchange Lab challenge stage first.".into(),
            }
        } else {
            let labels = due
                .iter()
                .map(|card| {
                    format!(
                        "{}:{}@{}",
                        card.id.quest.key(),
                        card.id.stage_index + 1,
                        card.due_event_sequence
                    )
                })
                .collect::<Vec<_>>()
                .join(",");
            format!(
                "REVIEW SCHEDULE: cursor={} cards={} due={} [{}]",
                cursor,
                self.review_schedule.len(),
                due.len(),
                labels
            )
        }
    }

    fn learning_event_summary(&self) -> String {
        match self.learning_events.last() {
            Some(event) => format!(
                "LEARNING DELTA LOG: {} kept; latest #{} {} stage={} score={} conf={} mastery={}=>{} xp+{} trust+{}",
                self.learning_events.len(),
                event.event_sequence,
                event.quest.key(),
                event.stage_index + 1,
                event.score,
                event.confidence,
                event.mastery_before,
                event.mastery_after,
                event.xp_delta,
                event.trust_marks_delta
            ),
            None => "LEARNING DELTA LOG: no challenge attempts yet.".into(),
        }
    }

    fn proposal_summary(&self) -> String {
        let summaries: Vec<String> = self
            .governance
            .proposals()
            .map(|proposal| {
                let tally = proposal.tally();
                let status = match proposal.status {
                    ProposalStatus::Open => "open",
                    ProposalStatus::Accepted => "accepted",
                    ProposalStatus::Rejected => "rejected",
                };
                format!(
                    "#{} {}={} {} y/n/a={}/{}/{} q={}",
                    proposal.id,
                    proposal.change.key(),
                    proposal.change.value_label(),
                    status,
                    tally.yes,
                    tally.no,
                    tally.abstain,
                    tally.quorum
                )
            })
            .collect();
        if summaries.is_empty() {
            "BALLOT BOARD: no proposals yet.".into()
        } else {
            format!("BALLOT BOARD: {}", summaries.join(" | "))
        }
    }

    fn event_summary(&self) -> String {
        match self.events.last() {
            Some(event) => format!(
                "DELTA LOG: {} kept; latest {}:{} world-rev {} auth-gov-rev={} changed {} cells",
                self.events.len(),
                event.event_id.node,
                event.event_id.sequence,
                event.revision,
                event
                    .governance_revision
                    .map_or_else(|| "legacy-missing".into(), |revision| revision.to_string()),
                event.changes.len()
            ),
            None => "DELTA LOG: no player edits yet.".into(),
        }
    }

    fn discover_current_landmark(&mut self) {
        let discovery = self
            .world
            .landmarks
            .iter()
            .find(|landmark| landmark.coord == self.player.pos)
            .map(|landmark| (landmark.name, landmark.domain));
        let Some((name, domain)) = discovery else {
            return;
        };
        let Some(reward) = self.exploration.discover(domain) else {
            return;
        };
        self.status = format!(
            "ARCHIVE FIND: {name} // fragment={}/{}{} // interact for context",
            reward.discovered_sites,
            TOTAL_EXPLORATION_SITES,
            reward
                .milestone
                .map(|milestone| format!(
                    " milestone={milestone} street-cred+{}",
                    reward.street_cred
                ))
                .unwrap_or_default()
        );
    }

    fn pulse_summary(&self) -> String {
        let phase = self.exploration.phase();
        let active_hazards = self
            .world
            .hazards
            .iter()
            .filter(|hazard| hazard_pressure(hazard.kind, phase) > 0)
            .count();
        format!(
            "GRID PULSE: tick={} cycle={} phase={} // {} // active-hazards={} integrity={}/{} // prime-cypher-in={} ticks",
            self.exploration.tick(),
            self.exploration.cycle(),
            phase.key(),
            phase.atmosphere(),
            active_hazards,
            self.exploration.signal_integrity(),
            MAX_SIGNAL_INTEGRITY,
            self.exploration.ticks_until_prime_cypher()
        )
    }

    fn inventory_summary(&self) -> String {
        format!(
            "KIT BAG: integrity={}/{} hazard-contacts={} desyncs={} // signal-shards={} gate={} field-notes={}/{} // insight={} cipher-parts={} trust-marks={} archive-fragments={}/{} street-cred={} cypher-tokens={} // exploration resources are local session state",
            self.exploration.signal_integrity(),
            MAX_SIGNAL_INTEGRITY,
            self.exploration.hazard_contacts(),
            self.exploration.desyncs(),
            self.exploration.signal_shards(),
            if self.exploration.signal_gate_unlocked() { "open" } else { "locked" },
            self.exploration.field_notes(),
            MAX_FIELD_NOTES,
            self.player.resources.insight,
            self.player.resources.cipher_parts,
            self.player.resources.trust_marks,
            self.exploration.discovered_sites(),
            TOTAL_EXPLORATION_SITES,
            self.exploration.street_cred(),
            self.exploration.cypher_tokens(),
        )
    }

    fn session_summary(&self) -> String {
        let district = self
            .world
            .district(self.player.pos)
            .map_or("outside", DistrictId::key);
        format!(
            "SESSION: id={} role={} district={} pos={},{} pulse={} access={}",
            self.player.id,
            self.session_role.key(),
            district,
            self.player.pos.x,
            self.player.pos.y,
            self.exploration.phase().key(),
            if self.session_role.can_mutate() {
                "play+build+learn+govern"
            } else {
                "observe-only"
            }
        )
    }

    fn district_summary(&self) -> String {
        let current = self
            .world
            .district(self.player.pos)
            .map_or("outside", DistrictId::key);
        let deck = DISTRICTS
            .iter()
            .map(|district| {
                format!(
                    "{}={}..{}:{}",
                    district.id.key(),
                    district.min.x,
                    district.max.x,
                    if self.exploration.visited_district(district.id) {
                        "visited"
                    } else {
                        "unseen"
                    }
                )
            })
            .collect::<Vec<_>>()
            .join(" | ");
        format!("DISTRICT DECK: current={current} // {deck}")
    }

    fn hazard_summary(&self) -> String {
        let phase = self.exploration.phase();
        let current = self.world.district(self.player.pos);
        let hazards = self
            .world
            .hazards
            .iter()
            .filter(|hazard| self.world.district(hazard.coord) == current)
            .map(|hazard| {
                let pressure = hazard_pressure(hazard.kind, phase);
                format!(
                    "{}@{},{}:{}:{}",
                    hazard.kind.key(),
                    hazard.coord.x,
                    hazard.coord.y,
                    if pressure > 0 { "active" } else { "dormant" },
                    pressure
                )
            })
            .collect::<Vec<_>>();
        format!(
            "HAZARD DECK: district={} phase={} integrity={}/{} contacts={} desyncs={} // {} // ~ study mats and : neon grid restore +1 on safe movement",
            current.map_or("outside", DistrictId::key),
            phase.key(),
            self.exploration.signal_integrity(),
            MAX_SIGNAL_INTEGRITY,
            self.exploration.hazard_contacts(),
            self.exploration.desyncs(),
            if hazards.is_empty() {
                "none in this district".into()
            } else {
                hazards.join(" | ")
            }
        )
    }

    fn tutorial_summary(&self) -> String {
        if !self.exploration.visited_district(DistrictId::ArchiveAnnex) {
            return "GUIDE: explore Cypher Yard with WASD; visit landmark glyphs for archive context. The connected-world route leaves east through the aperture at x=47/48,y=11 into Archive Annex. Try objectives for live progression; hazards shows pulse-gated danger.".into();
        }
        if !self.exploration.signal_gate_unlocked() {
            if self.exploration.signal_shards() < 2 {
                return "GUIDE: Archive Annex caches are marked !. Move into reach and use visit; each deterministic cache yields one local signal-shard once. ^ static shelves bite during blue-hour/after-hours; ~ and : ground signal integrity. Two shards open the east Signal Vault gate.".into();
            }
            return "GUIDE: both signal-shards are ready. Move beside the = gate at x=95,y=11 and use visit; unlocking spends two shards and is replay-deterministic.".into();
        }
        if !self.exploration.visited_district(DistrictId::SignalVault) {
            return "GUIDE: Signal Vault gate is open. Cross east from x=95 to x=96 at y=11. Use encounters to track the current roaming & contact; visits yield bounded field-notes. Building elsewhere still records governance provenance.".into();
        }
        "GUIDE: connected-world route complete. Use encounters for deterministic roaming contacts; field-notes can ground damaged signal integrity at the ? Afterimage Terminal. Use pulse/objectives for recurring exploration, quests/mastery for knowledge progression, build for governed terrain edits, and story for the civic campaign.".into()
    }

    pub fn roaming_encounter_at(&self, coord: Coord) -> Option<RoamingEncounter> {
        let district = self.world.district(coord)?;
        if self.exploration.encounter_claimed(district) {
            return None;
        }
        let encounter = roaming_encounter(district, self.exploration.cycle());
        (encounter.coord == coord).then_some(encounter)
    }

    fn encounter_summary(&self) -> String {
        let Some(district) = self.world.district(self.player.pos) else {
            return "ROAMING DECK: viewpoint is outside a district.".into();
        };
        let encounter = roaming_encounter(district, self.exploration.cycle());
        format!(
            "ROAMING DECK: cycle={} phase={} district={} // & {} [{}] @ {},{} status={} // field-notes={}/{} // visit within one tile; contacts rotate deterministically each pulse cycle",
            encounter.cycle,
            self.exploration.phase().key(),
            district.key(),
            encounter.kind.label(),
            encounter.kind.key(),
            encounter.coord.x,
            encounter.coord.y,
            if self.exploration.encounter_claimed(district) {
                "logged"
            } else {
                "live"
            },
            self.exploration.field_notes(),
            MAX_FIELD_NOTES,
        )
    }

    fn visit_roaming_encounter(&mut self) -> bool {
        let Some(district) = self.world.district(self.player.pos) else {
            return false;
        };
        let encounter = roaming_encounter(district, self.exploration.cycle());
        if !within_interaction_radius(self.player.pos, encounter.coord) {
            return false;
        }
        match self.exploration.claim_roaming_encounter(district) {
            Ok(reward) => {
                self.status = format!(
                    "ROAMING FIND: {} [{}] @ {},{} // field-note+{} folio={}/{} cycle={} // {} // local replay state; no consensus authority",
                    encounter.kind.label(),
                    encounter.kind.key(),
                    encounter.coord.x,
                    encounter.coord.y,
                    reward.field_notes,
                    self.exploration.field_notes(),
                    MAX_FIELD_NOTES,
                    reward.cycle,
                    encounter.kind.lore(),
                );
            }
            Err(reason) => {
                self.status = format!(
                    "ROAMING ENCOUNTER: {} [{}] @ {},{} // {reason} // field-notes={}/{} cycle={}",
                    encounter.kind.label(),
                    encounter.kind.key(),
                    encounter.coord.x,
                    encounter.coord.y,
                    self.exploration.field_notes(),
                    MAX_FIELD_NOTES,
                    encounter.cycle,
                );
            }
        }
        true
    }

    fn visit_world_fixture(&mut self) -> bool {
        let Some(fixture) = self
            .world
            .fixture_near(self.player.pos, KNOWLEDGE_INTERACTION_RADIUS)
            .copied()
        else {
            return false;
        };
        match fixture.kind {
            WorldFixtureKind::SignalCache(index) => {
                match self.exploration.claim_signal_cache(index) {
                    Some(reward) => {
                        let restored = self.exploration.recharge_signal_integrity(1);
                        self.status = format!(
                            "SIGNAL FIND: {} [{}] // signal-shard+{} caches={}/2 shards={} integrity+{}={}/{} // local exploration state; no consensus authority",
                            fixture.name,
                            fixture.id,
                            reward.signal_shards,
                            self.exploration.claimed_signal_caches(),
                            self.exploration.signal_shards(),
                            restored,
                            self.exploration.signal_integrity(),
                            MAX_SIGNAL_INTEGRITY
                        );
                    }
                    None => {
                        self.status = format!(
                            "SIGNAL CACHE: {} [{}] already drained // shards={}",
                            fixture.name,
                            fixture.id,
                            self.exploration.signal_shards()
                        );
                    }
                }
            }
            WorldFixtureKind::SignalGate => match self.exploration.unlock_signal_gate() {
                Ok(spent) => {
                    let restored = self.exploration.restore_signal_integrity();
                    self.status = format!(
                        "GATE UNLOCK: {} [{}] // spent {} signal-shards; integrity+{}={}/{}; Signal Vault transit authorized for this local session",
                        fixture.name,
                        fixture.id,
                        spent,
                        restored,
                        self.exploration.signal_integrity(),
                        MAX_SIGNAL_INTEGRITY
                    );
                }
                Err(reason) => {
                    self.status = format!(
                        "SIGNAL GATE: {} [{}] // {reason} // shards={}",
                        fixture.name,
                        fixture.id,
                        self.exploration.signal_shards()
                    );
                }
            },
            WorldFixtureKind::LoreTerminal => match self.exploration.spend_field_note_grounding() {
                Ok(restored) => {
                    self.status = format!(
                            "FIELD GROUND: {} [{}] // field-note-1; integrity+{}={}/{}; field-notes={} // the note is consumed as a provenance-bearing repair trace",
                            fixture.name,
                            fixture.id,
                            restored,
                            self.exploration.signal_integrity(),
                            MAX_SIGNAL_INTEGRITY,
                            self.exploration.field_notes(),
                        );
                }
                Err(reason) => {
                    self.status = format!(
                            "VAULT TERMINAL: {} [{}] // fragments from the Annex are indexed here by source, transform, and dispute // grounding unavailable: {reason} // field-notes={}",
                            fixture.name,
                            fixture.id,
                            self.exploration.field_notes(),
                        );
                }
            },
        }
        true
    }
}

fn stamp_required_materials(stamp: StampId) -> &'static [MaterialId] {
    match stamp {
        StampId::CypherCorner => &[MaterialId::InkWall, MaterialId::NeonGrid],
        StampId::StudyNook => &[MaterialId::Brick, MaterialId::StudyMat],
        StampId::TrustSigil => &[MaterialId::InkWall, MaterialId::CipherGlass],
    }
}

pub const fn help_text() -> &'static str {
    "DECK: w/a/s/d move | tutorial | districts | hazards | encounters | pulse | objectives | inventory | whoami | visit | story [sites|people|compacts] | talk <mira|imani|sable|jun|rafi|tamsin|nia|mara> | contract <access-01> | contract sign <access-01> | reason <signature-consent> <valid|invalid> | evidence [verify <exception-07>] | civic present <exception-07> | challenge registry <separate|deny-authenticity|reject-contracts> | challenge exception <bounded|forged|consent> | settle tidegate <reserve|waiver|permanent> | mandate breakwater <audit|exit> | institution registry <appeal|exit> | handoff <continuity|boundary> | hearing <reviewed|recovery> | relay <fulfill|recover> | counterparty <rely|decline> | harbor <coordinate|reroute> | interop <route|record> | labor <staff|record> | public <allocate|record> | docket <admit|record> | notice <review|index> | watch <review|index> | annotate <review|index> | acknowledge <review|dissent> | answerability <review|dissent> | civic-memory | synthesize <review|dissent> | compact <night-loop-pass|mutual-appeal-compact> | compact <accept|refuse> <id> | branch <harbor|charter> | factions | interact | mastery | nearby | use <entity-id> | interactlog | build [on|off] | mat <key> | put x y | rm x y | line x1 y1 x2 y2 | rect x1 y1 x2 y2 [fill] | fill x y | stamp <cypher|nook|trust> x y | topics | curriculum | focus <pubkey|rsa|elgamal|institutional> | quests | quest <rsa|elgamal|synthesis|institutional> | answer <response> [confidence=N] | review | progress | learnlog | events | rules | proposals | propose <max-edit|max-fill|margin|public-build> <value> | vote <id> <yes|no|abstain> | resolve <id> | q"
}

fn desync_recovery_coord(district: DistrictId) -> Coord {
    match district {
        DistrictId::CypherYard => Coord::new(4, 4),
        DistrictId::ArchiveAnnex | DistrictId::SignalVault => {
            Coord::new(district.min_x(), crate::world::DISTRICT_GATE_Y)
        }
    }
}

fn landmark_lore(domain: KnowledgeDomain) -> &'static str {
    match domain {
        KnowledgeDomain::Absurdism => "ABSURDIST STEPS: contradiction cards ask what survives when the system refuses a clean answer",
        KnowledgeDomain::Coding => "OPCODE ARCADE: build traces and reproducibility notes are pinned beside old cabinets",
        KnowledgeDomain::UrbanArt => "CYPHER WALL: every mark carries location, hand, overwrite, and provenance",
        KnowledgeDomain::Drawing => "LINEWEIGHT LAB: composition studies treat negative space as navigable structure",
        KnowledgeDomain::NinetiesRap => "BREAKBEAT COMMONS: the circle opens on the prime-cypher pulse",
        KnowledgeDomain::Blaxploitation => "REEL HOUSE: genre, production constraint, authorship, and critique share one index",
        KnowledgeDomain::Hardboiled => "RAINCOAT OFFICE: testimony is catalogued by motive, omission, and point of view",
        KnowledgeDomain::ClassicSf => "ORBIT ARCHIVE: speculative systems are filed by consequence rather than gadget",
        KnowledgeDomain::PublicKeyCrypto => "KEY EXCHANGE LAB: identity, signatures, trust and authenticated exchange",
    }
}

fn mastery_keys(graph: &MasteryGraph, ids: &[MasteryNodeId]) -> Vec<&'static str> {
    ids.iter()
        .filter_map(|id| graph.node(*id).map(|node| node.key))
        .collect()
}

fn within_interaction_radius(a: Coord, b: Coord) -> bool {
    (a.x - b.x).abs() + (a.y - b.y).abs() <= KNOWLEDGE_INTERACTION_RADIUS
}
