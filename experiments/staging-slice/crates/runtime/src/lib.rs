pub mod content;
pub mod federation;
pub mod governance;
pub mod persistence;
pub mod world;

use content::{catalog, score};
use dg_domain::{
    fnv1a64, BallotChoice, Capability, ChatMessage, CoopPuzzle, DecisionScope, DeltaRecord,
    GovernableKey, GovernableState, GovernableValue, Npc, PeerTrust, PlayerState, Position,
    Proposal, QuestDefinition, QuestResult, SafetyInvariants, VotingMechanism, WorldDelta,
    WorldObject, WorldSnapshot, MAX_CHAT_BYTES, MAX_PLAYERS,
};
use dg_protocol::{FederatedEvent, FederatedPayload};
use federation::FederationState;
use governance::{GovernanceBook, GovernanceEvent};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use world::{starter_npcs, starter_objects, WorldMap};

const DELTA_RETENTION: usize = 512;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PersistedRealm {
    pub realm_id: String,
    pub epoch: u64,
    pub cursor: u64,
    pub players: BTreeMap<String, PlayerState>,
    pub governable: GovernableState,
    pub deltas: Vec<DeltaRecord>,
    pub chat: Vec<ChatMessage>,
    pub coop: CoopPuzzle,
    pub governance: GovernanceBook,
    pub federation: FederationState,
}

#[derive(Clone, Debug)]
pub enum SessionStart {
    Full(WorldSnapshot),
    Resumed {
        realm_id: String,
        epoch: u64,
        cursor: u64,
        deltas: Vec<DeltaRecord>,
    },
}

pub struct RealmRuntime {
    pub realm_id: String,
    pub epoch: u64,
    pub cursor: u64,
    pub players: BTreeMap<String, PlayerState>,
    pub governable: GovernableState,
    pub deltas: Vec<DeltaRecord>,
    pub chat: Vec<ChatMessage>,
    pub coop: CoopPuzzle,
    pub governance: GovernanceBook,
    pub federation: FederationState,
    pub safety: SafetyInvariants,
    pub world: WorldMap,
    pub npcs: Vec<Npc>,
    pub objects: Vec<WorldObject>,
    pub quests: BTreeMap<String, QuestDefinition>,
}

impl RealmRuntime {
    pub fn new(realm_id: impl Into<String>) -> Self {
        let realm_id = realm_id.into();
        Self {
            federation: FederationState::new(realm_id.clone()),
            realm_id,
            epoch: 0,
            cursor: 0,
            players: BTreeMap::new(),
            governable: GovernableState::default(),
            deltas: Vec::new(),
            chat: Vec::new(),
            coop: CoopPuzzle {
                id: "commons-counterpoint".into(),
                contributions: BTreeMap::new(),
                solved: false,
            },
            governance: GovernanceBook::default(),
            safety: SafetyInvariants::default(),
            world: WorldMap::default(),
            npcs: starter_npcs(),
            objects: starter_objects(),
            quests: catalog(),
        }
    }

    pub fn from_persisted(p: PersistedRealm) -> Self {
        Self {
            realm_id: p.realm_id,
            epoch: p.epoch,
            cursor: p.cursor,
            players: p.players,
            governable: p.governable,
            deltas: p.deltas,
            chat: p.chat,
            coop: p.coop,
            governance: p.governance,
            federation: p.federation,
            safety: SafetyInvariants::default(),
            world: WorldMap::default(),
            npcs: starter_npcs(),
            objects: starter_objects(),
            quests: catalog(),
        }
    }

    pub fn persisted(&self) -> PersistedRealm {
        PersistedRealm {
            realm_id: self.realm_id.clone(),
            epoch: self.epoch,
            cursor: self.cursor,
            players: self.players.clone(),
            governable: self.governable.clone(),
            deltas: self.deltas.clone(),
            chat: self.chat.clone(),
            coop: self.coop.clone(),
            governance: self.governance.clone(),
            federation: self.federation.clone(),
        }
    }

    pub fn set_peer(&mut self, trust: PeerTrust) {
        self.federation.set_peer(trust);
    }

    pub fn hello(&mut self, player: &str, resume_cursor: u64) -> Result<SessionStart, String> {
        if player.is_empty()
            || player.len() > 48
            || !player
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
        {
            return Err("player id must be 1..48 ASCII letters, digits, '-' or '_'".into());
        }
        let existed = self.players.contains_key(player);
        if !existed && self.players.len() >= MAX_PLAYERS {
            return Err(format!("realm player cap reached ({MAX_PLAYERS})"));
        }
        if !existed {
            let state = PlayerState::new(player);
            self.players.insert(player.to_string(), state.clone());
            self.record(WorldDelta::PlayerJoined(state));
        }
        if let Some(state) = self.players.get_mut(player) {
            state.connected = true;
        }

        let oldest = self
            .deltas
            .first()
            .map_or(self.cursor, |d| d.cursor.saturating_sub(1));
        if existed && resume_cursor > 0 && resume_cursor >= oldest && resume_cursor <= self.cursor {
            Ok(SessionStart::Resumed {
                realm_id: self.realm_id.clone(),
                epoch: self.epoch,
                cursor: self.cursor,
                deltas: self
                    .deltas
                    .iter()
                    .filter(|d| d.cursor > resume_cursor)
                    .cloned()
                    .collect(),
            })
        } else {
            Ok(SessionStart::Full(self.snapshot()))
        }
    }

    pub fn disconnect(&mut self, player: &str) {
        if let Some(state) = self.players.get_mut(player) {
            state.connected = false;
        }
    }

    pub fn move_player(&mut self, player: &str, dx: i16, dy: i16) -> Result<WorldDelta, String> {
        if dx.unsigned_abs() + dy.unsigned_abs() != 1 {
            return Err("movement must be one cardinal tile".into());
        }
        let from = self.players.get(player).ok_or("unknown player")?.position;
        let to = Position {
            x: from.x + dx,
            y: from.y + dy,
        };
        if !self.world.walkable(to, &self.governable) {
            return Err("collision: destination is not walkable".into());
        }
        if self
            .players
            .values()
            .any(|p| p.connected && p.id != player && p.position == to)
        {
            return Err("collision: another player occupies the tile".into());
        }
        self.players
            .get_mut(player)
            .expect("checked above")
            .position = to;
        let delta = WorldDelta::PlayerMoved {
            id: player.into(),
            from,
            to,
        };
        self.record(delta.clone());
        Ok(delta)
    }

    pub fn answer_quest(
        &mut self,
        player: &str,
        quest_id: &str,
        response: &str,
        confidence: u8,
    ) -> Result<QuestResult, String> {
        if response.len() > 2048 {
            return Err("quest response exceeds 2048 bytes".into());
        }
        let quest = self
            .quests
            .get(quest_id)
            .or_else(|| self.federation.imported_content.get(quest_id))
            .cloned()
            .ok_or("unknown quest")?;
        let player_state = self.players.get(player).ok_or("unknown player")?;
        let prior = quest
            .domains
            .first()
            .and_then(|d| player_state.mastery.get(d));
        let result = score(
            &quest,
            response,
            confidence,
            self.epoch,
            prior,
            self.governable.resource_rate,
        );
        let state = self.players.get_mut(player).expect("checked above");
        state.xp = state.xp.saturating_add(result.xp_awarded);
        state.resources = state.resources.saturating_add(result.resources_awarded);
        for domain in &quest.domains {
            let mastery = state.mastery.entry(*domain).or_default();
            mastery.attempts = mastery.attempts.saturating_add(1);
            mastery.score_permille = i32::from(mastery.score_permille)
                .saturating_add(i32::from(result.mastery_delta))
                .clamp(0, 1000) as u16;
            mastery.due_epoch = result.next_review_epoch;
            mastery.confidence_bias = mastery.confidence_bias.saturating_add(
                i16::from(confidence).saturating_mul(10) - result.score_permille as i16,
            );
        }
        if result.score_permille >= 500 {
            state.completed_quests.insert(quest_id.into());
            *state
                .reputation
                .entry(format!("{:?}", quest.district))
                .or_insert(0) += 1;
            if let Some(item) = &result.unlocked {
                state.inventory.insert(item.clone());
            }
        }
        let delta = WorldDelta::Progression {
            id: player.into(),
            xp: state.xp,
            resources: state.resources,
            item: result.unlocked.clone(),
        };
        self.record(delta);
        Ok(result)
    }

    pub fn chat(&mut self, player: &str, body: &str) -> Result<WorldDelta, String> {
        if !self.players.contains_key(player) {
            return Err("unknown player".into());
        }
        if body.is_empty() || body.len() > MAX_CHAT_BYTES {
            return Err(format!("chat must be 1..={MAX_CHAT_BYTES} bytes"));
        }
        let message = ChatMessage {
            cursor: self.cursor + 1,
            from: player.into(),
            body: body.into(),
        };
        self.chat.push(message.clone());
        if self.chat.len() > 32 {
            self.chat.remove(0);
        }
        let delta = WorldDelta::Chat(message);
        self.record(delta.clone());
        Ok(delta)
    }

    pub fn coop(
        &mut self,
        player: &str,
        puzzle_id: &str,
        contribution: &str,
    ) -> Result<WorldDelta, String> {
        if puzzle_id != self.coop.id {
            return Err("unknown cooperative puzzle".into());
        }
        if self.coop.solved {
            return Err("cooperative puzzle is already solved".into());
        }
        if !self.players.contains_key(player) {
            return Err("unknown player".into());
        }
        if contribution.len() < 3 || contribution.len() > 240 {
            return Err("contribution must be 3..240 bytes".into());
        }
        self.coop
            .contributions
            .insert(player.into(), contribution.into());
        if self.coop.contributions.len() < 2 {
            return Ok(WorldDelta::PuzzleSolved {
                id: puzzle_id.into(),
                players: Vec::new(),
            });
        }
        let unique: BTreeSet<_> = self
            .coop
            .contributions
            .values()
            .map(|v| v.to_ascii_lowercase())
            .collect();
        if unique.len() < 2 {
            return Err("co-op puzzle requires distinct interpretations".into());
        }
        self.coop.solved = true;
        let players: Vec<String> = self.coop.contributions.keys().cloned().collect();
        for id in &players {
            if let Some(state) = self.players.get_mut(id) {
                state.xp = state.xp.saturating_add(10);
                state.resources = state
                    .resources
                    .saturating_add(self.governable.resource_rate);
                state.inventory.insert("counterpoint-token".into());
            }
        }
        let delta = WorldDelta::PuzzleSolved {
            id: puzzle_id.into(),
            players,
        };
        self.record(delta.clone());
        Ok(delta)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn propose(
        &mut self,
        player: &str,
        scope: DecisionScope,
        mechanism: VotingMechanism,
        key: GovernableKey,
        value: GovernableValue,
        quorum_permille: u16,
        sunset_after: Option<u64>,
    ) -> Result<Proposal, String> {
        let eligible = self.players.keys().cloned().collect();
        self.governance.create(
            &self.realm_id,
            player,
            eligible,
            self.epoch,
            scope,
            mechanism,
            key,
            value,
            quorum_permille,
            sunset_after,
            &self.governable,
            None,
        )
    }

    pub fn vote(
        &mut self,
        player: &str,
        proposal_id: u64,
        choice: BallotChoice,
    ) -> Result<Proposal, String> {
        self.governance.vote(proposal_id, player, choice)
    }

    pub fn tick(&mut self, steps: u64) -> Result<Vec<WorldDelta>, String> {
        if steps == 0 || steps > 64 {
            return Err("tick steps must be 1..=64".into());
        }
        let mut deltas = Vec::new();
        for _ in 0..steps {
            self.epoch += 1;
            for event in self.governance.tick(self.epoch, &mut self.governable) {
                match event {
                    GovernanceEvent::Activated {
                        proposal_id,
                        scope,
                        key,
                        value,
                        proof,
                        imported_intent_id,
                    } => {
                        let delta = WorldDelta::GovernableChanged {
                            key,
                            value: value.clone(),
                        };
                        self.record(delta.clone());
                        deltas.push(delta);
                        if scope == DecisionScope::Federated && imported_intent_id.is_none() {
                            self.federation.publish(
                                Capability::Governance,
                                self.cursor,
                                FederatedPayload::GovernanceIntent {
                                    proposal_id,
                                    key,
                                    value,
                                    outcome_proof: proof,
                                },
                            );
                        }
                    }
                    GovernanceEvent::RolledBack { key, value, .. } => {
                        let delta = WorldDelta::GovernableChanged { key, value };
                        self.record(delta.clone());
                        deltas.push(delta);
                    }
                }
            }
        }
        Ok(deltas)
    }

    pub fn publish_content(&mut self, quest_id: &str) -> Result<FederatedEvent, String> {
        let quest = self
            .quests
            .get(quest_id)
            .or_else(|| self.federation.imported_content.get(quest_id))
            .cloned()
            .ok_or("unknown quest")?;
        Ok(self.federation.publish(
            Capability::Content,
            self.cursor,
            FederatedPayload::Content(quest),
        ))
    }

    pub fn federation_export(
        &self,
        requester_node: &str,
        since: u64,
        capability: Capability,
    ) -> Result<Vec<FederatedEvent>, String> {
        self.federation.export(requester_node, since, capability)
    }

    pub fn import_federated(
        &mut self,
        from_peer: &str,
        events: Vec<FederatedEvent>,
    ) -> Result<usize, String> {
        let mut imported = 0;
        for event in events {
            let event_id = event.event_id.clone();
            let origin = event.origin_node.clone();
            if self.federation.import(from_peer, event, &self.safety)? {
                imported += 1;
                self.record(WorldDelta::FederationImported { event_id, origin });
            }
        }
        Ok(imported)
    }

    pub fn ratify_federated(
        &mut self,
        player: &str,
        event_id: &str,
        quorum_permille: u16,
    ) -> Result<Proposal, String> {
        if self
            .governance
            .proposals
            .values()
            .any(|p| p.imported_intent_id.as_deref() == Some(event_id))
        {
            return Err("federated intent already has a local ratification proposal".into());
        }
        let event = self
            .federation
            .pending_governance
            .get(event_id)
            .cloned()
            .ok_or("unknown pending federated governance intent")?;
        let FederatedPayload::GovernanceIntent { key, value, .. } = event.payload else {
            return Err("event is not a governance intent".into());
        };
        let eligible = self.players.keys().cloned().collect();
        self.governance.create(
            &self.realm_id,
            player,
            eligible,
            self.epoch,
            DecisionScope::Federated,
            VotingMechanism::SimpleMajority,
            key,
            value,
            quorum_permille,
            None,
            &self.governable,
            Some(event_id.into()),
        )
    }

    pub fn revoke_peer(&mut self, node_id: &str) -> Result<(), String> {
        self.federation
            .revoke(node_id)
            .then_some(())
            .ok_or_else(|| "unknown peer".into())
    }

    pub fn snapshot(&self) -> WorldSnapshot {
        let visible = self
            .players
            .values()
            .filter(|p| p.connected)
            .map(|p| (p.id.clone(), p.position));
        WorldSnapshot {
            realm_id: self.realm_id.clone(),
            epoch: self.epoch,
            cursor: self.cursor,
            rows: self
                .world
                .rows(&self.governable, visible, &self.npcs, &self.objects),
            players: self.players.clone(),
            npcs: self.npcs.clone(),
            objects: self.objects.clone(),
            governable: self.governable.clone(),
            recent_chat: self.chat.clone(),
        }
    }

    pub fn state_digest(&self) -> String {
        let bytes = serde_json::to_vec(&self.persisted()).unwrap_or_default();
        format!("fnv1a64:{:016x}", fnv1a64(&bytes))
    }

    fn record(&mut self, delta: WorldDelta) {
        self.cursor += 1;
        let record = DeltaRecord {
            cursor: self.cursor,
            delta,
        };
        self.deltas.push(record);
        if self.deltas.len() > DELTA_RETENTION {
            self.deltas.remove(0);
        }
        for player in self.players.values_mut().filter(|p| p.connected) {
            player.last_cursor = self.cursor;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn progression_and_resume_do_not_duplicate_rewards() {
        let mut realm = RealmRuntime::new("r");
        realm.hello("alice", 0).unwrap();
        let before = realm.cursor;
        let result = realm
            .answer_quest(
                "alice",
                "code-bounded-map",
                "Use iterator take then map so work is bounded",
                80,
            )
            .unwrap();
        assert!(result.xp_awarded > 0);
        let xp = realm.players["alice"].xp;
        let cursor = realm.cursor;
        realm.disconnect("alice");
        match realm.hello("alice", before).unwrap() {
            SessionStart::Resumed {
                cursor: resumed,
                deltas,
                ..
            } => {
                assert_eq!(resumed, cursor);
                assert!(!deltas.is_empty());
            }
            SessionStart::Full(_) => panic!("expected delta resume"),
        }
        assert_eq!(realm.players["alice"].xp, xp);
    }

    #[test]
    fn deterministic_action_replay_has_same_digest() {
        fn run() -> String {
            let mut realm = RealmRuntime::new("r");
            realm.hello("alice", 0).unwrap();
            realm.move_player("alice", 1, 0).unwrap();
            realm
                .answer_quest(
                    "alice",
                    "wall-composition",
                    "focal negative value rhythm contrast",
                    70,
                )
                .unwrap();
            realm.chat("alice", "a bounded hello").unwrap();
            realm.state_digest()
        }
        assert_eq!(run(), run());
    }

    #[test]
    fn imported_federated_governance_never_applies_without_local_ratification() {
        let mut alpha = RealmRuntime::new("alpha");
        let mut beta = RealmRuntime::new("beta");
        let caps: BTreeSet<Capability> = [Capability::Governance].into_iter().collect();
        alpha.set_peer(PeerTrust {
            node_id: "beta".into(),
            capabilities: caps.clone(),
            revoked: false,
            governance_opt_in: true,
        });
        beta.set_peer(PeerTrust {
            node_id: "alpha".into(),
            capabilities: caps,
            revoked: false,
            governance_opt_in: true,
        });
        alpha.hello("alice", 0).unwrap();
        alpha.hello("bob", 0).unwrap();
        beta.hello("cara", 0).unwrap();
        beta.hello("dan", 0).unwrap();
        let p = alpha
            .propose(
                "alice",
                DecisionScope::Federated,
                VotingMechanism::SimpleMajority,
                GovernableKey::ResourceRate,
                GovernableValue::U32(2),
                500,
                None,
            )
            .unwrap();
        alpha.vote("alice", p.id, BallotChoice::Yes).unwrap();
        alpha.vote("bob", p.id, BallotChoice::Yes).unwrap();
        alpha.tick(3).unwrap();
        let events = alpha
            .federation_export("beta", 0, Capability::Governance)
            .unwrap();
        beta.import_federated("alpha", events).unwrap();
        assert_eq!(beta.governable.resource_rate, 1);
        let local = beta.ratify_federated("cara", "alpha:gov:1", 500).unwrap();
        beta.vote("cara", local.id, BallotChoice::Yes).unwrap();
        beta.vote("dan", local.id, BallotChoice::Yes).unwrap();
        beta.tick(3).unwrap();
        assert_eq!(beta.governable.resource_rate, 2);
    }
}
