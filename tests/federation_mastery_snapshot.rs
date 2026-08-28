use dialectic_grid::command::parse;
use dialectic_grid::federation::snapshot::{
    ChunkDisposition, RealmId, SnapshotAssembler, SnapshotError, SnapshotImage, SnapshotReceiver,
};
use dialectic_grid::federation::transport::AuthenticatedLoopbackAuthority;
use dialectic_grid::federation::{
    NodeIdentity, ReceiveDisposition, ReplicaState, SemanticEvent, SemanticJournal,
};
use dialectic_grid::interaction::{entity_definition, InteractionState, SemanticEntityId};
use dialectic_grid::world::{Coord, EditOperation, MaterialId};
use dialectic_grid::{Game, KnowledgeDomain, MasteryGraph, MasteryState, QuestId};

const REALM: RealmId = RealmId(0x000D_1A1E_C720);
const SOURCE: NodeIdentity = NodeIdentity::new(0xD1A1EC7, 1);
const TARGET: NodeIdentity = NodeIdentity::new(0xB0B, 2);
const RAW_CELL_FRAME_FLOOR: usize = 960;

fn complete_semantic_path() -> Game {
    let mut game = Game::starter();
    game.player.pos = game
        .world
        .landmarks
        .iter()
        .find(|landmark| landmark.domain == KnowledgeDomain::PublicKeyCrypto)
        .unwrap()
        .coord;
    for command in [
        "quest synthesis",
        "answer signature fingerprint key distribution trust confidence=90",
        "answer authenticate identity exchange encryption confidence=90",
        "answer ephemeral session forward secrecy long-term confidence=90",
        "answer asymmetric symmetric bulk authenticated trust key distribution confidence=90",
    ] {
        game.execute(parse(command).unwrap());
    }
    assert!(game
        .player
        .crypto_quests
        .progress(QuestId::PublicKeySynthesis)
        .completed());
    game.player.pos = entity_definition(SemanticEntityId::SwitchboardKeeper).coord;
    game.execute(parse("use keeper.switchboard").unwrap());
    game.player.pos = entity_definition(SemanticEntityId::ProvenanceRelay).coord;
    game.execute(parse("use console.provenance-relay").unwrap());
    game.execute(parse("use console.provenance-relay").unwrap());
    game
}

fn source_with_path() -> (Game, SnapshotReceiver, SemanticJournal) {
    let game = complete_semantic_path();
    let mut source =
        SnapshotReceiver::new(REALM, SOURCE, ReplicaState::starter(), [SOURCE]).unwrap();
    let mut journal = SemanticJournal::new(SOURCE, 32).unwrap();
    for event in &game.learning_events {
        let packet = journal
            .publish(SemanticEvent::Learning {
                subject: game.player.id.clone(),
                event: event.clone(),
            })
            .unwrap();
        source.receive(&packet).unwrap();
    }
    for event in &game.interaction_events {
        let packet = journal
            .publish(SemanticEvent::Interaction {
                subject: game.player.id.clone(),
                event: event.clone(),
            })
            .unwrap();
        source.receive(&packet).unwrap();
    }
    (game, source, journal)
}

fn fresh_target() -> SnapshotReceiver {
    SnapshotReceiver::new(REALM, TARGET, ReplicaState::starter(), [SOURCE]).unwrap()
}

#[test]
fn dgs1_dgc1_cold_snapshot_carries_mastery_entities_then_post_delta_converges() {
    let (game, mut source, mut journal) = source_with_path();
    let mut target = fresh_target();
    let request = target.snapshot_request(SOURCE).unwrap();
    let snapshot = source.capture_snapshot(request, &journal).unwrap();
    let snapshot_bytes = snapshot.encode().unwrap().len();
    assert!(snapshot_bytes > RAW_CELL_FRAME_FLOOR);

    let mut authority = AuthenticatedLoopbackAuthority::new(REALM, [SOURCE, TARGET]).unwrap();
    let (mut source_endpoint, mut target_endpoint) = authority.connect(SOURCE, TARGET, 32).unwrap();
    let chunks = snapshot.chunks().unwrap();
    let mut assembler = SnapshotAssembler::default();
    for (index, chunk) in chunks.iter().cloned().enumerate() {
        source_endpoint.send_snapshot_chunk(chunk).unwrap();
        let disposition = target_endpoint
            .receive_snapshot_chunk(&mut assembler)
            .unwrap();
        if index + 1 == chunks.len() {
            assert_eq!(disposition, ChunkDisposition::Complete);
        }
    }
    target
        .install(assembler.finish().unwrap(), target_endpoint.binding())
        .unwrap();
    assert_eq!(target.receiver().state, source.receiver().state);
    let learner = target
        .receiver()
        .state
        .learning
        .get(&game.player.id)
        .unwrap();
    assert_eq!(learner.mastery_graph, game.mastery);
    assert_eq!(learner.interactions, game.interactions);
    assert_eq!(learner.interaction_cursor(), 3);
    assert_eq!(learner.trust_marks, 0);
    assert_eq!(target.receiver().cursor(SOURCE).unwrap().next_sequence, 8);

    let mut candidate = source.receiver().state.world.clone();
    let world_event = candidate
        .apply_edit(
            "builder-7",
            EditOperation::Set {
                coord: Coord::new(3, 6),
                material: MaterialId::Brick,
            },
            &[],
        )
        .unwrap();
    let post_delta = journal.publish(SemanticEvent::World(world_event)).unwrap();
    source.receive(&post_delta).unwrap();
    assert!(post_delta.len() < RAW_CELL_FRAME_FLOOR);
    source_endpoint.send_event(post_delta).unwrap();
    assert_eq!(
        target_endpoint.receive_event(&mut target).unwrap(),
        ReceiveDisposition::Applied { events: 1 }
    );
    assert_eq!(target.receiver().state, source.receiver().state);
    assert_eq!(target.receiver().cursor(SOURCE).unwrap().next_sequence, 9);

    let counters = source_endpoint.counters();
    assert_eq!(counters.rendered_frame_bytes_sent, 0);
    println!(
        "cross-domain cold-snapshot bytes={} chunks={} chunk-wire-bytes={} post-delta={} frame-floor={} rendered-frame-bytes={}",
        snapshot_bytes,
        chunks.len(),
        counters.snapshot_chunk_bytes_sent,
        counters.semantic_event_bytes_sent,
        RAW_CELL_FRAME_FLOOR,
        counters.rendered_frame_bytes_sent
    );
}

#[test]
fn projected_state_is_authoritative_when_interaction_audit_is_only_a_retained_suffix() {
    let (game, source, journal) = source_with_path();
    let mut target = fresh_target();
    let mut snapshot = source
        .capture_snapshot(target.snapshot_request(SOURCE).unwrap(), &journal)
        .unwrap();
    let learner = snapshot.state.learning.get_mut(&game.player.id).unwrap();
    assert_eq!(learner.interaction_cursor(), 3);
    assert_eq!(learner.interaction_events.len(), 3);
    learner.interaction_events.pop_front();
    assert_eq!(
        learner.interaction_events.front().unwrap().event_sequence,
        2
    );

    let encoded = snapshot.encode().unwrap();
    let decoded = SnapshotImage::decode(&encoded).unwrap();
    let decoded_learner = decoded.state.learning.get(&game.player.id).unwrap();
    assert_eq!(decoded_learner.interaction_cursor(), 3);
    assert_eq!(decoded_learner.interaction_events.len(), 2);
    assert_eq!(decoded_learner.interaction_events[0].event_sequence, 2);
    assert_eq!(decoded_learner.interaction_events[1].event_sequence, 3);

    let mut authority = AuthenticatedLoopbackAuthority::new(REALM, [SOURCE, TARGET]).unwrap();
    let (_source_endpoint, target_endpoint) = authority.connect(SOURCE, TARGET, 32).unwrap();
    target.install(decoded, target_endpoint.binding()).unwrap();
    let installed = target
        .receiver()
        .state
        .learning
        .get(&game.player.id)
        .unwrap();
    assert_eq!(installed.mastery_graph, game.mastery);
    assert_eq!(installed.interactions, game.interactions);
    assert_eq!(installed.interaction_cursor(), 3);
    assert_eq!(installed.trust_marks, 0);
    assert_eq!(installed.interaction_events.len(), 2);
}

#[test]
fn malformed_projected_mastery_entity_and_actor_snapshot_state_rejects_atomically() {
    let (game, source, journal) = source_with_path();
    let mut target = fresh_target();
    let snapshot = source
        .capture_snapshot(target.snapshot_request(SOURCE).unwrap(), &journal)
        .unwrap();
    let mut authority = AuthenticatedLoopbackAuthority::new(REALM, [SOURCE, TARGET]).unwrap();
    let (_source_endpoint, target_endpoint) = authority.connect(SOURCE, TARGET, 32).unwrap();
    let before = target.receiver().state.clone();
    let graph = MasteryGraph::canonical().unwrap();

    let mut bad_mastery = snapshot.clone();
    bad_mastery
        .state
        .learning
        .get_mut(&game.player.id)
        .unwrap()
        .mastery_graph = MasteryState::empty_for(&graph);
    assert!(matches!(
        target.install(bad_mastery, target_endpoint.binding()),
        Err(SnapshotError::Malformed(_))
    ));
    assert_eq!(target.receiver().state, before);

    let mut bad_entity = snapshot.clone();
    bad_entity
        .state
        .learning
        .get_mut(&game.player.id)
        .unwrap()
        .interactions = InteractionState::starter();
    assert!(matches!(
        target.install(bad_entity, target_endpoint.binding()),
        Err(SnapshotError::Malformed(_))
    ));
    assert_eq!(target.receiver().state, before);

    let mut oversize_actor = snapshot;
    oversize_actor
        .state
        .learning
        .get_mut(&game.player.id)
        .unwrap()
        .interaction_events[0]
        .actor = "x".repeat(65);
    assert!(matches!(
        target.install(oversize_actor, target_endpoint.binding()),
        Err(SnapshotError::Protocol(_)) | Err(SnapshotError::Malformed(_))
    ));
    assert_eq!(target.receiver().state, before);
}
