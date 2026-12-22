use dg_protocol::{encode_line, Envelope, ServerResponse};
use dg_runtime::RealmRuntime;
use std::collections::VecDeque;

#[derive(Clone, Debug)]
pub struct FaultLink<T> {
    now_ms: u64,
    latency_ms: u64,
    bandwidth_bytes_per_tick: usize,
    drop_every: Option<usize>,
    sent: usize,
    queued: VecDeque<(u64, usize, T)>,
}

impl<T> FaultLink<T> {
    pub fn new(
        latency_ms: u64,
        bandwidth_bytes_per_tick: usize,
        drop_every: Option<usize>,
    ) -> Self {
        Self {
            now_ms: 0,
            latency_ms,
            bandwidth_bytes_per_tick: bandwidth_bytes_per_tick.max(1),
            drop_every,
            sent: 0,
            queued: VecDeque::new(),
        }
    }

    pub fn send(&mut self, bytes: usize, value: T) {
        self.sent += 1;
        if self.drop_every.is_some_and(|n| n > 0 && self.sent % n == 0) {
            return;
        }
        let serialization_ticks = bytes.div_ceil(self.bandwidth_bytes_per_tick) as u64;
        let ready = self.now_ms + self.latency_ms + serialization_ticks * 100;
        self.queued.push_back((ready, bytes, value));
    }

    pub fn advance(&mut self, milliseconds: u64) -> Vec<T> {
        self.now_ms += milliseconds;
        let mut delivered = Vec::new();
        while self
            .queued
            .front()
            .is_some_and(|(ready, _, _)| *ready <= self.now_ms)
        {
            if let Some((_, _, value)) = self.queued.pop_front() {
                delivered.push(value);
            }
        }
        delivered
    }
}

pub fn wire_metrics() -> Result<(usize, usize), String> {
    let mut realm = RealmRuntime::new("metric");
    let start = realm.hello("alice", 0).map_err(|e| e.to_string())?;
    let snapshot = match start {
        dg_runtime::SessionStart::Full(snapshot) => snapshot,
        _ => return Err("unexpected resume".into()),
    };
    let full = encode_line(&Envelope::new(1, ServerResponse::Welcome { snapshot }))
        .map_err(|e| e.to_string())?
        .len();
    let delta = realm
        .move_player("alice", 1, 0)
        .map_err(|e| e.to_string())?;
    let small = encode_line(&Envelope::new(
        2,
        ServerResponse::Delta {
            cursor: realm.cursor,
            delta,
        },
    ))
    .map_err(|e| e.to_string())?
    .len();
    Ok((full, small))
}

#[cfg(test)]
mod tests {
    use super::*;
    use dg_domain::{
        BallotChoice, Capability, DecisionScope, GovernableKey, GovernableValue, PeerTrust,
        VotingMechanism,
    };

    fn trust(node: &str, governance: bool) -> PeerTrust {
        PeerTrust {
            node_id: node.into(),
            capabilities: [Capability::Content, Capability::Governance]
                .into_iter()
                .collect(),
            revoked: false,
            governance_opt_in: governance,
        }
    }

    #[test]
    fn high_latency_low_bandwidth_and_drop_are_deterministic() {
        let mut link = FaultLink::new(800, 128, Some(3));
        link.send(64, 1);
        link.send(256, 2);
        link.send(64, 3);
        assert!(link.advance(800).is_empty());
        assert_eq!(link.advance(100), vec![1]);
        assert_eq!(link.advance(200), vec![2]);
        assert!(link.advance(5_000).is_empty());
    }

    #[test]
    fn local_and_federated_governance_authority_are_distinct() {
        let mut a = RealmRuntime::new("a");
        let mut b = RealmRuntime::new("b");
        a.set_peer(trust("b", true));
        b.set_peer(trust("a", true));
        for (realm, names) in [(&mut a, ["alice", "bob"]), (&mut b, ["cara", "dan"])] {
            for name in names {
                realm.hello(name, 0).unwrap();
            }
        }

        let local = a
            .propose(
                "alice",
                DecisionScope::RealmLocal,
                VotingMechanism::SimpleMajority,
                GovernableKey::PublicGateOpen,
                GovernableValue::Bool(true),
                500,
                None,
            )
            .unwrap();
        a.vote("alice", local.id, BallotChoice::Yes).unwrap();
        a.vote("bob", local.id, BallotChoice::Yes).unwrap();
        a.tick(3).unwrap();
        assert!(a.governable.public_gate_open);
        assert!(!b.governable.public_gate_open);
        assert!(a
            .federation_export("b", 0, Capability::Governance)
            .unwrap()
            .is_empty());

        let fed = a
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
        a.vote("alice", fed.id, BallotChoice::Yes).unwrap();
        a.vote("bob", fed.id, BallotChoice::Yes).unwrap();
        a.tick(3).unwrap();
        let events = a.federation_export("b", 0, Capability::Governance).unwrap();
        assert_eq!(events.len(), 1);
        b.import_federated("a", events).unwrap();
        assert_eq!(b.governable.resource_rate, 1);
        let ratification = b.ratify_federated("cara", "a:gov:2", 500).unwrap();
        b.vote("cara", ratification.id, BallotChoice::Yes).unwrap();
        b.vote("dan", ratification.id, BallotChoice::Yes).unwrap();
        b.tick(3).unwrap();
        assert_eq!(b.governable.resource_rate, 2);
    }

    #[test]
    fn wire_delta_is_far_smaller_than_initial_snapshot() {
        let (snapshot, delta) = wire_metrics().unwrap();
        assert!(snapshot > delta * 3, "snapshot={snapshot} delta={delta}");
    }
}
