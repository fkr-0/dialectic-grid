use dg_domain::{Capability, PeerTrust, QuestDefinition, SafetyInvariants};
use dg_protocol::{FederatedEvent, FederatedPayload};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub const MAX_FEDERATION_EVENTS: usize = 256;
pub const MAX_SEEN_EVENTS: usize = 512;
pub const MAX_IMPORTED_CONTENT: usize = 128;
pub const MAX_PENDING_GOVERNANCE: usize = 64;
pub const MAX_PEERS: usize = 32;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FederationState {
    pub node_id: String,
    pub peers: BTreeMap<String, PeerTrust>,
    pub outbound: Vec<FederatedEvent>,
    pub seen: BTreeSet<String>,
    pub content_provenance: BTreeMap<String, String>,
    pub imported_content: BTreeMap<String, QuestDefinition>,
    pub pending_governance: BTreeMap<String, FederatedEvent>,
    pub blocked_origins: BTreeSet<String>,
}

impl FederationState {
    pub fn new(node_id: impl Into<String>) -> Self {
        Self {
            node_id: node_id.into(),
            peers: BTreeMap::new(),
            outbound: Vec::new(),
            seen: BTreeSet::new(),
            content_provenance: BTreeMap::new(),
            imported_content: BTreeMap::new(),
            pending_governance: BTreeMap::new(),
            blocked_origins: BTreeSet::new(),
        }
    }

    pub fn set_peer(&mut self, trust: PeerTrust) {
        if self.peers.len() >= MAX_PEERS && !self.peers.contains_key(&trust.node_id) {
            return;
        }
        self.peers.insert(trust.node_id.clone(), trust);
    }

    pub fn revoke(&mut self, node_id: &str) -> bool {
        if let Some(peer) = self.peers.get_mut(node_id) {
            peer.revoked = true;
            self.blocked_origins.insert(node_id.to_string());
            true
        } else {
            false
        }
    }

    pub fn publish(
        &mut self,
        capability: Capability,
        origin_cursor: u64,
        payload: FederatedPayload,
    ) -> FederatedEvent {
        let suffix = match &payload {
            FederatedPayload::Content(q) => format!("content:{}", q.id),
            FederatedPayload::GovernanceIntent { proposal_id, .. } => format!("gov:{proposal_id}"),
            FederatedPayload::PresenceHint { player, .. } => {
                format!("presence:{player}:{origin_cursor}")
            }
        };
        let event = FederatedEvent {
            event_id: format!("{}:{suffix}", self.node_id),
            origin_node: self.node_id.clone(),
            origin_cursor,
            capability,
            hops: vec![self.node_id.clone()],
            payload,
        };
        self.remember(event.event_id.clone());
        if !self.outbound.iter().any(|e| e.event_id == event.event_id) {
            if self.outbound.len() >= MAX_FEDERATION_EVENTS {
                self.outbound.remove(0);
            }
            self.outbound.push(event.clone());
        }
        event
    }

    pub fn export(
        &self,
        requester_node: &str,
        since: u64,
        capability: Capability,
    ) -> Result<Vec<FederatedEvent>, String> {
        let peer = self
            .peers
            .get(requester_node)
            .ok_or("requester is not a trusted peer")?;
        if peer.revoked {
            return Err("peer is revoked".into());
        }
        if !peer.capabilities.contains(&capability) {
            return Err("capability not granted".into());
        }
        Ok(self
            .outbound
            .iter()
            .filter(|e| e.origin_cursor > since && e.capability == capability)
            .take(8)
            .cloned()
            .collect())
    }

    pub fn import(
        &mut self,
        from_peer: &str,
        mut event: FederatedEvent,
        safety: &SafetyInvariants,
    ) -> Result<bool, String> {
        let peer = self
            .peers
            .get(from_peer)
            .ok_or("source is not a trusted peer")?;
        if peer.revoked || self.blocked_origins.contains(&event.origin_node) {
            return Err("source or origin is revoked".into());
        }
        if !peer.capabilities.contains(&event.capability) {
            return Err("capability not granted".into());
        }
        if event.hops.iter().any(|hop| hop == &self.node_id) {
            return Err("federation loop detected".into());
        }
        if event.hops.len() >= usize::from(safety.max_federation_hops) {
            return Err("maximum federation hops exceeded".into());
        }
        if self.seen.contains(&event.event_id) {
            return Ok(false);
        }
        match &event.payload {
            FederatedPayload::Content(q) => {
                if self.content_provenance.contains_key(&q.id) {
                    return Ok(false);
                }
                if self.imported_content.len() >= MAX_IMPORTED_CONTENT {
                    return Err(
                        "imported content cap reached; moderation/compaction required".into(),
                    );
                }
                self.imported_content.insert(q.id.clone(), q.clone());
                self.content_provenance
                    .insert(q.id.clone(), event.event_id.clone());
            }
            FederatedPayload::GovernanceIntent { .. } => {
                if !peer.governance_opt_in {
                    return Err("peer governance is not opted in".into());
                }
                if self.pending_governance.contains_key(&event.event_id) {
                    return Ok(false);
                }
                if self.pending_governance.len() >= MAX_PENDING_GOVERNANCE {
                    return Err("pending governance cap reached; resolve old intents first".into());
                }
                self.pending_governance
                    .insert(event.event_id.clone(), event.clone());
            }
            FederatedPayload::PresenceHint { .. } => {}
        }
        event.hops.push(self.node_id.clone());
        self.remember(event.event_id.clone());
        if !self.outbound.iter().any(|e| e.event_id == event.event_id) {
            if self.outbound.len() >= MAX_FEDERATION_EVENTS {
                self.outbound.remove(0);
            }
            self.outbound.push(event);
        }
        Ok(true)
    }

    fn remember(&mut self, event_id: String) {
        if self.seen.len() >= MAX_SEEN_EVENTS && !self.seen.contains(&event_id) {
            if let Some(oldest_lexical) = self.seen.iter().next().cloned() {
                self.seen.remove(&oldest_lexical);
            }
        }
        self.seen.insert(event_id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dg_domain::{District, KnowledgeDomain};

    fn trust(node: &str) -> PeerTrust {
        PeerTrust {
            node_id: node.into(),
            capabilities: [Capability::Content].into_iter().collect(),
            revoked: false,
            governance_opt_in: false,
        }
    }

    fn quest() -> QuestDefinition {
        QuestDefinition {
            id: "q".into(),
            title: "Q".into(),
            district: District::Commons,
            domains: vec![KnowledgeDomain::ComputerScience],
            prompt: "p".into(),
            rubric_terms: vec!["x".into()],
            min_terms_for_pass: 1,
            base_xp: 1,
            base_resources: 1,
            unlock: None,
            synthesis_note: "s".into(),
        }
    }

    #[test]
    fn opt_in_dedupe_revocation_and_loop_prevention() {
        let mut a = FederationState::new("a");
        let mut b = FederationState::new("b");
        a.set_peer(trust("b"));
        b.set_peer(trust("a"));
        let event = a.publish(Capability::Content, 1, FederatedPayload::Content(quest()));
        assert!(b
            .import("a", event.clone(), &SafetyInvariants::default())
            .unwrap());
        assert!(!b
            .import("a", event.clone(), &SafetyInvariants::default())
            .unwrap());
        let bounced = b.outbound.last().unwrap().clone();
        assert!(a
            .import("b", bounced, &SafetyInvariants::default())
            .is_err());
        b.revoke("a");
        let later = a.publish(
            Capability::Content,
            2,
            FederatedPayload::Content(QuestDefinition {
                id: "q2".into(),
                ..quest()
            }),
        );
        assert!(b.import("a", later, &SafetyInvariants::default()).is_err());
    }
}
