use dg_domain::{
    BallotChoice, Capability, DecisionScope, DeltaRecord, GovernableKey, GovernableValue, Proposal,
    QuestDefinition, QuestResult, VotingMechanism, WorldDelta, WorldSnapshot,
};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::io::{self, BufRead, Write};

pub const PROTOCOL_VERSION: u16 = 1;
pub const MAX_WIRE_BYTES: usize = 16 * 1024;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Envelope<T> {
    pub v: u16,
    pub id: u64,
    pub body: T,
}
impl<T> Envelope<T> {
    pub fn new(id: u64, body: T) -> Self {
        Self {
            v: PROTOCOL_VERSION,
            id,
            body,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ClientRequest {
    Hello {
        player: String,
        resume_cursor: u64,
    },
    Move {
        dx: i16,
        dy: i16,
    },
    Look,
    Quest {
        quest_id: String,
        response: String,
        confidence: u8,
    },
    Chat {
        body: String,
    },
    Coop {
        puzzle_id: String,
        contribution: String,
    },
    Propose {
        scope: DecisionScope,
        mechanism: VotingMechanism,
        key: GovernableKey,
        value: GovernableValue,
        quorum_permille: u16,
        sunset_after: Option<u64>,
    },
    Vote {
        proposal_id: u64,
        choice: BallotChoice,
    },
    Tick {
        steps: u64,
    },
    FederationExport {
        requester_node: String,
        since: u64,
        capability: Capability,
    },
    FederationPull {
        peer_node: String,
        peer_addr: String,
        since: u64,
        capability: Capability,
    },
    PublishContent {
        quest_id: String,
    },
    RatifyFederated {
        event_id: String,
        quorum_permille: u16,
    },
    RevokePeer {
        node_id: String,
    },
    StateDigest,
    Shutdown,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ServerResponse {
    Welcome {
        snapshot: WorldSnapshot,
    },
    Resumed {
        realm_id: String,
        epoch: u64,
        cursor: u64,
        deltas: Vec<DeltaRecord>,
    },
    Snapshot(WorldSnapshot),
    Delta {
        cursor: u64,
        delta: WorldDelta,
    },
    Quest {
        cursor: u64,
        result: QuestResult,
    },
    Proposal(Proposal),
    Ack {
        cursor: u64,
        message: String,
    },
    FederationBatch {
        next_cursor: u64,
        events: Vec<FederatedEvent>,
    },
    Digest {
        digest: String,
        cursor: u64,
    },
    Error {
        code: String,
        message: String,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum FederatedPayload {
    Content(QuestDefinition),
    GovernanceIntent {
        proposal_id: u64,
        key: GovernableKey,
        value: GovernableValue,
        outcome_proof: String,
    },
    PresenceHint {
        player: String,
        district: String,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FederatedEvent {
    pub event_id: String,
    pub origin_node: String,
    pub origin_cursor: u64,
    pub capability: Capability,
    pub hops: Vec<String>,
    pub payload: FederatedPayload,
}

#[derive(Debug)]
pub enum WireError {
    Io(io::Error),
    Oversized,
    Malformed(String),
    Version(u16),
}
impl std::fmt::Display for WireError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(e) => write!(f, "I/O error: {e}"),
            Self::Oversized => write!(f, "payload exceeds {MAX_WIRE_BYTES} bytes"),
            Self::Malformed(e) => write!(f, "malformed payload: {e}"),
            Self::Version(v) => write!(f, "unsupported protocol version {v}"),
        }
    }
}
impl std::error::Error for WireError {}
impl From<io::Error> for WireError {
    fn from(value: io::Error) -> Self {
        Self::Io(value)
    }
}

pub fn encode_line<T: Serialize>(value: &Envelope<T>) -> Result<Vec<u8>, WireError> {
    let mut bytes = serde_json::to_vec(value).map_err(|e| WireError::Malformed(e.to_string()))?;
    if bytes.len() + 1 > MAX_WIRE_BYTES {
        return Err(WireError::Oversized);
    }
    bytes.push(b'\n');
    Ok(bytes)
}
pub fn decode_line<T: DeserializeOwned>(bytes: &[u8]) -> Result<Envelope<T>, WireError> {
    if bytes.len() > MAX_WIRE_BYTES {
        return Err(WireError::Oversized);
    }
    let env: Envelope<T> =
        serde_json::from_slice(bytes).map_err(|e| WireError::Malformed(e.to_string()))?;
    if env.v != PROTOCOL_VERSION {
        return Err(WireError::Version(env.v));
    }
    Ok(env)
}
pub fn read_bounded_line<R: BufRead>(reader: &mut R) -> Result<Option<Vec<u8>>, WireError> {
    let mut out = Vec::with_capacity(256);
    loop {
        let buf = reader.fill_buf()?;
        if buf.is_empty() {
            return if out.is_empty() {
                Ok(None)
            } else {
                Ok(Some(out))
            };
        }
        let take = buf
            .iter()
            .position(|b| *b == b'\n')
            .map_or(buf.len(), |n| n + 1);
        if out.len() + take > MAX_WIRE_BYTES {
            return Err(WireError::Oversized);
        }
        out.extend_from_slice(&buf[..take]);
        reader.consume(take);
        if out.last() == Some(&b'\n') {
            out.pop();
            if out.last() == Some(&b'\r') {
                out.pop();
            }
            return Ok(Some(out));
        }
    }
}
pub fn write_envelope<W: Write, T: Serialize>(
    writer: &mut W,
    env: &Envelope<T>,
) -> Result<usize, WireError> {
    let bytes = encode_line(env)?;
    writer.write_all(&bytes)?;
    writer.flush()?;
    Ok(bytes.len())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::BufReader;
    #[test]
    fn rejects_wrong_version() {
        let bytes = br#"{"v":9,"id":1,"body":"Look"}"#;
        assert!(matches!(
            decode_line::<ClientRequest>(bytes).unwrap_err(),
            WireError::Version(9)
        ));
    }
    #[test]
    fn bounded_reader_rejects_oversize_without_unbounded_growth() {
        let source = vec![b'x'; MAX_WIRE_BYTES + 64];
        let mut reader = BufReader::new(source.as_slice());
        assert!(matches!(
            read_bounded_line(&mut reader),
            Err(WireError::Oversized)
        ));
    }
    #[test]
    fn round_trip_request() {
        let env = Envelope::new(7, ClientRequest::Move { dx: 1, dy: 0 });
        let bytes = encode_line(&env).unwrap();
        let decoded: Envelope<ClientRequest> = decode_line(&bytes[..bytes.len() - 1]).unwrap();
        assert_eq!(decoded, env);
    }

    #[test]
    fn malformed_json_is_rejected() {
        let err = decode_line::<ClientRequest>(br#"{"v":1,"id":1,"body":{"Move":{"dx":1}}}"#)
            .unwrap_err();
        assert!(matches!(err, WireError::Malformed(_)));
    }

    #[test]
    fn v1_golden_hello_remains_compatible() {
        let golden = br#"{"v":1,"id":42,"body":{"Hello":{"player":"alice","resume_cursor":7}}}"#;
        let decoded = decode_line::<ClientRequest>(golden).unwrap();
        assert_eq!(decoded.id, 42);
        assert_eq!(decoded.body, ClientRequest::Hello { player: "alice".into(), resume_cursor: 7 });
    }
}
