use std::cell::RefCell;
use std::collections::{BTreeSet, VecDeque};
use std::fmt;
use std::rc::Rc;

use super::snapshot::{
    ChunkDisposition, RealmId, SnapshotAssembler, SnapshotChunk, SnapshotError, SnapshotReceiver,
};
use super::{EventEnvelope, NodeIdentity, ProtocolError, ReceiveDisposition, ReceiveError};

pub const MAX_LOOPBACK_QUEUE_FRAMES: usize = 128;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AuthenticatedPeerBinding {
    realm: RealmId,
    local: NodeIdentity,
    remote: NodeIdentity,
    channel_id: u64,
}

impl AuthenticatedPeerBinding {
    pub const fn realm(&self) -> RealmId {
        self.realm
    }

    pub const fn local(&self) -> NodeIdentity {
        self.local
    }

    pub const fn remote(&self) -> NodeIdentity {
        self.remote
    }

    pub const fn channel_id(&self) -> u64 {
        self.channel_id
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TransportCounters {
    pub frames_sent: u64,
    pub bytes_sent: u64,
    pub frames_received: u64,
    pub bytes_received: u64,
    pub semantic_event_bytes_sent: u64,
    pub snapshot_chunk_bytes_sent: u64,
    pub rendered_frame_bytes_sent: u64,
}

#[derive(Clone, Debug)]
enum LoopbackFrame {
    Event {
        sender: NodeIdentity,
        realm: RealmId,
        bytes: Vec<u8>,
    },
    SnapshotChunk {
        sender: NodeIdentity,
        realm: RealmId,
        bytes: Vec<u8>,
    },
}

impl LoopbackFrame {
    fn len(&self) -> usize {
        match self {
            Self::Event { bytes, .. } | Self::SnapshotChunk { bytes, .. } => bytes.len(),
        }
    }
}

type Queue = Rc<RefCell<VecDeque<LoopbackFrame>>>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AuthenticatedLoopbackAuthority {
    realm: RealmId,
    members: BTreeSet<NodeIdentity>,
    next_channel_id: u64,
}

impl AuthenticatedLoopbackAuthority {
    pub fn new<I>(realm: RealmId, members: I) -> Result<Self, TransportError>
    where
        I: IntoIterator<Item = NodeIdentity>,
    {
        let members: BTreeSet<_> = members.into_iter().collect();
        if members.len() < 2 {
            return Err(TransportError::NotEnoughMembers);
        }
        Ok(Self {
            realm,
            members,
            next_channel_id: 1,
        })
    }

    pub const fn realm(&self) -> RealmId {
        self.realm
    }

    pub fn connect(
        &mut self,
        first: NodeIdentity,
        second: NodeIdentity,
        queue_capacity: usize,
    ) -> Result<(AuthenticatedLoopbackEndpoint, AuthenticatedLoopbackEndpoint), TransportError>
    {
        if first == second {
            return Err(TransportError::SameEndpoint);
        }
        for member in [first, second] {
            if !self.members.contains(&member) {
                return Err(TransportError::UnknownMember(member));
            }
        }
        if !(1..=MAX_LOOPBACK_QUEUE_FRAMES).contains(&queue_capacity) {
            return Err(TransportError::InvalidQueueCapacity(queue_capacity));
        }

        let first_to_second = Rc::new(RefCell::new(VecDeque::new()));
        let second_to_first = Rc::new(RefCell::new(VecDeque::new()));
        let channel_id = self.next_channel_id;
        self.next_channel_id = self.next_channel_id.saturating_add(1);
        if self.next_channel_id == 0 {
            return Err(TransportError::ChannelIdExhausted);
        }

        let first_endpoint = AuthenticatedLoopbackEndpoint {
            binding: AuthenticatedPeerBinding {
                realm: self.realm,
                local: first,
                remote: second,
                channel_id,
            },
            inbound: second_to_first.clone(),
            outbound: first_to_second.clone(),
            queue_capacity,
            counters: TransportCounters::default(),
        };
        let second_endpoint = AuthenticatedLoopbackEndpoint {
            binding: AuthenticatedPeerBinding {
                realm: self.realm,
                local: second,
                remote: first,
                channel_id,
            },
            inbound: first_to_second,
            outbound: second_to_first,
            queue_capacity,
            counters: TransportCounters::default(),
        };
        Ok((first_endpoint, second_endpoint))
    }
}

#[derive(Clone, Debug)]
pub struct AuthenticatedLoopbackEndpoint {
    binding: AuthenticatedPeerBinding,
    inbound: Queue,
    outbound: Queue,
    queue_capacity: usize,
    counters: TransportCounters,
}

impl AuthenticatedLoopbackEndpoint {
    pub const fn binding(&self) -> &AuthenticatedPeerBinding {
        &self.binding
    }

    pub const fn counters(&self) -> TransportCounters {
        self.counters
    }

    pub fn pending_inbound(&self) -> usize {
        self.inbound.borrow().len()
    }

    pub fn send_event(&mut self, bytes: Vec<u8>) -> Result<(), TransportError> {
        let envelope = EventEnvelope::decode(&bytes).map_err(TransportError::Protocol)?;
        if envelope.event_id.origin != self.binding.local {
            return Err(TransportError::AuthenticatedOriginMismatch {
                authenticated: self.binding.local,
                claimed: envelope.event_id.origin,
            });
        }
        self.enqueue(
            LoopbackFrame::Event {
                sender: self.binding.local,
                realm: self.binding.realm,
                bytes,
            },
            FrameKind::Event,
        )
    }

    pub fn send_snapshot_chunk(&mut self, chunk: SnapshotChunk) -> Result<(), TransportError> {
        if chunk.realm != self.binding.realm || chunk.origin != self.binding.local {
            return Err(TransportError::AuthenticatedOriginMismatch {
                authenticated: self.binding.local,
                claimed: chunk.origin,
            });
        }
        let bytes = chunk.encode().map_err(TransportError::Snapshot)?;
        self.enqueue(
            LoopbackFrame::SnapshotChunk {
                sender: self.binding.local,
                realm: self.binding.realm,
                bytes,
            },
            FrameKind::Snapshot,
        )
    }

    pub fn receive_event(
        &mut self,
        receiver: &mut SnapshotReceiver,
    ) -> Result<ReceiveDisposition, TransportError> {
        let frame = self.pop_frame()?;
        let LoopbackFrame::Event {
            sender,
            realm,
            bytes,
        } = frame
        else {
            return Err(TransportError::WrongFrameKind);
        };
        self.validate_frame_identity(sender, realm)?;
        let envelope = EventEnvelope::decode(&bytes).map_err(TransportError::Protocol)?;
        if envelope.event_id.origin != sender {
            return Err(TransportError::AuthenticatedOriginMismatch {
                authenticated: sender,
                claimed: envelope.event_id.origin,
            });
        }
        if receiver.realm() != realm || receiver.local_identity() != self.binding.local {
            return Err(TransportError::ReceiverBindingMismatch);
        }
        self.record_receive(bytes.len());
        receiver.receive(&bytes).map_err(TransportError::Receive)
    }

    pub fn receive_snapshot_chunk(
        &mut self,
        assembler: &mut SnapshotAssembler,
    ) -> Result<ChunkDisposition, TransportError> {
        let frame = self.pop_frame()?;
        let LoopbackFrame::SnapshotChunk {
            sender,
            realm,
            bytes,
        } = frame
        else {
            return Err(TransportError::WrongFrameKind);
        };
        self.validate_frame_identity(sender, realm)?;
        let chunk = SnapshotChunk::decode(&bytes).map_err(TransportError::Snapshot)?;
        if chunk.realm != realm || chunk.origin != sender {
            return Err(TransportError::AuthenticatedOriginMismatch {
                authenticated: sender,
                claimed: chunk.origin,
            });
        }
        self.record_receive(bytes.len());
        assembler.push(chunk).map_err(TransportError::Snapshot)
    }

    fn enqueue(&mut self, frame: LoopbackFrame, kind: FrameKind) -> Result<(), TransportError> {
        let mut queue = self.outbound.borrow_mut();
        if queue.len() >= self.queue_capacity {
            return Err(TransportError::QueueFull(self.queue_capacity));
        }
        let bytes = frame.len();
        queue.push_back(frame);
        drop(queue);
        self.counters.frames_sent = self.counters.frames_sent.saturating_add(1);
        self.counters.bytes_sent = self.counters.bytes_sent.saturating_add(bytes as u64);
        match kind {
            FrameKind::Event => {
                self.counters.semantic_event_bytes_sent = self
                    .counters
                    .semantic_event_bytes_sent
                    .saturating_add(bytes as u64);
            }
            FrameKind::Snapshot => {
                self.counters.snapshot_chunk_bytes_sent = self
                    .counters
                    .snapshot_chunk_bytes_sent
                    .saturating_add(bytes as u64);
            }
        }
        Ok(())
    }

    fn pop_frame(&mut self) -> Result<LoopbackFrame, TransportError> {
        self.inbound
            .borrow_mut()
            .pop_front()
            .ok_or(TransportError::Empty)
    }

    fn validate_frame_identity(
        &self,
        sender: NodeIdentity,
        realm: RealmId,
    ) -> Result<(), TransportError> {
        if sender != self.binding.remote || realm != self.binding.realm {
            return Err(TransportError::ReceiverBindingMismatch);
        }
        Ok(())
    }

    fn record_receive(&mut self, bytes: usize) {
        self.counters.frames_received = self.counters.frames_received.saturating_add(1);
        self.counters.bytes_received = self.counters.bytes_received.saturating_add(bytes as u64);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FrameKind {
    Event,
    Snapshot,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TransportError {
    NotEnoughMembers,
    UnknownMember(NodeIdentity),
    SameEndpoint,
    InvalidQueueCapacity(usize),
    QueueFull(usize),
    ChannelIdExhausted,
    Empty,
    WrongFrameKind,
    AuthenticatedOriginMismatch {
        authenticated: NodeIdentity,
        claimed: NodeIdentity,
    },
    ReceiverBindingMismatch,
    Protocol(ProtocolError),
    Snapshot(SnapshotError),
    Receive(ReceiveError),
}

impl fmt::Display for TransportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotEnoughMembers => {
                write!(f, "authenticated loopback realm needs at least two members")
            }
            Self::UnknownMember(member) => write!(
                f,
                "node {member:?} is not enrolled in this authenticated realm"
            ),
            Self::SameEndpoint => write!(f, "authenticated loopback endpoints must be distinct"),
            Self::InvalidQueueCapacity(capacity) => write!(
                f,
                "loopback queue capacity {capacity} is outside supported bounds"
            ),
            Self::QueueFull(capacity) => write!(
                f,
                "authenticated loopback queue reached capacity {capacity}"
            ),
            Self::ChannelIdExhausted => {
                write!(f, "authenticated loopback channel id space is exhausted")
            }
            Self::Empty => write!(f, "authenticated loopback queue is empty"),
            Self::WrongFrameKind => write!(
                f,
                "authenticated loopback frame kind does not match receiver operation"
            ),
            Self::AuthenticatedOriginMismatch {
                authenticated,
                claimed,
            } => write!(
                f,
                "authenticated node {authenticated:?} does not match payload origin {claimed:?}"
            ),
            Self::ReceiverBindingMismatch => write!(
                f,
                "receiver realm/node does not match authenticated loopback binding"
            ),
            Self::Protocol(error) => write!(f, "event payload rejected: {error}"),
            Self::Snapshot(error) => write!(f, "snapshot payload rejected: {error}"),
            Self::Receive(error) => write!(f, "replica receive failed: {error}"),
        }
    }
}

impl std::error::Error for TransportError {}
