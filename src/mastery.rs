use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use crate::knowledge::{LearningEvent, QuestId, PASSING_SCORE};
use crate::world::KnowledgeDomain;

pub const MAX_MASTERY_NODES: usize = 16;
pub const MAX_MASTERY_EDGES: usize = 32;
pub const MAX_MASTERY_BASIS_POINTS: u16 = 10_000;
pub const MAX_MASTERY_REVIEW_INTERVAL_EVENTS: u16 = 32;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MasteryNodeId(pub u16);

pub const PKC_IDENTITY_TRUST: MasteryNodeId = MasteryNodeId(1);
pub const PKC_AUTHENTICATED_EXCHANGE: MasteryNodeId = MasteryNodeId(2);
pub const CODING_REPRODUCIBLE_BUILDS: MasteryNodeId = MasteryNodeId(3);
pub const URBAN_PROVENANCE_MARK: MasteryNodeId = MasteryNodeId(4);
pub const RAP_CONTEXT_AND_CITATION: MasteryNodeId = MasteryNodeId(5);
pub const INSTITUTIONAL_REASONED_AUTHORITY: MasteryNodeId = MasteryNodeId(6);
pub const SYNTH_VERIFIABLE_PUBLICATION: MasteryNodeId = MasteryNodeId(100);
pub const SYNTH_CONTEXTUAL_TRUST: MasteryNodeId = MasteryNodeId(101);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EvidenceSource {
    DomainMastery(KnowledgeDomain),
    LearningStage { quest: QuestId, stage_index: u8 },
    Synthesis,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MasteryPrerequisite {
    pub node: MasteryNodeId,
    pub evidence_basis_points: u16,
}

impl MasteryPrerequisite {
    pub const fn new(node: MasteryNodeId, evidence_basis_points: u16) -> Self {
        Self {
            node,
            evidence_basis_points,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MasteryNodeDef {
    pub id: MasteryNodeId,
    pub key: &'static str,
    pub label: &'static str,
    pub domain: Option<KnowledgeDomain>,
    pub source: EvidenceSource,
    pub mastery_threshold: u16,
    pub prerequisites: Vec<MasteryPrerequisite>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MasteryGraph {
    nodes: BTreeMap<MasteryNodeId, MasteryNodeDef>,
    canonical_order: Vec<MasteryNodeId>,
    edge_count: usize,
}

impl MasteryGraph {
    pub fn canonical() -> Result<Self, MasteryGraphError> {
        Self::new(vec![
            MasteryNodeDef {
                id: PKC_IDENTITY_TRUST,
                key: "pkc.identity-trust",
                label: "Identity and trust",
                domain: Some(KnowledgeDomain::PublicKeyCrypto),
                source: EvidenceSource::LearningStage {
                    quest: QuestId::PublicKeySynthesis,
                    stage_index: 0,
                },
                mastery_threshold: 6_000,
                prerequisites: vec![],
            },
            MasteryNodeDef {
                id: INSTITUTIONAL_REASONED_AUTHORITY,
                key: "institutional.reasoned-authority",
                label: "Reasoned institutional authority",
                domain: Some(KnowledgeDomain::Absurdism),
                source: EvidenceSource::LearningStage {
                    quest: QuestId::InstitutionalReasoning,
                    stage_index: 3,
                },
                mastery_threshold: 6_000,
                prerequisites: vec![
                    MasteryPrerequisite::new(PKC_IDENTITY_TRUST, 6_000),
                    MasteryPrerequisite::new(PKC_AUTHENTICATED_EXCHANGE, 6_000),
                ],
            },
            MasteryNodeDef {
                id: PKC_AUTHENTICATED_EXCHANGE,
                key: "pkc.authenticated-exchange",
                label: "Authenticated exchange",
                domain: Some(KnowledgeDomain::PublicKeyCrypto),
                source: EvidenceSource::LearningStage {
                    quest: QuestId::PublicKeySynthesis,
                    stage_index: 1,
                },
                mastery_threshold: 6_000,
                prerequisites: vec![],
            },
            MasteryNodeDef {
                id: CODING_REPRODUCIBLE_BUILDS,
                key: "coding.reproducible-builds",
                label: "Reproducible builds",
                domain: Some(KnowledgeDomain::Coding),
                source: EvidenceSource::DomainMastery(KnowledgeDomain::Coding),
                mastery_threshold: 3_500,
                prerequisites: vec![],
            },
            MasteryNodeDef {
                id: URBAN_PROVENANCE_MARK,
                key: "urban.provenance-mark",
                label: "Provenance mark",
                domain: Some(KnowledgeDomain::UrbanArt),
                source: EvidenceSource::DomainMastery(KnowledgeDomain::UrbanArt),
                mastery_threshold: 3_500,
                prerequisites: vec![],
            },
            MasteryNodeDef {
                id: RAP_CONTEXT_AND_CITATION,
                key: "rap.context-and-citation",
                label: "Context and citation",
                domain: Some(KnowledgeDomain::NinetiesRap),
                source: EvidenceSource::DomainMastery(KnowledgeDomain::NinetiesRap),
                mastery_threshold: 3_500,
                prerequisites: vec![],
            },
            MasteryNodeDef {
                id: SYNTH_VERIFIABLE_PUBLICATION,
                key: "synth.verifiable-publication",
                label: "Verifiable publication",
                domain: None,
                source: EvidenceSource::Synthesis,
                mastery_threshold: MAX_MASTERY_BASIS_POINTS,
                prerequisites: vec![
                    MasteryPrerequisite::new(PKC_IDENTITY_TRUST, 6_000),
                    MasteryPrerequisite::new(CODING_REPRODUCIBLE_BUILDS, 3_500),
                    MasteryPrerequisite::new(URBAN_PROVENANCE_MARK, 3_500),
                ],
            },
            MasteryNodeDef {
                id: SYNTH_CONTEXTUAL_TRUST,
                key: "synth.contextual-trust",
                label: "Contextual trust",
                domain: None,
                source: EvidenceSource::Synthesis,
                mastery_threshold: MAX_MASTERY_BASIS_POINTS,
                prerequisites: vec![
                    MasteryPrerequisite::new(PKC_AUTHENTICATED_EXCHANGE, 6_000),
                    MasteryPrerequisite::new(RAP_CONTEXT_AND_CITATION, 3_500),
                ],
            },
        ])
    }

    pub fn new(definitions: Vec<MasteryNodeDef>) -> Result<Self, MasteryGraphError> {
        if definitions.is_empty() {
            return Err(MasteryGraphError::Empty);
        }
        if definitions.len() > MAX_MASTERY_NODES {
            return Err(MasteryGraphError::NodeCapacity {
                count: definitions.len(),
                limit: MAX_MASTERY_NODES,
            });
        }

        let mut nodes = BTreeMap::new();
        let mut keys = BTreeSet::new();
        for definition in definitions {
            if definition.key.is_empty() || definition.label.is_empty() {
                return Err(MasteryGraphError::InvalidLabel(definition.id));
            }
            if !keys.insert(definition.key) {
                return Err(MasteryGraphError::DuplicateKey(definition.key));
            }
            if definition.mastery_threshold == 0
                || definition.mastery_threshold > MAX_MASTERY_BASIS_POINTS
            {
                return Err(MasteryGraphError::InvalidThreshold {
                    node: definition.id,
                    threshold: definition.mastery_threshold,
                });
            }
            if let EvidenceSource::DomainMastery(domain) = definition.source {
                if definition.domain != Some(domain) {
                    return Err(MasteryGraphError::DomainSourceMismatch(definition.id));
                }
            }
            if matches!(definition.source, EvidenceSource::Synthesis)
                && definition.prerequisites.len() < 2
            {
                return Err(MasteryGraphError::SynthesisNeedsMultiplePrerequisites(
                    definition.id,
                ));
            }
            let id = definition.id;
            if nodes.insert(id, definition).is_some() {
                return Err(MasteryGraphError::DuplicateId(id));
            }
        }

        let edge_count = nodes
            .values()
            .map(|definition| definition.prerequisites.len())
            .sum::<usize>();
        if edge_count > MAX_MASTERY_EDGES {
            return Err(MasteryGraphError::EdgeCapacity {
                count: edge_count,
                limit: MAX_MASTERY_EDGES,
            });
        }

        for definition in nodes.values() {
            let mut seen = BTreeSet::new();
            for prerequisite in &definition.prerequisites {
                if prerequisite.node == definition.id {
                    return Err(MasteryGraphError::SelfEdge(definition.id));
                }
                if !nodes.contains_key(&prerequisite.node) {
                    return Err(MasteryGraphError::MissingReference {
                        node: definition.id,
                        missing: prerequisite.node,
                    });
                }
                if prerequisite.evidence_basis_points == 0
                    || prerequisite.evidence_basis_points > MAX_MASTERY_BASIS_POINTS
                {
                    return Err(MasteryGraphError::InvalidPrerequisiteThreshold {
                        node: definition.id,
                        prerequisite: prerequisite.node,
                        threshold: prerequisite.evidence_basis_points,
                    });
                }
                if !seen.insert(prerequisite.node) {
                    return Err(MasteryGraphError::DuplicateEdge {
                        node: definition.id,
                        prerequisite: prerequisite.node,
                    });
                }
            }
        }

        let canonical_order = topological_order(&nodes)?;
        Ok(Self {
            nodes,
            canonical_order,
            edge_count,
        })
    }

    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    pub const fn edge_count(&self) -> usize {
        self.edge_count
    }

    pub fn node(&self, id: MasteryNodeId) -> Option<&MasteryNodeDef> {
        self.nodes.get(&id)
    }

    pub fn node_by_key(&self, key: &str) -> Option<&MasteryNodeDef> {
        self.nodes.values().find(|node| node.key == key)
    }

    pub fn nodes(&self) -> impl Iterator<Item = &MasteryNodeDef> {
        self.canonical_order
            .iter()
            .filter_map(|id| self.nodes.get(id))
    }

    pub fn canonical_order(&self) -> &[MasteryNodeId] {
        &self.canonical_order
    }
}

fn topological_order(
    nodes: &BTreeMap<MasteryNodeId, MasteryNodeDef>,
) -> Result<Vec<MasteryNodeId>, MasteryGraphError> {
    let mut indegree: BTreeMap<MasteryNodeId, usize> =
        nodes.keys().copied().map(|id| (id, 0)).collect();
    let mut outgoing: BTreeMap<MasteryNodeId, Vec<MasteryNodeId>> = BTreeMap::new();
    for definition in nodes.values() {
        for prerequisite in &definition.prerequisites {
            *indegree
                .get_mut(&definition.id)
                .expect("validated node has indegree") += 1;
            outgoing
                .entry(prerequisite.node)
                .or_default()
                .push(definition.id);
        }
    }
    for dependents in outgoing.values_mut() {
        dependents.sort_unstable();
    }

    let mut ready: BTreeSet<MasteryNodeId> = indegree
        .iter()
        .filter_map(|(id, count)| (*count == 0).then_some(*id))
        .collect();
    let mut order = Vec::with_capacity(nodes.len());
    while let Some(id) = ready.pop_first() {
        order.push(id);
        if let Some(dependents) = outgoing.get(&id) {
            for dependent in dependents {
                let count = indegree
                    .get_mut(dependent)
                    .expect("validated dependent has indegree");
                *count -= 1;
                if *count == 0 {
                    ready.insert(*dependent);
                }
            }
        }
    }
    if order.len() != nodes.len() {
        return Err(MasteryGraphError::Cycle);
    }
    Ok(order)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MasteryNodeProgress {
    pub evidence_basis_points: u16,
    pub review_due_event_sequence: u64,
    pub synthesis_completed: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct MasterySnapshotNode {
    pub id: MasteryNodeId,
    pub progress: MasteryNodeProgress,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MasteryState {
    nodes: BTreeMap<MasteryNodeId, MasteryNodeProgress>,
    last_learning_event_sequence: u64,
}

impl MasteryState {
    pub fn genesis<F>(graph: &MasteryGraph, mut domain_mastery: F) -> Self
    where
        F: FnMut(KnowledgeDomain) -> u16,
    {
        let nodes = graph
            .nodes()
            .map(|definition| {
                let evidence_basis_points = match definition.source {
                    EvidenceSource::DomainMastery(domain) => {
                        domain_mastery(domain).min(MAX_MASTERY_BASIS_POINTS)
                    }
                    EvidenceSource::LearningStage { .. } | EvidenceSource::Synthesis => 0,
                };
                (
                    definition.id,
                    MasteryNodeProgress {
                        evidence_basis_points,
                        review_due_event_sequence: 0,
                        synthesis_completed: false,
                    },
                )
            })
            .collect();
        Self {
            nodes,
            last_learning_event_sequence: 0,
        }
    }

    pub fn canonical_genesis() -> Self {
        let graph = MasteryGraph::canonical().expect("canonical mastery graph is valid");
        Self::genesis(&graph, canonical_domain_genesis)
    }

    pub const fn canonical_domain_genesis(domain: KnowledgeDomain) -> u16 {
        canonical_domain_genesis(domain)
    }

    pub fn empty_for(graph: &MasteryGraph) -> Self {
        Self::genesis(graph, |_| 0)
    }

    pub const fn last_learning_event_sequence(&self) -> u64 {
        self.last_learning_event_sequence
    }

    pub fn progress(&self, id: MasteryNodeId) -> Option<&MasteryNodeProgress> {
        self.nodes.get(&id)
    }

    pub fn node_mastered(&self, graph: &MasteryGraph, id: MasteryNodeId) -> bool {
        let Some(definition) = graph.node(id) else {
            return false;
        };
        let Some(progress) = self.nodes.get(&id) else {
            return false;
        };
        match definition.source {
            EvidenceSource::Synthesis => progress.synthesis_completed,
            _ => {
                progress.evidence_basis_points >= definition.mastery_threshold
                    && self.prerequisites_satisfied(graph, id)
            }
        }
    }

    pub fn prerequisites_satisfied(&self, graph: &MasteryGraph, id: MasteryNodeId) -> bool {
        self.missing_prerequisites(graph, id).is_empty()
    }

    pub fn missing_prerequisites(
        &self,
        graph: &MasteryGraph,
        id: MasteryNodeId,
    ) -> Vec<MasteryNodeId> {
        let Some(definition) = graph.node(id) else {
            return vec![id];
        };
        definition
            .prerequisites
            .iter()
            .filter_map(|prerequisite| {
                let evidence = self
                    .nodes
                    .get(&prerequisite.node)
                    .map(|progress| progress.evidence_basis_points)
                    .unwrap_or(0);
                let completed = graph
                    .node(prerequisite.node)
                    .is_some_and(|node| !matches!(node.source, EvidenceSource::Synthesis))
                    || self
                        .nodes
                        .get(&prerequisite.node)
                        .is_some_and(|progress| progress.synthesis_completed);
                (evidence < prerequisite.evidence_basis_points || !completed)
                    .then_some(prerequisite.node)
            })
            .collect()
    }

    pub fn apply_learning_event(
        &mut self,
        graph: &MasteryGraph,
        event: &LearningEvent,
    ) -> Result<(), MasteryReplayError> {
        let expected = self.last_learning_event_sequence.saturating_add(1);
        if event.event_sequence != expected {
            return Err(MasteryReplayError::LearningSequence {
                expected,
                incoming: event.event_sequence,
            });
        }
        if event.score > 100 || event.confidence > 100 || event.mastery_after > 10_000 {
            return Err(MasteryReplayError::MalformedLearningEvent);
        }

        let matching: Vec<MasteryNodeId> = graph
            .nodes()
            .filter_map(|definition| match definition.source {
                EvidenceSource::LearningStage { quest, stage_index }
                    if quest == event.quest && stage_index == event.stage_index =>
                {
                    Some(definition.id)
                }
                _ => None,
            })
            .collect();

        let mut next = self.clone();
        for id in matching {
            let progress = next
                .nodes
                .get_mut(&id)
                .ok_or(MasteryReplayError::StateGraphMismatch(id))?;
            let evidence = u16::from(event.score) * 100;
            progress.evidence_basis_points = progress.evidence_basis_points.max(evidence);
            progress.review_due_event_sequence = event
                .event_sequence
                .saturating_add(u64::from(review_interval(event)));
        }
        next.last_learning_event_sequence = event.event_sequence;
        *self = next;
        Ok(())
    }

    pub fn replay<F>(
        graph: &MasteryGraph,
        domain_mastery: F,
        events: &[LearningEvent],
    ) -> Result<Self, MasteryReplayError>
    where
        F: FnMut(KnowledgeDomain) -> u16,
    {
        let mut state = Self::genesis(graph, domain_mastery);
        for event in events {
            state.apply_learning_event(graph, event)?;
        }
        Ok(state)
    }

    pub(crate) fn federation_snapshot(
        &self,
        graph: &MasteryGraph,
    ) -> Result<(u64, Vec<MasterySnapshotNode>), MasteryReplayError> {
        let nodes = graph
            .canonical_order()
            .iter()
            .map(|id| {
                self.nodes
                    .get(id)
                    .copied()
                    .map(|progress| MasterySnapshotNode { id: *id, progress })
                    .ok_or(MasteryReplayError::StateGraphMismatch(*id))
            })
            .collect::<Result<Vec<_>, _>>()?;
        if self.nodes.len() != graph.len() || nodes.len() > MAX_MASTERY_NODES {
            return Err(MasteryReplayError::SnapshotNodeCount {
                count: self.nodes.len(),
                expected: graph.len(),
            });
        }
        let validated = Self::from_federation_snapshot(
            graph,
            self.last_learning_event_sequence,
            nodes.clone(),
        )?;
        if validated != *self {
            return Err(MasteryReplayError::SnapshotNodeCount {
                count: self.nodes.len(),
                expected: graph.len(),
            });
        }
        Ok((self.last_learning_event_sequence, nodes))
    }

    pub(crate) fn from_federation_snapshot(
        graph: &MasteryGraph,
        last_learning_event_sequence: u64,
        nodes: Vec<MasterySnapshotNode>,
    ) -> Result<Self, MasteryReplayError> {
        if nodes.len() != graph.len() || nodes.len() > MAX_MASTERY_NODES {
            return Err(MasteryReplayError::SnapshotNodeCount {
                count: nodes.len(),
                expected: graph.len(),
            });
        }
        let mut state = Self {
            nodes: BTreeMap::new(),
            last_learning_event_sequence,
        };
        for snapshot in nodes {
            let definition = graph
                .node(snapshot.id)
                .ok_or(MasteryReplayError::UnknownNode(snapshot.id))?;
            if snapshot.progress.evidence_basis_points > MAX_MASTERY_BASIS_POINTS {
                return Err(MasteryReplayError::SnapshotEvidence(snapshot.id));
            }
            if snapshot.progress.review_due_event_sequence
                > last_learning_event_sequence
                    .saturating_add(u64::from(MAX_MASTERY_REVIEW_INTERVAL_EVENTS))
            {
                return Err(MasteryReplayError::SnapshotReviewCursor(snapshot.id));
            }
            match definition.source {
                EvidenceSource::DomainMastery(domain) => {
                    if snapshot.progress.evidence_basis_points != canonical_domain_genesis(domain)
                        || snapshot.progress.review_due_event_sequence != 0
                        || snapshot.progress.synthesis_completed
                    {
                        return Err(MasteryReplayError::SnapshotEvidence(snapshot.id));
                    }
                }
                EvidenceSource::LearningStage { .. } => {
                    if snapshot.progress.synthesis_completed
                        || (last_learning_event_sequence == 0
                            && (snapshot.progress.evidence_basis_points != 0
                                || snapshot.progress.review_due_event_sequence != 0))
                    {
                        return Err(MasteryReplayError::SnapshotEvidence(snapshot.id));
                    }
                }
                EvidenceSource::Synthesis => {
                    if snapshot.progress.review_due_event_sequence != 0
                        || (snapshot.progress.synthesis_completed
                            && snapshot.progress.evidence_basis_points != MAX_MASTERY_BASIS_POINTS)
                        || (!snapshot.progress.synthesis_completed
                            && snapshot.progress.evidence_basis_points != 0)
                    {
                        return Err(MasteryReplayError::SnapshotEvidence(snapshot.id));
                    }
                }
            }
            if state.nodes.insert(snapshot.id, snapshot.progress).is_some() {
                return Err(MasteryReplayError::SnapshotDuplicateNode(snapshot.id));
            }
        }
        for id in graph.canonical_order() {
            if !state.nodes.contains_key(id) {
                return Err(MasteryReplayError::StateGraphMismatch(*id));
            }
            if graph
                .node(*id)
                .is_some_and(|definition| matches!(definition.source, EvidenceSource::Synthesis))
                && state
                    .nodes
                    .get(id)
                    .is_some_and(|progress| progress.synthesis_completed)
                && !state.prerequisites_satisfied(graph, *id)
            {
                return Err(MasteryReplayError::PrerequisitesMissing(*id));
            }
        }
        Ok(state)
    }

    pub fn due_nodes(&self, graph: &MasteryGraph, at_event_sequence: u64) -> Vec<MasteryNodeId> {
        graph
            .canonical_order()
            .iter()
            .copied()
            .filter(|id| {
                self.nodes.get(id).is_some_and(|progress| {
                    progress.review_due_event_sequence != 0
                        && progress.review_due_event_sequence <= at_event_sequence
                })
            })
            .collect()
    }

    pub fn mark_synthesis_completed(
        &mut self,
        graph: &MasteryGraph,
        id: MasteryNodeId,
    ) -> Result<(), MasteryReplayError> {
        let definition = graph.node(id).ok_or(MasteryReplayError::UnknownNode(id))?;
        if !matches!(definition.source, EvidenceSource::Synthesis) {
            return Err(MasteryReplayError::NotSynthesis(id));
        }
        if !self.prerequisites_satisfied(graph, id) {
            return Err(MasteryReplayError::PrerequisitesMissing(id));
        }
        let progress = self
            .nodes
            .get_mut(&id)
            .ok_or(MasteryReplayError::StateGraphMismatch(id))?;
        if progress.synthesis_completed {
            return Err(MasteryReplayError::AlreadyCompleted(id));
        }
        progress.synthesis_completed = true;
        progress.evidence_basis_points = MAX_MASTERY_BASIS_POINTS;
        Ok(())
    }
}

const fn canonical_domain_genesis(domain: KnowledgeDomain) -> u16 {
    match domain {
        KnowledgeDomain::Coding | KnowledgeDomain::UrbanArt | KnowledgeDomain::NinetiesRap => 3_500,
        _ => 0,
    }
}

fn review_interval(event: &LearningEvent) -> u16 {
    if event.score < PASSING_SCORE {
        1
    } else {
        let confidence = match event.confidence {
            0..=49 => 1,
            50..=79 => 2,
            _ => 4,
        };
        let mastery = match event.mastery_after {
            0..=3_499 => 2,
            3_500..=6_499 => 4,
            6_500..=8_999 => 6,
            _ => 8,
        };
        (confidence + mastery).min(MAX_MASTERY_REVIEW_INTERVAL_EVENTS)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MasteryGraphError {
    Empty,
    NodeCapacity {
        count: usize,
        limit: usize,
    },
    EdgeCapacity {
        count: usize,
        limit: usize,
    },
    DuplicateId(MasteryNodeId),
    DuplicateKey(&'static str),
    InvalidLabel(MasteryNodeId),
    InvalidThreshold {
        node: MasteryNodeId,
        threshold: u16,
    },
    InvalidPrerequisiteThreshold {
        node: MasteryNodeId,
        prerequisite: MasteryNodeId,
        threshold: u16,
    },
    DomainSourceMismatch(MasteryNodeId),
    SynthesisNeedsMultiplePrerequisites(MasteryNodeId),
    MissingReference {
        node: MasteryNodeId,
        missing: MasteryNodeId,
    },
    SelfEdge(MasteryNodeId),
    DuplicateEdge {
        node: MasteryNodeId,
        prerequisite: MasteryNodeId,
    },
    Cycle,
}

impl fmt::Display for MasteryGraphError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid mastery graph: {self:?}")
    }
}

impl std::error::Error for MasteryGraphError {}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MasteryReplayError {
    LearningSequence { expected: u64, incoming: u64 },
    MalformedLearningEvent,
    StateGraphMismatch(MasteryNodeId),
    UnknownNode(MasteryNodeId),
    NotSynthesis(MasteryNodeId),
    PrerequisitesMissing(MasteryNodeId),
    AlreadyCompleted(MasteryNodeId),
    SnapshotNodeCount { count: usize, expected: usize },
    SnapshotDuplicateNode(MasteryNodeId),
    SnapshotEvidence(MasteryNodeId),
    SnapshotReviewCursor(MasteryNodeId),
}

impl fmt::Display for MasteryReplayError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "mastery replay rejected: {self:?}")
    }
}

impl std::error::Error for MasteryReplayError {}
