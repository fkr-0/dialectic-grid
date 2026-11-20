#![cfg(target_os = "linux")]

use std::fs;
use std::io::Write;
use std::net::Shutdown;
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use dialectic_grid::federation::snapshot::{
    ChunkDisposition, RealmId, SnapshotAssembler, SnapshotImage, SnapshotReceiver,
};
use dialectic_grid::federation::transport::unix::{
    AuthenticatedUnixEndpoint, AuthenticatedUnixListener, UnixPeerCredentials, UnixTransportError,
    MAX_UNIX_FRAME_PAYLOAD_BYTES, UNIX_FRAME_HEADER_BYTES, UNIX_FRAME_MAGIC, UNIX_FRAME_VERSION,
};
use dialectic_grid::federation::transport::{
    AuthenticatedLoopbackAuthority, RealmCapability, TransportError,
};
use dialectic_grid::federation::{
    JournalError, NodeIdentity, ReceiveDisposition, ReplicaState, SemanticEvent, SemanticJournal,
};
use dialectic_grid::world::{Coord, EditOperation, MaterialId};

const REALM: RealmId = RealmId(0x000D_1A1E_501C);
const OTHER_REALM: RealmId = RealmId(0x000D_1A1E_501D);
const SOURCE: NodeIdentity = NodeIdentity::new(0xA11CE, 1);
const PEER_TWO: NodeIdentity = NodeIdentity::new(0xB0B, 2);
const PEER_THREE: NodeIdentity = NodeIdentity::new(0xCA2, 3);
const IO_TIMEOUT: Duration = Duration::from_secs(2);

static SOCKET_SEQUENCE: AtomicU64 = AtomicU64::new(1);

fn socket_path(label: &str) -> PathBuf {
    let sequence = SOCKET_SEQUENCE.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join("dialectic-grid-federation-unix-tests");
    fs::create_dir_all(&dir).unwrap();
    dir.join(format!("{label}-{}-{sequence}.sock", std::process::id()))
}

#[test]
fn partial_header_disconnect_is_truncated_and_receiver_is_unchanged() {
    let credentials = UnixPeerCredentials::current_process().unwrap();
    let mut authority = AuthenticatedLoopbackAuthority::new(REALM, [SOURCE, PEER_TWO]).unwrap();
    let path = socket_path("partial-header");
    let mut listener = authority
        .bind_unix(&path, PEER_TWO, SOURCE, credentials, IO_TIMEOUT)
        .unwrap();
    let (mut raw, mut endpoint) = raw_server(&mut authority, &mut listener);
    let mut target = receiver(REALM, PEER_TWO);
    let before = target.receiver().state.clone();
    raw.write_all(&UNIX_FRAME_MAGIC[..2]).unwrap();
    raw.shutdown(Shutdown::Write).unwrap();
    assert!(matches!(
        endpoint.receive_event(&mut target),
        Err(UnixTransportError::TruncatedFrame)
    ));
    assert_eq!(target.receiver().state, before);
    assert_eq!(endpoint.counters().frames_received, 0);
}

#[test]
fn trickled_header_cannot_extend_total_frame_deadline() {
    let credentials = UnixPeerCredentials::current_process().unwrap();
    let mut authority = AuthenticatedLoopbackAuthority::new(REALM, [SOURCE, PEER_TWO]).unwrap();
    let path = socket_path("slow-header");
    let timeout = Duration::from_millis(150);
    let mut listener = authority
        .bind_unix(&path, PEER_TWO, SOURCE, credentials, timeout)
        .unwrap();
    let mut raw = UnixStream::connect(listener.path()).unwrap();
    let mut endpoint = listener.accept().unwrap();
    let mut target = receiver(REALM, PEER_TWO);
    let before = target.receiver().state.clone();
    let writer = std::thread::spawn(move || {
        for byte in UNIX_FRAME_MAGIC {
            if raw.write_all(&[byte]).is_err() {
                break;
            }
            std::thread::sleep(Duration::from_millis(90));
        }
    });
    let started = Instant::now();
    assert!(matches!(
        endpoint.receive_event(&mut target),
        Err(UnixTransportError::Timeout)
    ));
    assert!(started.elapsed() < Duration::from_millis(330));
    assert_eq!(target.receiver().state, before);
    assert_eq!(endpoint.counters().frames_received, 0);
    writer.join().unwrap();
}

fn receiver(realm: RealmId, local: NodeIdentity) -> SnapshotReceiver {
    SnapshotReceiver::new(realm, local, ReplicaState::starter(), [SOURCE]).unwrap()
}

fn source(capacity: usize) -> (SnapshotReceiver, SemanticJournal) {
    (
        receiver(REALM, SOURCE),
        SemanticJournal::new(SOURCE, capacity).unwrap(),
    )
}

fn publish_world(source: &mut SnapshotReceiver, journal: &mut SemanticJournal, x: i32) -> Vec<u8> {
    let mut candidate = source.receiver().state.world.clone();
    let event = candidate
        .apply_edit(
            "builder-7",
            EditOperation::Set {
                coord: Coord::new(x, 6),
                material: MaterialId::Brick,
            },
            &[],
        )
        .unwrap();
    let packet = journal.publish(SemanticEvent::World(event)).unwrap();
    assert!(matches!(
        source.receive(&packet).unwrap(),
        ReceiveDisposition::Applied { events: 1 }
    ));
    packet
}

fn unix_pair(
    authority: &mut AuthenticatedLoopbackAuthority,
    label: &str,
    server: NodeIdentity,
    client: NodeIdentity,
) -> (
    AuthenticatedUnixListener,
    AuthenticatedUnixEndpoint,
    AuthenticatedUnixEndpoint,
) {
    let path = socket_path(label);
    let credentials = UnixPeerCredentials::current_process().unwrap();
    let mut listener = authority
        .bind_unix(&path, server, client, credentials, IO_TIMEOUT)
        .unwrap();
    let client_endpoint = authority
        .connect_unix(&path, client, server, credentials, IO_TIMEOUT)
        .unwrap();
    let server_endpoint = listener.accept().unwrap();
    (listener, client_endpoint, server_endpoint)
}

fn deliver_snapshot(
    sender: &mut AuthenticatedUnixEndpoint,
    receiver_endpoint: &mut AuthenticatedUnixEndpoint,
    target: &mut SnapshotReceiver,
    snapshot: &SnapshotImage,
) {
    let chunks = snapshot.chunks().unwrap();
    let mut assembler = SnapshotAssembler::default();
    for (index, chunk) in chunks.iter().enumerate() {
        sender.send_snapshot_chunk(chunk).unwrap();
        let disposition = receiver_endpoint
            .receive_snapshot_chunk(&mut assembler)
            .unwrap();
        if index + 1 == chunks.len() {
            assert_eq!(disposition, ChunkDisposition::Complete);
        }
    }
    target
        .install(assembler.finish().unwrap(), receiver_endpoint.binding())
        .unwrap();
}

#[test]
fn real_unix_three_peer_delta_history_gap_snapshot_and_reconnect_converge() {
    let credentials = UnixPeerCredentials::current_process().unwrap();
    let (mut source, mut journal) = source(2);
    let mut peer_two = receiver(REALM, PEER_TWO);
    let mut peer_three = receiver(REALM, PEER_THREE);
    let mut authority =
        AuthenticatedLoopbackAuthority::new(REALM, [SOURCE, PEER_TWO, PEER_THREE]).unwrap();

    let (mut listener_two, mut source_two, mut two_source) =
        unix_pair(&mut authority, "three-peer-two", PEER_TWO, SOURCE);
    let (_listener_three, mut source_three, mut three_source) =
        unix_pair(&mut authority, "three-peer-three", PEER_THREE, SOURCE);

    let first = publish_world(&mut source, &mut journal, 3);
    source_two.send_event(&first).unwrap();
    source_three.send_event(&first).unwrap();
    assert_eq!(
        two_source.receive_event(&mut peer_two).unwrap(),
        ReceiveDisposition::Applied { events: 1 }
    );
    assert_eq!(
        three_source.receive_event(&mut peer_three).unwrap(),
        ReceiveDisposition::Applied { events: 1 }
    );

    for x in 4..=7 {
        publish_world(&mut source, &mut journal, x);
    }
    let cursor = peer_two.receiver().cursor(SOURCE).unwrap();
    assert_eq!(cursor.next_sequence, 2);
    assert!(matches!(
        journal.replay_from(cursor),
        Err(JournalError::HistoryGap {
            cursor: 2,
            oldest: 4,
        })
    ));

    let snapshot_two = source
        .capture_snapshot(peer_two.snapshot_request(SOURCE).unwrap(), &journal)
        .unwrap();
    let snapshot_three = source
        .capture_snapshot(peer_three.snapshot_request(SOURCE).unwrap(), &journal)
        .unwrap();
    assert_eq!(
        snapshot_two.encode().unwrap(),
        snapshot_three.encode().unwrap()
    );

    let pre_reconnect = source_two.counters();
    drop(source_two);
    drop(two_source);
    let listener_path = listener_two.path().to_path_buf();
    source_two = authority
        .connect_unix(&listener_path, SOURCE, PEER_TWO, credentials, IO_TIMEOUT)
        .unwrap();
    two_source = listener_two.accept().unwrap();
    assert_eq!(source_two.peer_credentials(), credentials);
    assert_eq!(two_source.peer_credentials(), credentials);

    deliver_snapshot(
        &mut source_two,
        &mut two_source,
        &mut peer_two,
        &snapshot_two,
    );
    deliver_snapshot(
        &mut source_three,
        &mut three_source,
        &mut peer_three,
        &snapshot_three,
    );
    assert_eq!(peer_two.receiver().state, source.receiver().state);
    assert_eq!(peer_three.receiver().state, source.receiver().state);
    assert_eq!(peer_two.receiver().cursor(SOURCE).unwrap().next_sequence, 6);

    let post_snapshot = publish_world(&mut source, &mut journal, 8);
    source_two.send_event(&post_snapshot).unwrap();
    source_three.send_event(&post_snapshot).unwrap();
    two_source.receive_event(&mut peer_two).unwrap();
    three_source.receive_event(&mut peer_three).unwrap();
    assert_eq!(peer_two.receiver().state, source.receiver().state);
    assert_eq!(peer_three.receiver().state, source.receiver().state);

    let counters = source_two.counters();
    let receiver_counters = two_source.counters();
    assert!(pre_reconnect.semantic_event_bytes_sent > 0);
    assert_eq!(
        pre_reconnect.bytes_sent,
        pre_reconnect.semantic_event_bytes_sent + UNIX_FRAME_HEADER_BYTES as u64
    );
    assert!(counters.snapshot_chunk_bytes_sent > 0);
    assert_eq!(
        counters.semantic_event_bytes_sent,
        post_snapshot.len() as u64
    );
    let payload_bytes = counters
        .snapshot_chunk_bytes_sent
        .saturating_add(counters.semantic_event_bytes_sent);
    let expected_wire_bytes = payload_bytes.saturating_add(
        counters
            .frames_sent
            .saturating_mul(UNIX_FRAME_HEADER_BYTES as u64),
    );
    assert_eq!(counters.bytes_sent, expected_wire_bytes);
    assert_eq!(receiver_counters.frames_received, counters.frames_sent);
    assert_eq!(receiver_counters.bytes_received, counters.bytes_sent);
    assert_eq!(counters.rendered_frame_bytes_sent, 0);
    println!(
        "real-unix snapshot={} post-delta={} wire={} rendered-frame={}",
        counters.snapshot_chunk_bytes_sent,
        counters.semantic_event_bytes_sent,
        counters.bytes_sent,
        counters.rendered_frame_bytes_sent
    );
}

#[test]
fn os_peer_policy_and_payload_binding_reject_wrong_peer_node_and_realm() {
    let credentials = UnixPeerCredentials::current_process().unwrap();
    let mut authority = AuthenticatedLoopbackAuthority::new(REALM, [SOURCE, PEER_TWO]).unwrap();

    let bad_path = socket_path("wrong-os-peer");
    let mut wrong_credentials = credentials;
    wrong_credentials.pid = wrong_credentials.pid.saturating_add(1);
    let mut bad_listener = authority
        .bind_unix(&bad_path, PEER_TWO, SOURCE, wrong_credentials, IO_TIMEOUT)
        .unwrap();
    let raw = UnixStream::connect(&bad_path).unwrap();
    assert!(matches!(
        bad_listener.accept(),
        Err(UnixTransportError::PeerCredentialsMismatch { expected, actual })
            if expected == wrong_credentials && actual == credentials
    ));
    drop(raw);

    let (_listener, mut sender, mut receiver_endpoint) =
        unix_pair(&mut authority, "wrong-identity", PEER_TWO, SOURCE);
    let (mut local_source, mut journal) = source(16);
    let valid = publish_world(&mut local_source, &mut journal, 3);

    let mut rogue_event = dialectic_grid::federation::EventEnvelope::decode(&valid)
        .unwrap()
        .event;
    if let SemanticEvent::World(event) = &mut rogue_event {
        event.event_id.node = 99;
    }
    let mut wrong_node_journal =
        SemanticJournal::new(NodeIdentity::new(SOURCE.peer.0, 99), 4).unwrap();
    let wrong_node = wrong_node_journal.publish(rogue_event).unwrap();
    assert!(matches!(
        sender.send_event(&wrong_node),
        Err(UnixTransportError::AuthenticatedOriginMismatch { authenticated, claimed })
            if authenticated == SOURCE && claimed.node == 99
    ));

    let mut wrong_peer_event = dialectic_grid::federation::EventEnvelope::decode(&valid)
        .unwrap()
        .event;
    if let SemanticEvent::World(event) = &mut wrong_peer_event {
        event.event_id.node = SOURCE.node;
    }
    let wrong_peer_identity = NodeIdentity::new(0xDEAD, SOURCE.node);
    let mut wrong_peer_journal = SemanticJournal::new(wrong_peer_identity, 4).unwrap();
    let wrong_peer = wrong_peer_journal.publish(wrong_peer_event).unwrap();
    assert!(matches!(
        sender.send_event(&wrong_peer),
        Err(UnixTransportError::AuthenticatedOriginMismatch { authenticated, claimed })
            if authenticated == SOURCE && claimed.peer == wrong_peer_identity.peer
    ));

    // Bypass the typed sender to prove the receiver independently binds a correctly
    // OS-authenticated process to the configured node rather than trusting DGF1 origin fields.
    let raw_path = socket_path("forged-authenticated-origin");
    let mut raw_listener = authority
        .bind_unix(&raw_path, PEER_TWO, SOURCE, credentials, IO_TIMEOUT)
        .unwrap();
    let mut raw = UnixStream::connect(&raw_path).unwrap();
    let mut raw_receiver = raw_listener.accept().unwrap();
    raw.write_all(&frame_header(
        UNIX_FRAME_MAGIC,
        UNIX_FRAME_VERSION,
        1,
        wrong_node.len(),
    ))
    .unwrap();
    raw.write_all(&wrong_node).unwrap();
    let before_forged = receiver(REALM, PEER_TWO).receiver().state.clone();
    let mut forged_target = receiver(REALM, PEER_TWO);
    assert!(matches!(
        raw_receiver.receive_event(&mut forged_target),
        Err(UnixTransportError::AuthenticatedOriginMismatch { authenticated, claimed })
            if authenticated == SOURCE && claimed.node == 99
    ));
    assert_eq!(forged_target.receiver().state, before_forged);

    let mut wrong_realm_receiver = receiver(OTHER_REALM, PEER_TWO);
    let before = wrong_realm_receiver.receiver().state.clone();
    sender.send_event(&valid).unwrap();
    assert!(matches!(
        receiver_endpoint.receive_event(&mut wrong_realm_receiver),
        Err(UnixTransportError::ReceiverBindingMismatch)
    ));
    assert_eq!(wrong_realm_receiver.receiver().state, before);
}

#[test]
fn live_capability_revocation_discards_inflight_frames_before_semantic_mutation() {
    let mut authority =
        AuthenticatedLoopbackAuthority::new_restricted(REALM, [SOURCE, PEER_TWO]).unwrap();
    authority
        .grant_capability(SOURCE, RealmCapability::World)
        .unwrap();
    let (_listener, mut sender, mut receiver_endpoint) =
        unix_pair(&mut authority, "cap-revoke", PEER_TWO, SOURCE);
    let mut target = receiver(REALM, PEER_TWO);
    let (mut local_source, mut journal) = source(16);

    let first = publish_world(&mut local_source, &mut journal, 3);
    sender.send_event(&first).unwrap();
    let before = target.receiver().state.clone();
    authority
        .revoke_capability(SOURCE, RealmCapability::World)
        .unwrap();
    assert!(matches!(
        receiver_endpoint.receive_event(&mut target),
        Err(UnixTransportError::Authorization(
            TransportError::CapabilityDenied {
                node: SOURCE,
                capability: RealmCapability::World,
            }
        ))
    ));
    assert_eq!(target.receiver().state, before);
    assert_eq!(receiver_endpoint.counters().frames_received, 1);
    assert_eq!(
        receiver_endpoint.counters().bytes_received,
        first.len() as u64 + UNIX_FRAME_HEADER_BYTES as u64
    );

    let second = publish_world(&mut local_source, &mut journal, 4);
    assert!(matches!(
        sender.send_event(&second),
        Err(UnixTransportError::Authorization(
            TransportError::CapabilityDenied {
                node: SOURCE,
                capability: RealmCapability::World,
            }
        ))
    ));

    authority
        .grant_capability(SOURCE, RealmCapability::World)
        .unwrap();
    sender.send_event(&first).unwrap();
    assert_eq!(
        receiver_endpoint.receive_event(&mut target).unwrap(),
        ReceiveDisposition::Applied { events: 1 }
    );
    sender.send_event(&second).unwrap();
    assert_eq!(
        receiver_endpoint.receive_event(&mut target).unwrap(),
        ReceiveDisposition::Applied { events: 1 }
    );
    assert_eq!(target.receiver().state, local_source.receiver().state);
}

#[test]
fn snapshot_capability_revocation_discards_inflight_chunk_before_assembler_mutation() {
    let (mut local_source, mut journal) = source(16);
    publish_world(&mut local_source, &mut journal, 3);
    let target = receiver(REALM, PEER_TWO);
    let snapshot = local_source
        .capture_snapshot(target.snapshot_request(SOURCE).unwrap(), &journal)
        .unwrap();
    let first_chunk = snapshot.chunks().unwrap().remove(0);

    let mut authority =
        AuthenticatedLoopbackAuthority::new_restricted(REALM, [SOURCE, PEER_TWO]).unwrap();
    authority
        .grant_capability(SOURCE, RealmCapability::Snapshot)
        .unwrap();
    let (_listener, mut sender, mut receiver_endpoint) =
        unix_pair(&mut authority, "snapshot-cap-revoke", PEER_TWO, SOURCE);
    sender.send_snapshot_chunk(&first_chunk).unwrap();
    authority
        .revoke_capability(SOURCE, RealmCapability::Snapshot)
        .unwrap();
    let mut assembler = SnapshotAssembler::default();
    assert!(matches!(
        receiver_endpoint.receive_snapshot_chunk(&mut assembler),
        Err(UnixTransportError::Authorization(
            TransportError::CapabilityDenied {
                node: SOURCE,
                capability: RealmCapability::Snapshot,
            }
        ))
    ));
    assert!(!assembler.is_complete());
    assert!(assembler.missing_chunks().is_empty());
}

fn raw_server(
    authority: &mut AuthenticatedLoopbackAuthority,
    listener: &mut AuthenticatedUnixListener,
) -> (UnixStream, AuthenticatedUnixEndpoint) {
    let raw = UnixStream::connect(listener.path()).unwrap();
    raw.set_write_timeout(Some(IO_TIMEOUT)).unwrap();
    let endpoint = listener.accept().unwrap();
    assert_eq!(
        endpoint.peer_credentials(),
        UnixPeerCredentials::current_process().unwrap()
    );
    let _ = authority;
    (raw, endpoint)
}

fn frame_header(magic: [u8; 4], version: u8, kind: u8, payload_len: usize) -> [u8; 10] {
    let mut header = [0_u8; UNIX_FRAME_HEADER_BYTES];
    header[..4].copy_from_slice(&magic);
    header[4] = version;
    header[5] = kind;
    header[6..10].copy_from_slice(&(payload_len as u32).to_le_bytes());
    header
}

#[test]
fn malformed_truncated_and_oversized_frames_fail_without_partial_semantic_mutation() {
    let credentials = UnixPeerCredentials::current_process().unwrap();
    let mut authority = AuthenticatedLoopbackAuthority::new(REALM, [SOURCE, PEER_TWO]).unwrap();
    let path = socket_path("malformed");
    let mut listener = authority
        .bind_unix(&path, PEER_TWO, SOURCE, credentials, IO_TIMEOUT)
        .unwrap();
    let mut target = receiver(REALM, PEER_TWO);
    let baseline = target.receiver().state.clone();

    let (mut raw, mut endpoint) = raw_server(&mut authority, &mut listener);
    raw.write_all(&frame_header(*b"NOPE", UNIX_FRAME_VERSION, 1, 1))
        .unwrap();
    assert!(matches!(
        endpoint.receive_event(&mut target),
        Err(UnixTransportError::BadFrameMagic)
    ));
    assert_eq!(target.receiver().state, baseline);
    drop(raw);
    drop(endpoint);

    let (mut raw, mut endpoint) = raw_server(&mut authority, &mut listener);
    raw.write_all(&frame_header(
        UNIX_FRAME_MAGIC,
        UNIX_FRAME_VERSION,
        1,
        MAX_UNIX_FRAME_PAYLOAD_BYTES + 1,
    ))
    .unwrap();
    assert!(matches!(
        endpoint.receive_event(&mut target),
        Err(UnixTransportError::OversizedFrame { size, limit })
            if size == MAX_UNIX_FRAME_PAYLOAD_BYTES + 1 && limit == MAX_UNIX_FRAME_PAYLOAD_BYTES
    ));
    assert_eq!(target.receiver().state, baseline);
    drop(raw);
    drop(endpoint);

    let (mut raw, mut endpoint) = raw_server(&mut authority, &mut listener);
    raw.write_all(&frame_header(UNIX_FRAME_MAGIC, UNIX_FRAME_VERSION, 1, 8))
        .unwrap();
    raw.write_all(&[1, 2]).unwrap();
    raw.shutdown(Shutdown::Write).unwrap();
    assert!(matches!(
        endpoint.receive_event(&mut target),
        Err(UnixTransportError::TruncatedFrame)
    ));
    assert_eq!(target.receiver().state, baseline);

    drop(raw);
    drop(endpoint);
    let listener_path = listener.path().to_path_buf();
    assert!(listener_path.exists());
    drop(listener);
    assert!(!listener_path.exists());

    let rebound = authority
        .bind_unix(&listener_path, PEER_TWO, SOURCE, credentials, IO_TIMEOUT)
        .unwrap();
    drop(rebound);
    assert!(!listener_path.exists());
}
