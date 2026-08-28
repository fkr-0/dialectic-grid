use dialectic_grid::command::parse;
use dialectic_grid::federation::{
    DeterministicLink, EventEnvelope, LinkAction, NodeIdentity, ProtocolError, ReceiveDisposition,
    ReplicaReceiver, ReplicaState, SemanticEvent, SemanticJournal,
};
use dialectic_grid::interaction::{entity_definition, SemanticEntityId};
use dialectic_grid::mastery::{SYNTH_CONTEXTUAL_TRUST, SYNTH_VERIFIABLE_PUBLICATION};
use dialectic_grid::{Game, KnowledgeDomain, MasteryGraph, QuestId};

const SOURCE: NodeIdentity = NodeIdentity::new(0xD1A1EC7, 1);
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

fn publish_path(
    game: &Game,
    journal: &mut SemanticJournal,
    source: &mut ReplicaReceiver,
) -> Vec<Vec<u8>> {
    let mut packets = Vec::new();
    for event in &game.learning_events {
        let packet = journal
            .publish(SemanticEvent::Learning {
                subject: game.player.id.clone(),
                event: event.clone(),
            })
            .unwrap();
        assert!(matches!(
            source.receive(&packet).unwrap(),
            ReceiveDisposition::Applied { .. }
        ));
        packets.push(packet);
    }
    for event in &game.interaction_events {
        let packet = journal
            .publish(SemanticEvent::Interaction {
                subject: game.player.id.clone(),
                event: event.clone(),
            })
            .unwrap();
        assert!(matches!(
            source.receive(&packet).unwrap(),
            ReceiveDisposition::Applied { .. }
        ));
        packets.push(packet);
    }
    packets
}

fn assert_replica_matches_game(receiver: &ReplicaReceiver, game: &Game) {
    let learner = receiver.state.learning.get(&game.player.id).unwrap();
    let graph = MasteryGraph::canonical().unwrap();
    assert_eq!(learner.cursor, game.learning_events.len() as u64);
    assert_eq!(
        learner.mastery,
        game.player
            .knowledge
            .mastery_basis_points(KnowledgeDomain::PublicKeyCrypto)
    );
    assert_eq!(learner.mastery_graph, game.mastery);
    assert_eq!(learner.interactions, game.interactions);
    assert_eq!(learner.interaction_cursor(), 3);
    assert_eq!(
        learner.trust_marks,
        u64::from(game.player.resources.trust_marks)
    );
    assert!(learner
        .mastery_graph
        .node_mastered(&graph, SYNTH_VERIFIABLE_PUBLICATION));
    assert!(learner
        .mastery_graph
        .node_mastered(&graph, SYNTH_CONTEXTUAL_TRUST));
}

#[test]
fn dgf1_cross_domain_learning_and_entity_semantics_converge_without_frame_authority() {
    let game = complete_semantic_path();
    let mut journal = SemanticJournal::new(SOURCE, 32).unwrap();
    let mut source = ReplicaReceiver::new(ReplicaState::starter(), [SOURCE]);
    let packets = publish_path(&game, &mut journal, &mut source);
    assert_eq!(packets.len(), 7);

    let mut target = ReplicaReceiver::new(ReplicaState::starter(), [SOURCE]);
    let mut link = DeterministicLink::default();
    for packet in &packets {
        assert!(packet.len() < RAW_CELL_FRAME_FLOOR);
        for delivered in link.send(packet.clone(), LinkAction::Deliver) {
            target.receive(&delivered).unwrap();
        }
    }
    assert_eq!(target.state, source.state);
    assert_replica_matches_game(&target, &game);
    assert_eq!(link.counters().rendered_frame_bytes_sent, 0);

    let sizes = packets.iter().map(Vec::len).collect::<Vec<_>>();
    println!(
        "cross-domain DGF1 packet-bytes={sizes:?} total={} frame-floor={} rendered-frame-bytes={}",
        sizes.iter().sum::<usize>(),
        RAW_CELL_FRAME_FLOOR,
        link.counters().rendered_frame_bytes_sent
    );
}

#[test]
fn interaction_reorder_duplicate_loss_then_cursor_reconnect_converges() {
    let game = complete_semantic_path();
    let mut journal = SemanticJournal::new(SOURCE, 32).unwrap();
    let mut source = ReplicaReceiver::new(ReplicaState::starter(), [SOURCE]);
    let packets = publish_path(&game, &mut journal, &mut source);
    let mut target = ReplicaReceiver::new(ReplicaState::starter(), [SOURCE]);
    for packet in &packets[..4] {
        assert_eq!(
            target.receive(packet).unwrap(),
            ReceiveDisposition::Applied { events: 1 }
        );
    }

    // Exercise reorder, duplicate, and loss specifically on the three interaction packets.
    let mut link = DeterministicLink::default();
    assert!(link.send(packets[4].clone(), LinkAction::Hold).is_empty());
    let duplicated = link.send(packets[5].clone(), LinkAction::Duplicate);
    assert_eq!(duplicated.len(), 2);
    assert_eq!(
        target.receive(&duplicated[0]).unwrap(),
        ReceiveDisposition::Buffered { waiting_for: 5 }
    );
    assert_eq!(
        target.receive(&duplicated[1]).unwrap(),
        ReceiveDisposition::Duplicate
    );
    assert!(link.send(packets[6].clone(), LinkAction::Drop).is_empty());

    let held = link.release_held();
    assert_eq!(held.len(), 1);
    assert_eq!(
        target.receive(&held[0]).unwrap(),
        ReceiveDisposition::Applied { events: 2 }
    );
    let cursor = target.cursor(SOURCE).unwrap();
    assert_eq!(cursor.next_sequence, 7);
    for packet in journal.replay_from(cursor).unwrap() {
        target.receive(&packet).unwrap();
    }
    assert_eq!(target.state, source.state);
    assert_replica_matches_game(&target, &game);
    assert!(target.counters().duplicates >= 1);
    assert_eq!(link.counters().duplicate_deliveries, 1);
    assert_eq!(link.counters().messages_dropped, 1);
}

fn fnv1a32_parts(first: &[u8], second: &[u8]) -> u32 {
    let mut hash = 0x811c9dc5_u32;
    for byte in first.iter().chain(second) {
        hash ^= u32::from(*byte);
        hash = hash.wrapping_mul(0x01000193);
    }
    hash
}

fn refresh_checksum(packet: &mut [u8]) {
    let checksum = fnv1a32_parts(&packet[..32], &packet[36..]);
    packet[32..36].copy_from_slice(&checksum.to_le_bytes());
}

#[test]
fn malformed_unknown_and_oversize_interaction_wire_values_fail_closed() {
    let game = complete_semantic_path();
    let mut journal = SemanticJournal::new(SOURCE, 32).unwrap();
    let mut source = ReplicaReceiver::new(ReplicaState::starter(), [SOURCE]);
    let packets = publish_path(&game, &mut journal, &mut source);
    let valid = packets[4].clone(); // keeper authorization interaction

    let subject_len = game.player.id.len();
    let entity_offset = 36 + 1 + subject_len + 8;
    let actor_len = game.player.id.len();
    let prior_state_offset = entity_offset + 1 + 1 + actor_len + 8;
    let synthesis_offset = prior_state_offset + 2;

    for (offset, value, field) in [
        (entity_offset, 0xFE_u8, "semantic entity"),
        (prior_state_offset, 0xFE_u8, "semantic entity state"),
    ] {
        let mut malformed = valid.clone();
        malformed[offset] = value;
        refresh_checksum(&mut malformed);
        assert!(matches!(
            EventEnvelope::decode(&malformed),
            Err(ProtocolError::InvalidTag { field: got, .. }) if got == field
        ));
    }

    let mut unknown_node = valid.clone();
    unknown_node[synthesis_offset..synthesis_offset + 2].copy_from_slice(&999_u16.to_le_bytes());
    refresh_checksum(&mut unknown_node);
    assert!(matches!(
        EventEnvelope::decode(&unknown_node),
        Err(ProtocolError::InvalidTag {
            field: "mastery node",
            ..
        })
    ));

    let mut too_long = game.interaction_events[0].clone();
    too_long.actor = "x".repeat(65);
    assert!(matches!(
        EventEnvelope::new(
            dialectic_grid::federation::TransportEventId {
                origin: SOURCE,
                sequence: 99,
            },
            SemanticEvent::Interaction {
                subject: game.player.id.clone(),
                event: too_long,
            },
        ),
        Err(ProtocolError::StringTooLong {
            field: "interaction actor",
            ..
        })
    ));

    let mut target = ReplicaReceiver::new(ReplicaState::starter(), [SOURCE]);
    let before = target.state.clone();
    assert!(target.receive(&unknown_node).is_err());
    assert_eq!(target.state, before);
}
