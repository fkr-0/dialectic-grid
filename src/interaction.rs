use std::collections::BTreeMap;
use std::fmt;

use crate::mastery::{
    MasteryGraph, MasteryNodeId, MasteryReplayError, MasteryState, SYNTH_CONTEXTUAL_TRUST,
    SYNTH_VERIFIABLE_PUBLICATION,
};
use crate::world::Coord;

pub const MAX_SEMANTIC_ENTITIES: usize = 4;
pub const MAX_INTERACTION_EVENTS: usize = 64;
pub const MAX_INTERACTION_ACTOR_BYTES: usize = 64;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum SemanticEntityId {
    SwitchboardKeeper = 1,
    ProvenanceRelay = 2,
}

impl SemanticEntityId {
    pub const ALL: [Self; 2] = [Self::SwitchboardKeeper, Self::ProvenanceRelay];

    pub const fn key(self) -> &'static str {
        match self {
            Self::SwitchboardKeeper => "keeper.switchboard",
            Self::ProvenanceRelay => "console.provenance-relay",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::SwitchboardKeeper => "Switchboard Keeper",
            Self::ProvenanceRelay => "Provenance Relay",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|entity| entity.key().eq_ignore_ascii_case(key))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SemanticEntityKind {
    Npc,
    Object,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SemanticEntityDef {
    pub id: SemanticEntityId,
    pub kind: SemanticEntityKind,
    pub coord: Coord,
    pub interaction_radius: i32,
}

impl SemanticEntityDef {
    pub const fn key(self) -> &'static str {
        self.id.key()
    }

    pub const fn label(self) -> &'static str {
        self.id.label()
    }
}

pub const SEMANTIC_ENTITIES: [SemanticEntityDef; 2] = [
    SemanticEntityDef {
        id: SemanticEntityId::SwitchboardKeeper,
        kind: SemanticEntityKind::Npc,
        coord: Coord::new(35, 16),
        interaction_radius: 1,
    },
    SemanticEntityDef {
        id: SemanticEntityId::ProvenanceRelay,
        kind: SemanticEntityKind::Object,
        coord: Coord::new(18, 10),
        interaction_radius: 1,
    },
];

pub fn entity_definition(id: SemanticEntityId) -> &'static SemanticEntityDef {
    SEMANTIC_ENTITIES
        .iter()
        .find(|definition| definition.id == id)
        .expect("all stable semantic entity ids have definitions")
}

pub fn within_entity_radius(actor: Coord, definition: &SemanticEntityDef) -> bool {
    actor
        .x
        .abs_diff(definition.coord.x)
        .saturating_add(actor.y.abs_diff(definition.coord.y))
        <= definition.interaction_radius as u32
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum SemanticEntityState {
    KeeperWaiting = 1,
    KeeperAuthorized = 2,
    RelayDormant = 10,
    RelayPrepared = 11,
    RelayAttested = 12,
}

impl SemanticEntityState {
    pub const fn label(self) -> &'static str {
        match self {
            Self::KeeperWaiting => "waiting",
            Self::KeeperAuthorized => "authorized",
            Self::RelayDormant => "dormant",
            Self::RelayPrepared => "prepared",
            Self::RelayAttested => "attested",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InteractionActor<'a> {
    pub id: &'a str,
    pub coord: Coord,
    pub trust_marks: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InteractionEvent {
    pub event_sequence: u64,
    pub entity: SemanticEntityId,
    pub actor: String,
    pub actor_coord: Coord,
    pub prior_state: SemanticEntityState,
    pub new_state: SemanticEntityState,
    pub synthesis_completion: Option<MasteryNodeId>,
    pub trust_marks_before: u32,
    pub trust_marks_after: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct InteractionSnapshotEntry {
    pub entity: SemanticEntityId,
    pub state: SemanticEntityState,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InteractionState {
    states: BTreeMap<SemanticEntityId, SemanticEntityState>,
    last_event_sequence: u64,
}

impl InteractionState {
    pub fn starter() -> Self {
        Self {
            states: BTreeMap::from([
                (
                    SemanticEntityId::SwitchboardKeeper,
                    SemanticEntityState::KeeperWaiting,
                ),
                (
                    SemanticEntityId::ProvenanceRelay,
                    SemanticEntityState::RelayDormant,
                ),
            ]),
            last_event_sequence: 0,
        }
    }

    pub const fn last_event_sequence(&self) -> u64 {
        self.last_event_sequence
    }

    pub fn entity_state(&self, id: SemanticEntityId) -> Option<SemanticEntityState> {
        self.states.get(&id).copied()
    }

    pub fn states(&self) -> impl Iterator<Item = (SemanticEntityId, SemanticEntityState)> + '_ {
        SEMANTIC_ENTITIES.iter().filter_map(|definition| {
            self.states
                .get(&definition.id)
                .copied()
                .map(|state| (definition.id, state))
        })
    }

    pub fn nearby(&self, actor: Coord) -> Vec<(SemanticEntityDef, SemanticEntityState)> {
        SEMANTIC_ENTITIES
            .iter()
            .copied()
            .filter(|definition| within_entity_radius(actor, definition))
            .filter_map(|definition| {
                self.entity_state(definition.id)
                    .map(|state| (definition, state))
            })
            .collect()
    }

    pub(crate) fn federation_snapshot(
        &self,
    ) -> Result<(u64, Vec<InteractionSnapshotEntry>), InteractionError> {
        if self.states.len() != SEMANTIC_ENTITIES.len() || self.states.len() > MAX_SEMANTIC_ENTITIES
        {
            return Err(InteractionError::SnapshotStateCount {
                count: self.states.len(),
                expected: SEMANTIC_ENTITIES.len(),
            });
        }
        let entries = SEMANTIC_ENTITIES
            .iter()
            .map(|definition| {
                self.entity_state(definition.id)
                    .map(|state| InteractionSnapshotEntry {
                        entity: definition.id,
                        state,
                    })
                    .ok_or(InteractionError::MissingEntityState(definition.id))
            })
            .collect::<Result<Vec<_>, _>>()?;
        validate_snapshot_shape(self.last_event_sequence, &entries)?;
        Ok((self.last_event_sequence, entries))
    }

    pub(crate) fn from_federation_snapshot(
        last_event_sequence: u64,
        entries: Vec<InteractionSnapshotEntry>,
    ) -> Result<Self, InteractionError> {
        if entries.len() != SEMANTIC_ENTITIES.len() || entries.len() > MAX_SEMANTIC_ENTITIES {
            return Err(InteractionError::SnapshotStateCount {
                count: entries.len(),
                expected: SEMANTIC_ENTITIES.len(),
            });
        }
        validate_snapshot_shape(last_event_sequence, &entries)?;
        let mut states = BTreeMap::new();
        for entry in entries {
            if !state_belongs_to_entity(entry.entity, entry.state) {
                return Err(InteractionError::InvalidStateForEntity {
                    entity: entry.entity,
                    state: entry.state,
                });
            }
            if states.insert(entry.entity, entry.state).is_some() {
                return Err(InteractionError::SnapshotDuplicateEntity(entry.entity));
            }
        }
        for definition in SEMANTIC_ENTITIES {
            if !states.contains_key(&definition.id) {
                return Err(InteractionError::MissingEntityState(definition.id));
            }
        }
        Ok(Self {
            states,
            last_event_sequence,
        })
    }

    pub fn plan_use(
        &self,
        graph: &MasteryGraph,
        mastery: &MasteryState,
        entity: SemanticEntityId,
        actor: InteractionActor<'_>,
        event_sequence: u64,
    ) -> Result<InteractionEvent, InteractionError> {
        validate_actor(actor.id)?;
        let expected = self.last_event_sequence.saturating_add(1);
        if event_sequence != expected {
            return Err(InteractionError::Sequence {
                expected,
                incoming: event_sequence,
            });
        }
        let definition = entity_definition(entity);
        if !within_entity_radius(actor.coord, definition) {
            return Err(InteractionError::Location {
                entity,
                actor: actor.coord,
                target: definition.coord,
                radius: definition.interaction_radius,
            });
        }
        let prior_state = self
            .entity_state(entity)
            .ok_or(InteractionError::MissingEntityState(entity))?;
        let transition =
            expected_transition(graph, mastery, entity, prior_state, actor.trust_marks)?;
        let event = InteractionEvent {
            event_sequence,
            entity,
            actor: actor.id.to_string(),
            actor_coord: actor.coord,
            prior_state,
            new_state: transition.new_state,
            synthesis_completion: transition.synthesis_completion,
            trust_marks_before: actor.trust_marks,
            trust_marks_after: transition.trust_marks_after,
        };

        // The planner and replay admission use the same validator. This clone-only dry run
        // proves the emitted event can be committed atomically without mutating caller state.
        let mut state_check = self.clone();
        let mut mastery_check = mastery.clone();
        let mut trust_check = actor.trust_marks;
        state_check.apply_event(graph, &mut mastery_check, &mut trust_check, &event)?;
        Ok(event)
    }

    pub fn apply_event(
        &mut self,
        graph: &MasteryGraph,
        mastery: &mut MasteryState,
        trust_marks: &mut u32,
        event: &InteractionEvent,
    ) -> Result<(), InteractionError> {
        validate_actor(&event.actor)?;
        let expected = self.last_event_sequence.saturating_add(1);
        if event.event_sequence != expected {
            return Err(InteractionError::Sequence {
                expected,
                incoming: event.event_sequence,
            });
        }
        let definition = entity_definition(event.entity);
        if !within_entity_radius(event.actor_coord, definition) {
            return Err(InteractionError::Location {
                entity: event.entity,
                actor: event.actor_coord,
                target: definition.coord,
                radius: definition.interaction_radius,
            });
        }
        let current = self
            .entity_state(event.entity)
            .ok_or(InteractionError::MissingEntityState(event.entity))?;
        if event.prior_state != current {
            return Err(InteractionError::StalePrecondition {
                entity: event.entity,
                expected: current,
                incoming: event.prior_state,
            });
        }
        if event.trust_marks_before != *trust_marks {
            return Err(InteractionError::TrustPrecondition {
                expected: *trust_marks,
                incoming: event.trust_marks_before,
            });
        }
        let transition = expected_transition(graph, mastery, event.entity, current, *trust_marks)?;
        if event.new_state != transition.new_state
            || event.synthesis_completion != transition.synthesis_completion
            || event.trust_marks_after != transition.trust_marks_after
        {
            return Err(InteractionError::TransitionMismatch(event.entity));
        }

        let mut next_state = self.clone();
        let mut next_mastery = mastery.clone();
        if let Some(node) = transition.synthesis_completion {
            next_mastery.mark_synthesis_completed(graph, node)?;
        }
        let next_trust = transition.trust_marks_after;
        next_state.states.insert(event.entity, transition.new_state);
        next_state.last_event_sequence = event.event_sequence;

        *self = next_state;
        *mastery = next_mastery;
        *trust_marks = next_trust;
        Ok(())
    }

    pub fn replay(
        graph: &MasteryGraph,
        initial_mastery: MasteryState,
        initial_trust_marks: u32,
        events: &[InteractionEvent],
    ) -> Result<InteractionReplay, InteractionError> {
        let mut state = Self::starter();
        let mut mastery = initial_mastery;
        let mut trust_marks = initial_trust_marks;
        for event in events {
            state.apply_event(graph, &mut mastery, &mut trust_marks, event)?;
        }
        Ok(InteractionReplay {
            state,
            mastery,
            trust_marks,
        })
    }
}

impl Default for InteractionState {
    fn default() -> Self {
        Self::starter()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InteractionReplay {
    pub state: InteractionState,
    pub mastery: MasteryState,
    pub trust_marks: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ExpectedTransition {
    new_state: SemanticEntityState,
    synthesis_completion: Option<MasteryNodeId>,
    trust_marks_after: u32,
}

fn expected_transition(
    graph: &MasteryGraph,
    mastery: &MasteryState,
    entity: SemanticEntityId,
    state: SemanticEntityState,
    trust_marks: u32,
) -> Result<ExpectedTransition, InteractionError> {
    match (entity, state) {
        (SemanticEntityId::SwitchboardKeeper, SemanticEntityState::KeeperWaiting) => {
            let missing = mastery.missing_prerequisites(graph, SYNTH_VERIFIABLE_PUBLICATION);
            if !missing.is_empty() {
                return Err(InteractionError::MissingPrerequisites { entity, missing });
            }
            if mastery.node_mastered(graph, SYNTH_VERIFIABLE_PUBLICATION) {
                return Err(InteractionError::AlreadyFinal(entity));
            }
            Ok(ExpectedTransition {
                new_state: SemanticEntityState::KeeperAuthorized,
                synthesis_completion: Some(SYNTH_VERIFIABLE_PUBLICATION),
                trust_marks_after: trust_marks,
            })
        }
        (SemanticEntityId::SwitchboardKeeper, SemanticEntityState::KeeperAuthorized) => {
            Err(InteractionError::AlreadyFinal(entity))
        }
        (SemanticEntityId::ProvenanceRelay, SemanticEntityState::RelayDormant) => {
            if !mastery.node_mastered(graph, SYNTH_VERIFIABLE_PUBLICATION) {
                return Err(InteractionError::MissingPrerequisites {
                    entity,
                    missing: vec![SYNTH_VERIFIABLE_PUBLICATION],
                });
            }
            Ok(ExpectedTransition {
                new_state: SemanticEntityState::RelayPrepared,
                synthesis_completion: None,
                trust_marks_after: trust_marks,
            })
        }
        (SemanticEntityId::ProvenanceRelay, SemanticEntityState::RelayPrepared) => {
            let missing = mastery.missing_prerequisites(graph, SYNTH_CONTEXTUAL_TRUST);
            if !missing.is_empty() {
                return Err(InteractionError::MissingPrerequisites { entity, missing });
            }
            if mastery.node_mastered(graph, SYNTH_CONTEXTUAL_TRUST) {
                return Err(InteractionError::AlreadyFinal(entity));
            }
            if trust_marks == 0 {
                return Err(InteractionError::ResourceLock {
                    entity,
                    resource: "trust-mark",
                    needed: 1,
                });
            }
            Ok(ExpectedTransition {
                new_state: SemanticEntityState::RelayAttested,
                synthesis_completion: Some(SYNTH_CONTEXTUAL_TRUST),
                trust_marks_after: trust_marks - 1,
            })
        }
        (SemanticEntityId::ProvenanceRelay, SemanticEntityState::RelayAttested) => {
            Err(InteractionError::AlreadyFinal(entity))
        }
        _ => Err(InteractionError::InvalidStateForEntity { entity, state }),
    }
}

fn state_belongs_to_entity(entity: SemanticEntityId, state: SemanticEntityState) -> bool {
    matches!(
        (entity, state),
        (
            SemanticEntityId::SwitchboardKeeper,
            SemanticEntityState::KeeperWaiting | SemanticEntityState::KeeperAuthorized
        ) | (
            SemanticEntityId::ProvenanceRelay,
            SemanticEntityState::RelayDormant
                | SemanticEntityState::RelayPrepared
                | SemanticEntityState::RelayAttested
        )
    )
}

fn validate_snapshot_shape(
    last_event_sequence: u64,
    entries: &[InteractionSnapshotEntry],
) -> Result<(), InteractionError> {
    let state = |entity| {
        entries
            .iter()
            .find(|entry| entry.entity == entity)
            .map(|entry| entry.state)
    };
    let keeper = state(SemanticEntityId::SwitchboardKeeper).ok_or(
        InteractionError::MissingEntityState(SemanticEntityId::SwitchboardKeeper),
    )?;
    let relay = state(SemanticEntityId::ProvenanceRelay).ok_or(
        InteractionError::MissingEntityState(SemanticEntityId::ProvenanceRelay),
    )?;
    let expected_cursor = match (keeper, relay) {
        (SemanticEntityState::KeeperWaiting, SemanticEntityState::RelayDormant) => 0,
        (SemanticEntityState::KeeperAuthorized, SemanticEntityState::RelayDormant) => 1,
        (SemanticEntityState::KeeperAuthorized, SemanticEntityState::RelayPrepared) => 2,
        (SemanticEntityState::KeeperAuthorized, SemanticEntityState::RelayAttested) => 3,
        _ => return Err(InteractionError::SnapshotStateCombination),
    };
    if last_event_sequence != expected_cursor {
        return Err(InteractionError::SnapshotCursor {
            expected: expected_cursor,
            incoming: last_event_sequence,
        });
    }
    Ok(())
}

fn validate_actor(actor: &str) -> Result<(), InteractionError> {
    if actor.is_empty() || actor.len() > MAX_INTERACTION_ACTOR_BYTES {
        return Err(InteractionError::InvalidActor {
            size: actor.len(),
            limit: MAX_INTERACTION_ACTOR_BYTES,
        });
    }
    Ok(())
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InteractionError {
    Sequence {
        expected: u64,
        incoming: u64,
    },
    InvalidActor {
        size: usize,
        limit: usize,
    },
    Location {
        entity: SemanticEntityId,
        actor: Coord,
        target: Coord,
        radius: i32,
    },
    MissingEntityState(SemanticEntityId),
    StalePrecondition {
        entity: SemanticEntityId,
        expected: SemanticEntityState,
        incoming: SemanticEntityState,
    },
    TrustPrecondition {
        expected: u32,
        incoming: u32,
    },
    MissingPrerequisites {
        entity: SemanticEntityId,
        missing: Vec<MasteryNodeId>,
    },
    ResourceLock {
        entity: SemanticEntityId,
        resource: &'static str,
        needed: u32,
    },
    TransitionMismatch(SemanticEntityId),
    AlreadyFinal(SemanticEntityId),
    InvalidStateForEntity {
        entity: SemanticEntityId,
        state: SemanticEntityState,
    },
    Mastery(MasteryReplayError),
    SnapshotStateCount {
        count: usize,
        expected: usize,
    },
    SnapshotDuplicateEntity(SemanticEntityId),
    SnapshotStateCombination,
    SnapshotCursor {
        expected: u64,
        incoming: u64,
    },
}

impl From<MasteryReplayError> for InteractionError {
    fn from(value: MasteryReplayError) -> Self {
        Self::Mastery(value)
    }
}

impl fmt::Display for InteractionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Sequence { expected, incoming } => {
                write!(
                    f,
                    "interaction sequence {incoming} does not match next {expected}"
                )
            }
            Self::InvalidActor { size, limit } => {
                write!(f, "interaction actor length {size} is outside 1..={limit}")
            }
            Self::Location {
                entity,
                actor,
                target,
                radius,
            } => write!(
                f,
                "{} is out of reach from {},{}; target {},{} radius {}",
                entity.key(),
                actor.x,
                actor.y,
                target.x,
                target.y,
                radius
            ),
            Self::MissingEntityState(entity) => {
                write!(f, "{} has no bounded semantic state", entity.key())
            }
            Self::StalePrecondition {
                entity,
                expected,
                incoming,
            } => write!(
                f,
                "{} expected prior state {} but event claims {}",
                entity.key(),
                expected.label(),
                incoming.label()
            ),
            Self::TrustPrecondition { expected, incoming } => write!(
                f,
                "interaction trust-mark precondition {incoming} does not match {expected}"
            ),
            Self::MissingPrerequisites { entity, missing } => write!(
                f,
                "{} is graph-locked by mastery nodes {:?}",
                entity.key(),
                missing
            ),
            Self::ResourceLock {
                entity,
                resource,
                needed,
            } => write!(f, "{} needs {needed} {resource}", entity.key()),
            Self::TransitionMismatch(entity) => {
                write!(
                    f,
                    "{} event transition does not match authority",
                    entity.key()
                )
            }
            Self::AlreadyFinal(entity) => {
                write!(f, "{} is already in its final state", entity.key())
            }
            Self::InvalidStateForEntity { entity, state } => {
                write!(f, "state {} is invalid for {}", state.label(), entity.key())
            }
            Self::Mastery(error) => write!(f, "mastery transition rejected: {error}"),
            Self::SnapshotStateCount { count, expected } => write!(
                f,
                "interaction snapshot has {count} states; expected {expected}"
            ),
            Self::SnapshotDuplicateEntity(entity) => {
                write!(f, "interaction snapshot repeats {}", entity.key())
            }
            Self::SnapshotStateCombination => {
                write!(f, "interaction snapshot state combination is unreachable")
            }
            Self::SnapshotCursor { expected, incoming } => write!(
                f,
                "interaction snapshot cursor {incoming} does not match reachable cursor {expected}"
            ),
        }
    }
}

impl std::error::Error for InteractionError {}
