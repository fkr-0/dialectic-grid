use std::ffi::c_void;
use std::fmt;
use std::fs;
use std::io::{self, Read, Write};
use std::net::Shutdown;
use std::os::fd::AsRawFd;
use std::os::linux::fs::MetadataExt;
use std::os::unix::fs::{FileTypeExt, PermissionsExt};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};

use super::{
    required_capability, AuthenticatedLoopbackAuthority, AuthenticatedPeerBinding, RealmCapability,
    SharedCapabilities, TransportCounters, TransportError,
};
use crate::federation::snapshot::{
    ChunkDisposition, RealmId, SnapshotAssembler, SnapshotChunk, SnapshotError, SnapshotReceiver,
};
use crate::federation::{
    EventEnvelope, NodeIdentity, ProtocolError, ReceiveDisposition, ReceiveError,
};

pub const UNIX_FRAME_MAGIC: [u8; 4] = *b"DGT1";
pub const UNIX_FRAME_VERSION: u8 = 1;
pub const UNIX_FRAME_HEADER_BYTES: usize = 10;
pub const MAX_UNIX_FRAME_PAYLOAD_BYTES: usize = 4096;
pub const MAX_UNIX_IO_TIMEOUT: Duration = Duration::from_secs(30);

const SOL_SOCKET: i32 = 1;
const SO_PEERCRED: i32 = 17;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct LinuxUCred {
    pid: i32,
    uid: u32,
    gid: u32,
}

#[derive(Clone, Debug)]
struct EndpointPolicy {
    realm: RealmId,
    local: NodeIdentity,
    remote: NodeIdentity,
    expected_remote_credentials: UnixPeerCredentials,
    capabilities: SharedCapabilities,
    timeout: Duration,
    channel_id: u64,
}

unsafe extern "C" {
    fn getsockopt(
        socket: i32,
        level: i32,
        option_name: i32,
        option_value: *mut c_void,
        option_len: *mut u32,
    ) -> i32;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UnixPeerCredentials {
    pub pid: i32,
    pub uid: u32,
    pub gid: u32,
}

impl UnixPeerCredentials {
    pub fn current_process() -> Result<Self, UnixTransportError> {
        let (first, _second) = UnixStream::pair().map_err(UnixTransportError::Io)?;
        peer_credentials(&first)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum UnixFrameKind {
    Event = 1,
    SnapshotChunk = 2,
}

impl UnixFrameKind {
    fn decode(value: u8) -> Result<Self, UnixTransportError> {
        match value {
            1 => Ok(Self::Event),
            2 => Ok(Self::SnapshotChunk),
            other => Err(UnixTransportError::UnknownFrameKind(other)),
        }
    }
}

#[derive(Debug)]
pub struct AuthenticatedUnixListener {
    listener: UnixListener,
    path: PathBuf,
    path_dev: u64,
    path_ino: u64,
    realm: RealmId,
    local: NodeIdentity,
    remote: NodeIdentity,
    expected_remote_credentials: UnixPeerCredentials,
    capabilities: SharedCapabilities,
    timeout: Duration,
    channel_id: u64,
}

impl AuthenticatedUnixListener {
    pub fn accept(&mut self) -> Result<AuthenticatedUnixEndpoint, UnixTransportError> {
        let deadline = Instant::now()
            .checked_add(self.timeout)
            .ok_or(UnixTransportError::InvalidTimeout(self.timeout))?;
        loop {
            match self.listener.accept() {
                Ok((stream, _address)) => {
                    return authenticated_endpoint(
                        stream,
                        EndpointPolicy {
                            realm: self.realm,
                            local: self.local,
                            remote: self.remote,
                            expected_remote_credentials: self.expected_remote_credentials,
                            capabilities: self.capabilities.clone(),
                            timeout: self.timeout,
                            channel_id: self.channel_id,
                        },
                    );
                }
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                    if Instant::now() >= deadline {
                        return Err(UnixTransportError::Timeout);
                    }
                    thread::sleep(Duration::from_millis(1));
                }
                Err(error) => return Err(UnixTransportError::Io(error)),
            }
        }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for AuthenticatedUnixListener {
    fn drop(&mut self) {
        let Ok(metadata) = fs::symlink_metadata(&self.path) else {
            return;
        };
        if metadata.file_type().is_socket()
            && metadata.st_dev() == self.path_dev
            && metadata.st_ino() == self.path_ino
        {
            let _ = fs::remove_file(&self.path);
        }
    }
}

#[derive(Debug)]
pub struct AuthenticatedUnixEndpoint {
    stream: UnixStream,
    timeout: Duration,
    binding: AuthenticatedPeerBinding,
    peer_credentials: UnixPeerCredentials,
    capabilities: SharedCapabilities,
    counters: TransportCounters,
}

impl AuthenticatedUnixEndpoint {
    pub const fn binding(&self) -> &AuthenticatedPeerBinding {
        &self.binding
    }

    pub const fn peer_credentials(&self) -> UnixPeerCredentials {
        self.peer_credentials
    }

    pub const fn counters(&self) -> TransportCounters {
        self.counters
    }

    pub fn send_event(&mut self, bytes: &[u8]) -> Result<(), UnixTransportError> {
        let envelope = EventEnvelope::decode(bytes).map_err(UnixTransportError::Protocol)?;
        if envelope.event_id.origin != self.binding.local {
            return Err(UnixTransportError::AuthenticatedOriginMismatch {
                authenticated: self.binding.local,
                claimed: envelope.event_id.origin,
            });
        }
        ensure_capability(
            &self.capabilities,
            self.binding.local,
            required_capability(&envelope.event),
        )?;
        self.write_frame(UnixFrameKind::Event, bytes)?;
        self.counters.semantic_event_bytes_sent = self
            .counters
            .semantic_event_bytes_sent
            .saturating_add(bytes.len() as u64);
        Ok(())
    }

    pub fn send_snapshot_chunk(&mut self, chunk: &SnapshotChunk) -> Result<(), UnixTransportError> {
        if chunk.realm != self.binding.realm || chunk.origin != self.binding.local {
            return Err(UnixTransportError::AuthenticatedOriginMismatch {
                authenticated: self.binding.local,
                claimed: chunk.origin,
            });
        }
        ensure_capability(
            &self.capabilities,
            self.binding.local,
            RealmCapability::Snapshot,
        )?;
        let bytes = chunk.encode().map_err(UnixTransportError::Snapshot)?;
        self.write_frame(UnixFrameKind::SnapshotChunk, &bytes)?;
        self.counters.snapshot_chunk_bytes_sent = self
            .counters
            .snapshot_chunk_bytes_sent
            .saturating_add(bytes.len() as u64);
        Ok(())
    }

    pub fn receive_event(
        &mut self,
        receiver: &mut SnapshotReceiver,
    ) -> Result<ReceiveDisposition, UnixTransportError> {
        let (kind, bytes) = self.read_frame()?;
        self.record_receive(bytes.len());
        if kind != UnixFrameKind::Event {
            return Err(UnixTransportError::WrongFrameKind);
        }
        let envelope = EventEnvelope::decode(&bytes).map_err(UnixTransportError::Protocol)?;
        if envelope.event_id.origin != self.binding.remote {
            return Err(UnixTransportError::AuthenticatedOriginMismatch {
                authenticated: self.binding.remote,
                claimed: envelope.event_id.origin,
            });
        }
        ensure_capability(
            &self.capabilities,
            self.binding.remote,
            required_capability(&envelope.event),
        )?;
        if receiver.realm() != self.binding.realm || receiver.local_identity() != self.binding.local
        {
            return Err(UnixTransportError::ReceiverBindingMismatch);
        }
        receiver
            .receive(&bytes)
            .map_err(UnixTransportError::Receive)
    }

    pub fn receive_snapshot_chunk(
        &mut self,
        assembler: &mut SnapshotAssembler,
    ) -> Result<ChunkDisposition, UnixTransportError> {
        let (kind, bytes) = self.read_frame()?;
        self.record_receive(bytes.len());
        if kind != UnixFrameKind::SnapshotChunk {
            return Err(UnixTransportError::WrongFrameKind);
        }
        let chunk = SnapshotChunk::decode(&bytes).map_err(UnixTransportError::Snapshot)?;
        if chunk.realm != self.binding.realm || chunk.origin != self.binding.remote {
            return Err(UnixTransportError::AuthenticatedOriginMismatch {
                authenticated: self.binding.remote,
                claimed: chunk.origin,
            });
        }
        ensure_capability(
            &self.capabilities,
            self.binding.remote,
            RealmCapability::Snapshot,
        )?;
        assembler.push(chunk).map_err(UnixTransportError::Snapshot)
    }

    fn write_frame(
        &mut self,
        kind: UnixFrameKind,
        payload: &[u8],
    ) -> Result<(), UnixTransportError> {
        if payload.is_empty() || payload.len() > MAX_UNIX_FRAME_PAYLOAD_BYTES {
            return Err(UnixTransportError::OversizedFrame {
                size: payload.len(),
                limit: MAX_UNIX_FRAME_PAYLOAD_BYTES,
            });
        }
        let payload_len =
            u32::try_from(payload.len()).map_err(|_| UnixTransportError::OversizedFrame {
                size: payload.len(),
                limit: MAX_UNIX_FRAME_PAYLOAD_BYTES,
            })?;
        let mut header = [0_u8; UNIX_FRAME_HEADER_BYTES];
        header[..4].copy_from_slice(&UNIX_FRAME_MAGIC);
        header[4] = UNIX_FRAME_VERSION;
        header[5] = kind as u8;
        header[6..10].copy_from_slice(&payload_len.to_le_bytes());
        if let Err(error) =
            write_all(&mut self.stream, &header).and_then(|()| write_all(&mut self.stream, payload))
        {
            let _ = self.stream.shutdown(Shutdown::Both);
            return Err(error);
        }
        self.counters.frames_sent = self.counters.frames_sent.saturating_add(1);
        let wire_bytes = payload.len().saturating_add(UNIX_FRAME_HEADER_BYTES);
        self.counters.bytes_sent = self.counters.bytes_sent.saturating_add(wire_bytes as u64);
        Ok(())
    }

    fn read_frame(&mut self) -> Result<(UnixFrameKind, Vec<u8>), UnixTransportError> {
        let result = self.read_frame_inner();
        if matches!(
            result,
            Err(UnixTransportError::ConnectionClosed
                | UnixTransportError::TruncatedFrame
                | UnixTransportError::BadFrameMagic
                | UnixTransportError::UnsupportedFrameVersion(_)
                | UnixTransportError::UnknownFrameKind(_)
                | UnixTransportError::OversizedFrame { .. }
                | UnixTransportError::Timeout)
        ) {
            let _ = self.stream.shutdown(Shutdown::Both);
        }
        result
    }

    fn read_frame_inner(&mut self) -> Result<(UnixFrameKind, Vec<u8>), UnixTransportError> {
        // A socket read timeout applies to each syscall, not the entire frame. A
        // peer sending one byte just before every timeout must not pin a receiver
        // indefinitely, even though the advertised frame length is bounded.
        let deadline = Instant::now()
            .checked_add(self.timeout)
            .ok_or(UnixTransportError::InvalidTimeout(self.timeout))?;
        let mut header = [0_u8; UNIX_FRAME_HEADER_BYTES];
        read_exact_until(&mut self.stream, &mut header, true, deadline)?;
        if header[..4] != UNIX_FRAME_MAGIC {
            return Err(UnixTransportError::BadFrameMagic);
        }
        if header[4] != UNIX_FRAME_VERSION {
            return Err(UnixTransportError::UnsupportedFrameVersion(header[4]));
        }
        let kind = UnixFrameKind::decode(header[5])?;
        let payload_len = u32::from_le_bytes(header[6..10].try_into().expect("fixed header"));
        let payload_len = payload_len as usize;
        if payload_len == 0 || payload_len > MAX_UNIX_FRAME_PAYLOAD_BYTES {
            return Err(UnixTransportError::OversizedFrame {
                size: payload_len,
                limit: MAX_UNIX_FRAME_PAYLOAD_BYTES,
            });
        }
        let mut payload = vec![0_u8; payload_len];
        read_exact_until(&mut self.stream, &mut payload, false, deadline)?;
        Ok((kind, payload))
    }

    fn record_receive(&mut self, bytes: usize) {
        self.counters.frames_received = self.counters.frames_received.saturating_add(1);
        let wire_bytes = bytes.saturating_add(UNIX_FRAME_HEADER_BYTES);
        self.counters.bytes_received = self
            .counters
            .bytes_received
            .saturating_add(wire_bytes as u64);
    }
}

impl AuthenticatedLoopbackAuthority {
    pub fn bind_unix<P: AsRef<Path>>(
        &mut self,
        path: P,
        local: NodeIdentity,
        remote: NodeIdentity,
        expected_remote_credentials: UnixPeerCredentials,
        timeout: Duration,
    ) -> Result<AuthenticatedUnixListener, UnixTransportError> {
        validate_authority_pair(self, local, remote)?;
        validate_timeout(timeout)?;
        let path = path.as_ref().to_path_buf();
        if fs::symlink_metadata(&path).is_ok() {
            return Err(UnixTransportError::SocketPathExists(path));
        }
        path.parent()
            .ok_or_else(|| UnixTransportError::InvalidSocketPath(path.clone()))?;
        let listener = UnixListener::bind(&path).map_err(UnixTransportError::Io)?;
        let prepared = (|| {
            listener
                .set_nonblocking(true)
                .map_err(UnixTransportError::Io)?;
            fs::set_permissions(&path, fs::Permissions::from_mode(0o600))
                .map_err(UnixTransportError::Io)?;
            let metadata = fs::symlink_metadata(&path).map_err(UnixTransportError::Io)?;
            let channel_id = allocate_channel_id(self)?;
            Ok::<_, UnixTransportError>((metadata, channel_id))
        })();
        let (metadata, channel_id) = match prepared {
            Ok(prepared) => prepared,
            Err(error) => {
                drop(listener);
                let _ = fs::remove_file(&path);
                return Err(error);
            }
        };
        Ok(AuthenticatedUnixListener {
            listener,
            path,
            path_dev: metadata.st_dev(),
            path_ino: metadata.st_ino(),
            realm: self.realm,
            local,
            remote,
            expected_remote_credentials,
            capabilities: self.capabilities.clone(),
            timeout,
            channel_id,
        })
    }

    pub fn connect_unix<P: AsRef<Path>>(
        &mut self,
        path: P,
        local: NodeIdentity,
        remote: NodeIdentity,
        expected_remote_credentials: UnixPeerCredentials,
        timeout: Duration,
    ) -> Result<AuthenticatedUnixEndpoint, UnixTransportError> {
        validate_authority_pair(self, local, remote)?;
        validate_timeout(timeout)?;
        let stream = UnixStream::connect(path).map_err(UnixTransportError::Io)?;
        let channel_id = allocate_channel_id(self)?;
        authenticated_endpoint(
            stream,
            EndpointPolicy {
                realm: self.realm,
                local,
                remote,
                expected_remote_credentials,
                capabilities: self.capabilities.clone(),
                timeout,
                channel_id,
            },
        )
    }
}

fn authenticated_endpoint(
    stream: UnixStream,
    policy: EndpointPolicy,
) -> Result<AuthenticatedUnixEndpoint, UnixTransportError> {
    let actual = peer_credentials(&stream)?;
    if actual != policy.expected_remote_credentials {
        return Err(UnixTransportError::PeerCredentialsMismatch {
            expected: policy.expected_remote_credentials,
            actual,
        });
    }
    stream
        .set_read_timeout(Some(policy.timeout))
        .map_err(UnixTransportError::Io)?;
    stream
        .set_write_timeout(Some(policy.timeout))
        .map_err(UnixTransportError::Io)?;
    Ok(AuthenticatedUnixEndpoint {
        stream,
        timeout: policy.timeout,
        binding: AuthenticatedPeerBinding {
            realm: policy.realm,
            local: policy.local,
            remote: policy.remote,
            channel_id: policy.channel_id,
        },
        peer_credentials: actual,
        capabilities: policy.capabilities,
        counters: TransportCounters::default(),
    })
}

fn validate_authority_pair(
    authority: &AuthenticatedLoopbackAuthority,
    local: NodeIdentity,
    remote: NodeIdentity,
) -> Result<(), UnixTransportError> {
    if local == remote {
        return Err(UnixTransportError::Authorization(
            TransportError::SameEndpoint,
        ));
    }
    for member in [local, remote] {
        if !authority.members.contains(&member) {
            return Err(UnixTransportError::Authorization(
                TransportError::UnknownMember(member),
            ));
        }
    }
    Ok(())
}

fn allocate_channel_id(
    authority: &mut AuthenticatedLoopbackAuthority,
) -> Result<u64, UnixTransportError> {
    let channel_id = authority.next_channel_id;
    authority.next_channel_id = authority.next_channel_id.saturating_add(1);
    if authority.next_channel_id == 0 {
        return Err(UnixTransportError::Authorization(
            TransportError::ChannelIdExhausted,
        ));
    }
    Ok(channel_id)
}

fn validate_timeout(timeout: Duration) -> Result<(), UnixTransportError> {
    if timeout.is_zero() || timeout > MAX_UNIX_IO_TIMEOUT {
        return Err(UnixTransportError::InvalidTimeout(timeout));
    }
    Ok(())
}

fn ensure_capability(
    capabilities: &SharedCapabilities,
    node: NodeIdentity,
    capability: RealmCapability,
) -> Result<(), UnixTransportError> {
    let current = capabilities
        .borrow()
        .capabilities(node)
        .map_err(UnixTransportError::Authorization)?;
    if !current.allows(capability) {
        return Err(UnixTransportError::Authorization(
            TransportError::CapabilityDenied { node, capability },
        ));
    }
    Ok(())
}

fn peer_credentials(stream: &UnixStream) -> Result<UnixPeerCredentials, UnixTransportError> {
    let mut credentials = LinuxUCred::default();
    let mut length =
        u32::try_from(std::mem::size_of::<LinuxUCred>()).expect("Linux ucred size fits socklen_t");
    // SAFETY: `stream` owns a valid AF_UNIX file descriptor. `credentials` points to writable
    // storage exactly `length` bytes long, and Linux SO_PEERCRED writes a `struct ucred` into it.
    let result = unsafe {
        getsockopt(
            stream.as_raw_fd(),
            SOL_SOCKET,
            SO_PEERCRED,
            std::ptr::addr_of_mut!(credentials).cast::<c_void>(),
            &mut length,
        )
    };
    if result != 0 {
        return Err(UnixTransportError::Io(io::Error::last_os_error()));
    }
    if length as usize != std::mem::size_of::<LinuxUCred>() {
        return Err(UnixTransportError::PeerCredentialsUnavailable);
    }
    Ok(UnixPeerCredentials {
        pid: credentials.pid,
        uid: credentials.uid,
        gid: credentials.gid,
    })
}

fn write_all(stream: &mut UnixStream, bytes: &[u8]) -> Result<(), UnixTransportError> {
    stream.write_all(bytes).map_err(|error| match error.kind() {
        io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock => UnixTransportError::Timeout,
        _ => UnixTransportError::Io(error),
    })
}

fn read_exact_until(
    stream: &mut UnixStream,
    bytes: &mut [u8],
    header: bool,
    deadline: Instant,
) -> Result<(), UnixTransportError> {
    let mut offset = 0;
    while offset < bytes.len() {
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return Err(UnixTransportError::Timeout);
        }
        stream
            .set_read_timeout(Some(remaining))
            .map_err(UnixTransportError::Io)?;
        match stream.read(&mut bytes[offset..]) {
            Ok(0) if header && offset == 0 => return Err(UnixTransportError::ConnectionClosed),
            Ok(0) => return Err(UnixTransportError::TruncatedFrame),
            Ok(count) => offset += count,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error)
                if matches!(
                    error.kind(),
                    io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock
                ) =>
            {
                return Err(UnixTransportError::Timeout);
            }
            Err(error) => return Err(UnixTransportError::Io(error)),
        }
    }
    Ok(())
}

#[derive(Debug)]
pub enum UnixTransportError {
    Io(io::Error),
    InvalidTimeout(Duration),
    InvalidSocketPath(PathBuf),
    SocketPathExists(PathBuf),
    PeerCredentialsUnavailable,
    PeerCredentialsMismatch {
        expected: UnixPeerCredentials,
        actual: UnixPeerCredentials,
    },
    Timeout,
    ConnectionClosed,
    TruncatedFrame,
    BadFrameMagic,
    UnsupportedFrameVersion(u8),
    UnknownFrameKind(u8),
    OversizedFrame {
        size: usize,
        limit: usize,
    },
    WrongFrameKind,
    AuthenticatedOriginMismatch {
        authenticated: NodeIdentity,
        claimed: NodeIdentity,
    },
    ReceiverBindingMismatch,
    Authorization(TransportError),
    Protocol(ProtocolError),
    Snapshot(SnapshotError),
    Receive(ReceiveError),
}

impl fmt::Display for UnixTransportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(f, "unix transport I/O failed: {error}"),
            Self::InvalidTimeout(timeout) => write!(
                f,
                "unix transport timeout {timeout:?} is outside (0, {MAX_UNIX_IO_TIMEOUT:?}]"
            ),
            Self::InvalidSocketPath(path) => {
                write!(f, "unix transport socket path has no parent: {}", path.display())
            }
            Self::SocketPathExists(path) => write!(
                f,
                "unix transport refuses to replace existing socket path {}",
                path.display()
            ),
            Self::PeerCredentialsUnavailable => {
                write!(f, "Linux SO_PEERCRED returned an unexpected credential size")
            }
            Self::PeerCredentialsMismatch { expected, actual } => write!(
                f,
                "OS-authenticated peer credentials {actual:?} do not match configured identity policy {expected:?}"
            ),
            Self::Timeout => write!(f, "unix transport operation timed out"),
            Self::ConnectionClosed => write!(f, "unix transport peer closed the connection"),
            Self::TruncatedFrame => write!(f, "unix transport frame ended before its declared length"),
            Self::BadFrameMagic => write!(f, "invalid unix transport frame magic"),
            Self::UnsupportedFrameVersion(version) => {
                write!(f, "unsupported unix transport frame version {version}")
            }
            Self::UnknownFrameKind(kind) => write!(f, "unknown unix transport frame kind {kind}"),
            Self::OversizedFrame { size, limit } => write!(
                f,
                "unix transport frame payload is {size} bytes; limit is {limit}"
            ),
            Self::WrongFrameKind => write!(f, "unix transport frame kind does not match receive operation"),
            Self::AuthenticatedOriginMismatch { authenticated, claimed } => write!(
                f,
                "OS-authenticated node {authenticated:?} does not match payload origin {claimed:?}"
            ),
            Self::ReceiverBindingMismatch => write!(
                f,
                "receiver realm/node does not match OS-authenticated unix binding"
            ),
            Self::Authorization(error) => write!(f, "realm authorization rejected unix frame: {error}"),
            Self::Protocol(error) => write!(f, "event payload rejected: {error}"),
            Self::Snapshot(error) => write!(f, "snapshot payload rejected: {error}"),
            Self::Receive(error) => write!(f, "replica receive failed: {error}"),
        }
    }
}

impl std::error::Error for UnixTransportError {}
