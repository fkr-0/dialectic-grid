use dialectic_grid::federation::snapshot::{
    ChunkDisposition, RealmId, SnapshotAssembler, SnapshotChunk, SnapshotError, SnapshotImage,
    SnapshotReceiver,
};
use dialectic_grid::federation::transport::{AuthenticatedLoopbackAuthority, TransportError};
use dialectic_grid::federation::{
    JournalError, NodeIdentity, ReceiveDisposition, ReconnectCursor, ReplicaState, SemanticEvent,
    SemanticJournal,
};
use dialectic_grid::governance::{RuleChange, VoteChoice, VotingRule};
use dialectic_grid::knowledge::{LearningEvent, QuestId};
use dialectic_grid::world::{Coord, EditOperation, MaterialId};

const REALM: RealmId = RealmId(0x000D_1A1E_C71C);
const SOURCE: NodeIdentity = NodeIdentity::new(0xA11CE, 1);
const PEER_TWO: NodeIdentity = NodeIdentity::new(0xB0B, 2);
const PEER_THREE: NodeIdentity = NodeIdentity::new(0xCA2, 3);

fn source(capacity: usize) -> (SnapshotReceiver, SemanticJournal) {
    (
        SnapshotReceiver::new(REALM, SOURCE, ReplicaState::starter(), [SOURCE]).unwrap(),
        SemanticJournal::new(SOURCE, capacity).unwrap(),
    )
}

fn receiver(local: NodeIdentity) -> SnapshotReceiver {
    SnapshotReceiver::new(REALM, local, ReplicaState::starter(), [SOURCE]).unwrap()
}

fn publish_world(
    source: &mut SnapshotReceiver,
    journal: &mut SemanticJournal,
    x: i32,
    material: MaterialId,
) -> Vec<u8> {
    let mut candidate = source.receiver().state.world.clone();
    let event = candidate
        .apply_edit_authorized(
            "builder-7",
            EditOperation::Set {
                coord: Coord::new(x, 6),
                material,
            },
            &[],
            source.receiver().state.governance.revision(),
        )
        .unwrap();
    let packet = journal.publish(SemanticEvent::World(event)).unwrap();
    assert!(matches!(
        source.receive(&packet).unwrap(),
        ReceiveDisposition::Applied { .. }
    ));
    packet
}

fn publish_learning(
    source: &mut SnapshotReceiver,
    journal: &mut SemanticJournal,
    sequence: u64,
    before: u16,
    after: u16,
) -> Vec<u8> {
    let event = LearningEvent {
        event_sequence: sequence,
        quest: QuestId::RsaWorkshop,
        stage_index: 0,
        score: 85,
        confidence: 80,
        mastery_before: before,
        mastery_after: after,
        xp_delta: 85,
        insight_delta: 4,
        cipher_parts_delta: 1,
        trust_marks_delta: 0,
        reputation_delta: 1,
        advanced: true,
        quest_completed: false,
    };
    let packet = journal
        .publish(SemanticEvent::Learning {
            subject: "local-player".into(),
            event,
        })
        .unwrap();
    source.receive(&packet).unwrap();
    packet
}

fn publish_governance(source: &mut SnapshotReceiver, journal: &mut SemanticJournal) -> Vec<u8> {
    let mut governance = source.receiver().state.governance.clone();
    let mut rules = source.receiver().state.world.rules;
    let proposal = governance
        .propose(
            "local-player",
            RuleChange::MaxEditCells(32),
            VotingRule::default_local(),
        )
        .unwrap();
    governance
        .vote(proposal, "local-player", VoteChoice::Yes)
        .unwrap();
    let event = governance.resolve(proposal, &mut rules).unwrap();
    let packet = journal.publish(SemanticEvent::Governance(event)).unwrap();
    source.receive(&packet).unwrap();
    packet
}

fn seed_semantic_state(
    source: &mut SnapshotReceiver,
    journal: &mut SemanticJournal,
) -> Vec<Vec<u8>> {
    vec![
        publish_world(source, journal, 3, MaterialId::Brick),
        publish_learning(source, journal, 1, 0, 2_000),
        publish_governance(source, journal),
    ]
}

fn capture_for(
    target: &SnapshotReceiver,
    source: &SnapshotReceiver,
    journal: &SemanticJournal,
) -> SnapshotImage {
    source
        .capture_snapshot(target.snapshot_request(SOURCE).unwrap(), journal)
        .unwrap()
}

fn deliver_snapshot(
    source_endpoint: &mut dialectic_grid::federation::transport::AuthenticatedLoopbackEndpoint,
    target_endpoint: &mut dialectic_grid::federation::transport::AuthenticatedLoopbackEndpoint,
    target: &mut SnapshotReceiver,
    snapshot: &SnapshotImage,
) {
    let mut assembler = SnapshotAssembler::default();
    let chunks = snapshot.chunks().unwrap();
    for (index, chunk) in chunks.into_iter().enumerate() {
        source_endpoint.send_snapshot_chunk(chunk).unwrap();
        let disposition = target_endpoint
            .receive_snapshot_chunk(&mut assembler)
            .unwrap();
        if index + 1 == snapshot.chunks().unwrap().len() {
            assert_eq!(disposition, ChunkDisposition::Complete);
        }
    }
    let assembled = assembler.finish().unwrap();
    target
        .install(assembled, target_endpoint.binding())
        .unwrap();
}

#[test]
fn two_and_three_peer_cold_snapshot_then_delta_replay_are_deterministic() {
    let (mut source, mut journal) = source(32);
    seed_semantic_state(&mut source, &mut journal);
    let mut peer_two = receiver(PEER_TWO);
    let mut peer_three = receiver(PEER_THREE);

    let snapshot_two = capture_for(&peer_two, &source, &journal);
    let snapshot_three = capture_for(&peer_three, &source, &journal);
    assert_eq!(
        snapshot_two.encode().unwrap(),
        snapshot_three.encode().unwrap()
    );
    assert_eq!(
        snapshot_two.identity().unwrap(),
        snapshot_three.identity().unwrap()
    );

    let mut authority =
        AuthenticatedLoopbackAuthority::new(REALM, [SOURCE, PEER_TWO, PEER_THREE]).unwrap();
    let (mut source_two, mut two_source) = authority.connect(SOURCE, PEER_TWO, 32).unwrap();
    let (mut source_three, mut three_source) = authority.connect(SOURCE, PEER_THREE, 32).unwrap();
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
    assert_eq!(peer_two.receiver().cursor(SOURCE).unwrap().next_sequence, 4);

    let post_snapshot = publish_world(&mut source, &mut journal, 4, MaterialId::Brick);
    source_two.send_event(post_snapshot.clone()).unwrap();
    source_three.send_event(post_snapshot).unwrap();
    assert_eq!(
        two_source.receive_event(&mut peer_two).unwrap(),
        ReceiveDisposition::Applied { events: 1 }
    );
    assert_eq!(
        three_source.receive_event(&mut peer_three).unwrap(),
        ReceiveDisposition::Applied { events: 1 }
    );
    assert_eq!(peer_two.receiver().state, source.receiver().state);
    assert_eq!(peer_three.receiver().state, source.receiver().state);

    let counters = source_two.counters();
    assert!(counters.snapshot_chunk_bytes_sent > 0);
    assert!(counters.semantic_event_bytes_sent > 0);
    assert_eq!(counters.rendered_frame_bytes_sent, 0);
    println!(
        "cold snapshot transport bytes={} snapshot={} post-delta={} rendered-frame={}",
        counters.bytes_sent,
        counters.snapshot_chunk_bytes_sent,
        counters.semantic_event_bytes_sent,
        counters.rendered_frame_bytes_sent
    );
}

#[test]
fn stale_history_gap_recovers_by_trusted_snapshot_and_continues_semantic_delta_stream() {
    let (mut source, mut journal) = source(2);
    let packets: Vec<_> = (3..=7)
        .map(|x| publish_world(&mut source, &mut journal, x, MaterialId::Brick))
        .collect();
    let mut target = receiver(PEER_TWO);
    target.receive(&packets[0]).unwrap();
    let cursor = target.receiver().cursor(SOURCE).unwrap();
    assert_eq!(cursor.next_sequence, 2);
    assert_eq!(
        journal.replay_from(cursor),
        Err(JournalError::HistoryGap {
            cursor: 2,
            oldest: 4,
        })
    );

    let snapshot = capture_for(&target, &source, &journal);
    assert_eq!(snapshot.base_cursor, 2);
    assert_eq!(snapshot.next_sequence, 6);

    let mut authority = AuthenticatedLoopbackAuthority::new(REALM, [SOURCE, PEER_TWO]).unwrap();
    let (mut source_endpoint, mut target_endpoint) =
        authority.connect(SOURCE, PEER_TWO, 32).unwrap();
    deliver_snapshot(
        &mut source_endpoint,
        &mut target_endpoint,
        &mut target,
        &snapshot,
    );
    assert_eq!(target.receiver().state, source.receiver().state);
    assert_eq!(target.receiver().cursor(SOURCE).unwrap().next_sequence, 6);

    let next = publish_world(&mut source, &mut journal, 8, MaterialId::Brick);
    source_endpoint.send_event(next).unwrap();
    target_endpoint.receive_event(&mut target).unwrap();
    assert_eq!(target.receiver().state, source.receiver().state);
    assert_eq!(target.receiver().cursor(SOURCE).unwrap().next_sequence, 7);
}

#[test]
fn snapshot_chunks_survive_reorder_duplicate_loss_and_authenticated_reconnect() {
    let (mut source, mut journal) = source(16);
    seed_semantic_state(&mut source, &mut journal);
    let mut target = receiver(PEER_TWO);
    let snapshot = capture_for(&target, &source, &journal);
    let chunks = snapshot.chunks().unwrap();
    assert!(
        chunks.len() >= 3,
        "starter snapshot should exercise chunking"
    );

    let mut authority = AuthenticatedLoopbackAuthority::new(REALM, [SOURCE, PEER_TWO]).unwrap();
    let (mut sender, mut receiver_endpoint) = authority.connect(SOURCE, PEER_TWO, 32).unwrap();
    let mut assembler = SnapshotAssembler::default();

    sender.send_snapshot_chunk(chunks[1].clone()).unwrap();
    sender.send_snapshot_chunk(chunks[0].clone()).unwrap();
    sender.send_snapshot_chunk(chunks[1].clone()).unwrap();
    assert_eq!(
        receiver_endpoint
            .receive_snapshot_chunk(&mut assembler)
            .unwrap(),
        ChunkDisposition::Buffered
    );
    assert_eq!(
        receiver_endpoint
            .receive_snapshot_chunk(&mut assembler)
            .unwrap(),
        ChunkDisposition::Buffered
    );
    assert_eq!(
        receiver_endpoint
            .receive_snapshot_chunk(&mut assembler)
            .unwrap(),
        ChunkDisposition::Duplicate
    );

    for chunk in chunks.iter().skip(2).take(chunks.len().saturating_sub(3)) {
        sender.send_snapshot_chunk(chunk.clone()).unwrap();
        receiver_endpoint
            .receive_snapshot_chunk(&mut assembler)
            .unwrap();
    }
    assert!(!assembler.is_complete());
    let missing = assembler.missing_chunks();
    assert_eq!(missing, vec![u16::try_from(chunks.len() - 1).unwrap()]);

    drop(sender);
    drop(receiver_endpoint);
    let (mut reconnected_sender, mut reconnected_receiver) =
        authority.connect(SOURCE, PEER_TWO, 32).unwrap();
    reconnected_sender
        .send_snapshot_chunk(chunks[chunks.len() - 1].clone())
        .unwrap();
    assert_eq!(
        reconnected_receiver
            .receive_snapshot_chunk(&mut assembler)
            .unwrap(),
        ChunkDisposition::Complete
    );
    target
        .install(assembler.finish().unwrap(), reconnected_receiver.binding())
        .unwrap();
    assert_eq!(target.receiver().state, source.receiver().state);
    assert_eq!(target.receiver().cursor(SOURCE).unwrap().next_sequence, 4);
}

#[test]
fn malformed_wrong_origin_and_wrong_lineage_snapshots_never_partially_mutate_state() {
    let (mut source, mut journal) = source(16);
    seed_semantic_state(&mut source, &mut journal);
    let mut target = receiver(PEER_TWO);
    let snapshot = capture_for(&target, &source, &journal);
    let before = target.receiver().state.clone();

    let first = snapshot.chunks().unwrap().remove(0);
    let mut corrupted = first.encode().unwrap();
    *corrupted.last_mut().unwrap() ^= 0x40;
    assert_eq!(
        SnapshotChunk::decode(&corrupted),
        Err(SnapshotError::ChecksumMismatch)
    );
    assert_eq!(target.receiver().state, before);

    let mut authority =
        AuthenticatedLoopbackAuthority::new(REALM, [SOURCE, PEER_TWO, PEER_THREE]).unwrap();
    let (mut source_endpoint, target_endpoint) = authority.connect(SOURCE, PEER_TWO, 32).unwrap();
    let mut wrong_origin = first.clone();
    wrong_origin.origin = PEER_THREE;
    assert!(matches!(
        source_endpoint.send_snapshot_chunk(wrong_origin),
        Err(TransportError::AuthenticatedOriginMismatch { .. })
    ));
    assert_eq!(target.receiver().state, before);

    let mut wrong_lineage = snapshot.clone();
    wrong_lineage.base_lineage_hash ^= 1;
    let wrong_lineage = SnapshotImage::decode(&wrong_lineage.encode().unwrap()).unwrap();
    assert!(matches!(
        target.install(wrong_lineage, target_endpoint.binding()),
        Err(SnapshotError::SnapshotBaseMismatch { .. })
    ));
    assert_eq!(target.receiver().state, before);

    let request = target.snapshot_request(SOURCE).unwrap();
    let valid = source.capture_snapshot(request, &journal).unwrap();
    target
        .receiver_mut()
        .state
        .world
        .apply_edit(
            "local-player",
            EditOperation::Set {
                coord: Coord::new(10, 6),
                material: MaterialId::Brick,
            },
            &[],
        )
        .unwrap();
    let locally_branched = target.receiver().state.clone();
    assert_eq!(
        target.install(valid, target_endpoint.binding()),
        Err(SnapshotError::LocalStateMutation)
    );
    assert_eq!(target.receiver().state, locally_branched);
}

#[test]
fn authenticated_loopback_binds_claimed_origin_and_snapshot_request_lineage() {
    let (mut source, mut journal) = source(8);
    let packet = publish_world(&mut source, &mut journal, 3, MaterialId::Brick);
    let target = receiver(PEER_TWO);
    let request = target.snapshot_request(SOURCE).unwrap();
    assert_eq!(request.cursor, ReconnectCursor::fresh(SOURCE));

    let mut authority = AuthenticatedLoopbackAuthority::new(REALM, [SOURCE, PEER_TWO]).unwrap();
    let (_source_endpoint, mut target_endpoint) = authority.connect(SOURCE, PEER_TWO, 4).unwrap();
    assert!(matches!(
        target_endpoint.send_event(packet),
        Err(TransportError::AuthenticatedOriginMismatch {
            authenticated: PEER_TWO,
            claimed: SOURCE,
        })
    ));

    let mut forged_request = request;
    forged_request.lineage_hash ^= 1;
    assert!(matches!(
        source.capture_snapshot(forged_request, &journal),
        Err(SnapshotError::LineageMismatch { .. })
    ));

    source
        .receiver_mut()
        .state
        .world
        .apply_edit(
            "local-player",
            EditOperation::Set {
                coord: Coord::new(4, 6),
                material: MaterialId::Brick,
            },
            &[],
        )
        .unwrap();
    assert_eq!(
        source.capture_snapshot(request, &journal),
        Err(SnapshotError::LocalStateMutation)
    );
}

#[test]
fn snapshot_capture_binds_source_realm_and_install_revalidates_public_image() {
    let (mut source, mut journal) = source(8);
    publish_world(&mut source, &mut journal, 3, MaterialId::Brick);
    let mut target = receiver(PEER_TWO);
    let request = target.snapshot_request(SOURCE).unwrap();

    let mut foreign_realm_request = request;
    foreign_realm_request.realm = RealmId(REALM.0 ^ 1);
    assert_eq!(
        source.capture_snapshot(foreign_realm_request, &journal),
        Err(SnapshotError::WrongRealm {
            expected: REALM,
            got: foreign_realm_request.realm,
        })
    );

    let snapshot = source.capture_snapshot(request, &journal).unwrap();
    let before = target.receiver().state.clone();
    let mut malformed = snapshot;
    malformed.next_sequence = 0;

    let mut authority = AuthenticatedLoopbackAuthority::new(REALM, [SOURCE, PEER_TWO]).unwrap();
    let (_source_endpoint, target_endpoint) = authority.connect(SOURCE, PEER_TWO, 4).unwrap();
    assert_eq!(
        target.install(malformed, target_endpoint.binding()),
        Err(SnapshotError::Malformed(
            "snapshot identity/revision metadata is inconsistent"
        ))
    );
    assert_eq!(target.receiver().state, before);
    assert_eq!(target.receiver().cursor(SOURCE).unwrap().next_sequence, 1);
}
