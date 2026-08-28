use dialectic_grid::federation::snapshot::{RealmId, SnapshotImage, SnapshotReceiver};
use dialectic_grid::federation::{
    EventEnvelope, NodeIdentity, ReceiveDisposition, ReconnectCursor, ReplicaReceiver,
    ReplicaState, SemanticEvent, SemanticJournal, MAX_ENVELOPE_BYTES, MAX_HISTORY_EVENTS,
    MAX_SUBJECT_BYTES,
};
use dialectic_grid::{LearningEvent, QuestId, INSTITUTIONAL_REASONED_AUTHORITY};

const SOURCE: NodeIdentity = NodeIdentity::new(0xD1A1EC7, 1);
const TARGET: NodeIdentity = NodeIdentity::new(0xB0B, 2);
const REALM: RealmId = RealmId(0x000D_1A1E_C725);
const PHASE5_CANONICAL_LEARNING_EVENTS: usize = 17;
const _: () = assert!(PHASE5_CANONICAL_LEARNING_EVENTS < MAX_HISTORY_EVENTS);

fn institutional_learning(sequence: u64, stage_index: u8) -> LearningEvent {
    LearningEvent {
        event_sequence: sequence,
        quest: QuestId::InstitutionalReasoning,
        stage_index,
        score: 0,
        confidence: 50,
        mastery_before: 0,
        mastery_after: 0,
        xp_delta: 0,
        insight_delta: 0,
        cipher_parts_delta: 0,
        trust_marks_delta: 0,
        reputation_delta: 0,
        advanced: false,
        quest_completed: false,
    }
}

#[test]
fn institutional_learning_tag_round_trips_below_dgf1_max_envelope() {
    let subject = "i".repeat(MAX_SUBJECT_BYTES);
    let mut journal = SemanticJournal::new(SOURCE, MAX_HISTORY_EVENTS).unwrap();
    let packet = journal
        .publish(SemanticEvent::Learning {
            subject: subject.clone(),
            event: institutional_learning(1, 3),
        })
        .unwrap();

    assert!(packet.len() < MAX_ENVELOPE_BYTES);
    let envelope = EventEnvelope::decode(&packet).unwrap();
    assert_eq!(
        envelope.event,
        SemanticEvent::Learning {
            subject: subject.clone(),
            event: institutional_learning(1, 3),
        }
    );
    assert_eq!(
        journal.replay_from(ReconnectCursor::fresh(SOURCE)).unwrap(),
        vec![packet.clone()]
    );

    let mut receiver = ReplicaReceiver::new(ReplicaState::starter(), [SOURCE]);
    assert_eq!(
        receiver.receive(&packet).unwrap(),
        ReceiveDisposition::Applied { events: 1 }
    );
    assert_eq!(receiver.state.learning[&subject].cursor, 1);
    println!(
        "phase5 institutional DGF1 packet={} max-envelope={} subject-bytes={}",
        packet.len(),
        MAX_ENVELOPE_BYTES,
        subject.len()
    );
}

#[test]
fn phase5_learning_provenance_replays_inside_256_event_journal_authority() {
    let mut journal = SemanticJournal::new(SOURCE, MAX_HISTORY_EVENTS).unwrap();
    let mut source = ReplicaReceiver::new(ReplicaState::starter(), [SOURCE]);
    let mut sizes = Vec::new();

    for index in 0..PHASE5_CANONICAL_LEARNING_EVENTS {
        let sequence = index as u64 + 1;
        let packet = journal
            .publish(SemanticEvent::Learning {
                subject: "local-player".into(),
                event: institutional_learning(sequence, (index % 4) as u8),
            })
            .unwrap();
        assert!(packet.len() < MAX_ENVELOPE_BYTES);
        assert_eq!(
            source.receive(&packet).unwrap(),
            ReceiveDisposition::Applied { events: 1 }
        );
        sizes.push(packet.len());
    }

    let replay = journal.replay_from(ReconnectCursor::fresh(SOURCE)).unwrap();
    assert_eq!(replay.len(), PHASE5_CANONICAL_LEARNING_EVENTS);
    let mut target = ReplicaReceiver::new(ReplicaState::starter(), [SOURCE]);
    for packet in replay {
        assert_eq!(
            target.receive(&packet).unwrap(),
            ReceiveDisposition::Applied { events: 1 }
        );
    }
    assert_eq!(target.state, source.state);
    assert_eq!(journal.next_sequence(), 18);
    assert_eq!(target.state.learning["local-player"].cursor, 17);
    println!(
        "phase5 learning journal events={} max-history={} max-packet={} total-bytes={}",
        PHASE5_CANONICAL_LEARNING_EVENTS,
        MAX_HISTORY_EVENTS,
        sizes.iter().copied().max().unwrap(),
        sizes.iter().sum::<usize>()
    );
}

#[test]
fn institutional_review_card_snapshot_tag_round_trips_without_new_semantic_kind() {
    let mut journal = SemanticJournal::new(SOURCE, MAX_HISTORY_EVENTS).unwrap();
    let mut source =
        SnapshotReceiver::new(REALM, SOURCE, ReplicaState::starter(), [SOURCE]).unwrap();
    for index in 0..4 {
        let packet = journal
            .publish(SemanticEvent::Learning {
                subject: "local-player".into(),
                event: institutional_learning(index + 1, index as u8),
            })
            .unwrap();
        assert_eq!(
            source.receive(&packet).unwrap(),
            ReceiveDisposition::Applied { events: 1 }
        );
    }

    let target = SnapshotReceiver::new(REALM, TARGET, ReplicaState::starter(), [SOURCE]).unwrap();
    let snapshot = source
        .capture_snapshot(target.snapshot_request(SOURCE).unwrap(), &journal)
        .unwrap();
    let encoded = snapshot.encode().unwrap();
    let decoded = SnapshotImage::decode(&encoded).unwrap();
    let learner = decoded.state.learning.get("local-player").unwrap();
    assert_eq!(learner.cursor, 4);
    assert_eq!(learner.review_schedule.len(), 4);
    assert!(learner
        .mastery_graph
        .progress(INSTITUTIONAL_REASONED_AUTHORITY)
        .is_some());
    assert!(learner
        .review_schedule
        .cards()
        .all(|card| card.id.quest == QuestId::InstitutionalReasoning));
    assert!(encoded.len() < MAX_ENVELOPE_BYTES);
    println!(
        "phase5 institutional snapshot={} review-cards={} semantic-kind=learning",
        encoded.len(),
        learner.review_schedule.len()
    );
}
