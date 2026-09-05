use dialectic_grid::federation::{
    DeterministicLink, Divergence, EventEnvelope, LinkAction, NodeIdentity, ProtocolError,
    ReceiveDisposition, ReceiveError, ReplicaReceiver, ReplicaState, SemanticEvent,
    SemanticJournal, TransportEventId, LEGACY_PROTOCOL_VERSION,
};
use dialectic_grid::governance::{GovernanceState, RuleChange, VoteChoice, VotingRule};
use dialectic_grid::knowledge::{LearningEvent, QuestId};
use dialectic_grid::world::{
    CellDelta, Coord, DeltaError, EditEvent, EditOperation, EventId, MaterialId, World,
};

fn learning_event(sequence: u64, before: u16, after: u16) -> LearningEvent {
    LearningEvent {
        event_sequence: sequence,
        quest: QuestId::RsaWorkshop,
        stage_index: 0,
        score: 80,
        confidence: 75,
        mastery_before: before,
        mastery_after: after,
        xp_delta: 80,
        insight_delta: 4,
        cipher_parts_delta: 1,
        trust_marks_delta: 0,
        reputation_delta: 0,
        advanced: true,
        quest_completed: false,
    }
}

fn world_set(world: &mut World, x: i32, material: MaterialId) -> EditEvent {
    world
        .apply_edit(
            "builder-7",
            EditOperation::Set {
                coord: Coord::new(x, 6),
                material,
            },
            &[],
        )
        .unwrap()
}

fn deliver(receiver: &mut ReplicaReceiver, packets: Vec<Vec<u8>>) {
    for packet in packets {
        receiver.receive(&packet).unwrap();
    }
}

#[test]
fn two_peer_replay_carries_world_learning_and_governance_semantics_not_frames() {
    let origin = NodeIdentity::new(0xA11CE, 1);
    let mut journal = SemanticJournal::new(origin, 16).unwrap();
    let mut source_world = World::starter();
    let world_event = world_set(&mut source_world, 3, MaterialId::Brick);

    let learning = learning_event(1, 0, 2_000);

    let mut source_governance = GovernanceState::starter();
    let mut source_rules = World::starter().rules;
    let proposal = source_governance
        .propose(
            "local-player",
            RuleChange::MaxEditCells(32),
            VotingRule::default_local(),
        )
        .unwrap();
    source_governance
        .vote(proposal, "local-player", VoteChoice::Yes)
        .unwrap();
    let governance_event = source_governance
        .resolve(proposal, &mut source_rules)
        .unwrap();

    let packets = vec![
        journal.publish(SemanticEvent::World(world_event)).unwrap(),
        journal
            .publish(SemanticEvent::Learning {
                subject: "local-player".into(),
                event: learning,
            })
            .unwrap(),
        journal
            .publish(SemanticEvent::Governance(governance_event))
            .unwrap(),
    ];

    let raw_cell_frame_floor = (World::starter().width() * World::starter().height()) as usize;
    let packet_sizes: Vec<_> = packets.iter().map(Vec::len).collect();
    assert!(packet_sizes
        .iter()
        .all(|packet_size| *packet_size < raw_cell_frame_floor));
    println!(
        "semantic packet bytes={packet_sizes:?}; raw one-byte-per-cell frame floor={raw_cell_frame_floor}"
    );

    let mut receiver = ReplicaReceiver::new(ReplicaState::starter(), [origin]);
    let mut link = DeterministicLink::default();
    for packet in packets {
        deliver(&mut receiver, link.send(packet, LinkAction::Deliver));
    }

    assert_eq!(
        receiver.state.world.tile(Coord::new(3, 6)),
        Some(MaterialId::Brick)
    );
    let learner = receiver.state.learning.get("local-player").unwrap();
    assert_eq!(learner.cursor, 1);
    assert_eq!(learner.mastery, 2_000);
    assert_eq!(learner.review_schedule.last_event_sequence(), 1);
    assert_eq!(receiver.state.governance.revision(), 1);
    assert_eq!(receiver.state.world.rules.max_edit_cells, 32);

    let bandwidth = link.counters();
    assert_eq!(bandwidth.semantic_messages_sent, 3);
    assert!(bandwidth.semantic_bytes_sent > 0);
    assert_eq!(bandwidth.rendered_frame_bytes_sent, 0);
    println!(
        "semantic total bytes={} messages={} rendered-frame bytes={}",
        bandwidth.semantic_bytes_sent,
        bandwidth.semantic_messages_sent,
        bandwidth.rendered_frame_bytes_sent
    );
}

#[test]
fn three_peer_reorder_duplicate_loss_and_reconnect_converge_deterministically() {
    let origin = NodeIdentity::new(0xCAFE, 1);
    let mut source_world = World::starter();
    let mut journal = SemanticJournal::new(origin, 16).unwrap();
    let packets: Vec<Vec<u8>> = [3, 4, 5, 6]
        .into_iter()
        .map(|x| {
            let event = world_set(&mut source_world, x, MaterialId::Brick);
            journal.publish(SemanticEvent::World(event)).unwrap()
        })
        .collect();

    let mut peer_two = ReplicaReceiver::new(ReplicaState::starter(), [origin]);
    let mut clean_link = DeterministicLink::default();
    for packet in &packets {
        deliver(
            &mut peer_two,
            clean_link.send(packet.clone(), LinkAction::Deliver),
        );
    }

    let mut peer_three = ReplicaReceiver::new(ReplicaState::starter(), [origin]);
    let mut faulty_link = DeterministicLink::default();

    assert!(faulty_link
        .send(packets[0].clone(), LinkAction::Hold)
        .is_empty());
    let second_first = faulty_link.send(packets[1].clone(), LinkAction::Deliver);
    assert_eq!(
        peer_three.receive(&second_first[0]).unwrap(),
        ReceiveDisposition::Buffered { waiting_for: 1 }
    );
    let released = faulty_link.release_held();
    assert_eq!(
        peer_three.receive(&released[0]).unwrap(),
        ReceiveDisposition::Applied { events: 2 }
    );

    for duplicate in faulty_link.send(packets[1].clone(), LinkAction::Duplicate) {
        assert_eq!(
            peer_three.receive(&duplicate).unwrap(),
            ReceiveDisposition::Duplicate
        );
    }

    assert!(faulty_link
        .send(packets[2].clone(), LinkAction::Drop)
        .is_empty());
    let fourth = faulty_link.send(packets[3].clone(), LinkAction::Deliver);
    assert_eq!(
        peer_three.receive(&fourth[0]).unwrap(),
        ReceiveDisposition::Buffered { waiting_for: 3 }
    );

    let reconnect_cursor = peer_three.cursor(origin).unwrap();
    assert_eq!(reconnect_cursor.next_sequence, 3);
    let catch_up = journal.replay_from(reconnect_cursor).unwrap();
    assert_eq!(catch_up.len(), 2);
    for packet in catch_up {
        for delivered in faulty_link.send(packet, LinkAction::Deliver) {
            peer_three.receive(&delivered).unwrap();
        }
    }

    assert_eq!(peer_three.cursor(origin).unwrap().next_sequence, 5);
    assert_eq!(peer_two.state, peer_three.state);
    assert_eq!(peer_three.state.world, source_world);
    assert!(peer_three.counters().duplicates >= 3);

    let counters = faulty_link.counters();
    assert_eq!(counters.messages_dropped, 1);
    assert_eq!(counters.duplicate_deliveries, 1);
    assert_eq!(counters.rendered_frame_bytes_sent, 0);
}

#[test]
fn conflicting_local_branch_halts_replica_instead_of_last_write_wins() {
    let origin = NodeIdentity::new(0xD1A1, 1);
    let mut source_world = World::starter();
    let remote = world_set(&mut source_world, 4, MaterialId::Brick);
    let mut journal = SemanticJournal::new(origin, 8).unwrap();
    let first = journal.publish(SemanticEvent::World(remote)).unwrap();

    let mut local_state = ReplicaState::starter();
    local_state
        .world
        .apply_edit(
            "local-player",
            EditOperation::Set {
                coord: Coord::new(3, 6),
                material: MaterialId::InkWall,
            },
            &[],
        )
        .unwrap();
    let mut receiver = ReplicaReceiver::new(local_state, [origin]);

    assert!(matches!(
        receiver.receive(&first),
        Err(ReceiveError::Divergence(Divergence::World(
            DeltaError::RevisionMismatch { .. }
        )))
    ));
    assert!(receiver.halted().is_some());

    let second = journal
        .publish(SemanticEvent::Learning {
            subject: "local-player".into(),
            event: learning_event(1, 0, 1_000),
        })
        .unwrap();
    assert!(matches!(
        receiver.receive(&second),
        Err(ReceiveError::Halted(_))
    ));
}

#[test]
fn protected_cells_are_revalidated_on_receive_and_cannot_be_overwritten_remotely() {
    let origin = NodeIdentity::new(0xF011, 1);
    let replica_world = World::starter();
    let coord = Coord::new(40, 3);
    let before = replica_world.tile(coord).unwrap();
    let forged = EditEvent {
        event_id: EventId {
            node: origin.node,
            sequence: 1,
        },
        actor: "guest".into(),
        base_revision: 0,
        revision: 1,
        governance_revision: Some(0),
        operation: EditOperation::Set {
            coord,
            material: MaterialId::Brick,
        },
        changes: vec![CellDelta {
            coord,
            before,
            after: MaterialId::Brick,
        }],
    };
    let mut journal = SemanticJournal::new(origin, 8).unwrap();
    let packet = journal.publish(SemanticEvent::World(forged)).unwrap();
    let mut receiver = ReplicaReceiver::new(ReplicaState::starter(), [origin]);

    assert!(matches!(
        receiver.receive(&packet),
        Err(ReceiveError::Divergence(Divergence::WorldPolicy { coord: got, .. })) if got == coord
    ));
    assert_eq!(receiver.state.world.tile(coord), Some(before));
}

#[test]
fn historical_governance_provenance_survives_later_rule_changes_and_forgery_is_atomic() {
    let origin = NodeIdentity::new(0xA17, 1);
    let mut governance = GovernanceState::starter();
    let mut source_world = World::starter();

    let permissive = governance
        .propose(
            "local-player",
            RuleChange::MaxEditCells(8),
            VotingRule::default_local(),
        )
        .unwrap();
    governance
        .vote(permissive, "local-player", VoteChoice::Yes)
        .unwrap();
    let permissive_event = governance
        .resolve(permissive, &mut source_world.rules)
        .unwrap();
    assert_eq!(permissive_event.revision, 1);

    let authorized_edit = source_world
        .apply_edit_authorized(
            "local-player",
            EditOperation::Line {
                start: Coord::new(3, 6),
                end: Coord::new(8, 6),
                material: MaterialId::Brick,
            },
            &[],
            governance.revision(),
        )
        .unwrap();
    assert_eq!(authorized_edit.governance_revision, Some(1));
    assert_eq!(authorized_edit.changes.len(), 6);

    let restrictive = governance
        .propose(
            "local-player",
            RuleChange::MaxEditCells(4),
            VotingRule::default_local(),
        )
        .unwrap();
    governance
        .vote(restrictive, "local-player", VoteChoice::Yes)
        .unwrap();
    let restrictive_event = governance
        .resolve(restrictive, &mut source_world.rules)
        .unwrap();
    assert_eq!(restrictive_event.revision, 2);
    assert_eq!(source_world.rules.max_edit_cells, 4);
    assert_eq!(governance.rules_at_revision(1).unwrap().max_edit_cells, 8);

    // Replay in accepted semantic-history order. After the later restriction,
    // the edit remains explainable by its retained revision-1 rule deck.
    let mut journal = SemanticJournal::new(origin, 8).unwrap();
    let packets = [
        journal
            .publish(SemanticEvent::Governance(permissive_event.clone()))
            .unwrap(),
        journal
            .publish(SemanticEvent::World(authorized_edit.clone()))
            .unwrap(),
        journal
            .publish(SemanticEvent::Governance(restrictive_event.clone()))
            .unwrap(),
    ];
    let mut receiver = ReplicaReceiver::new(ReplicaState::starter(), [origin]);
    for packet in packets {
        receiver.receive(&packet).unwrap();
    }
    assert_eq!(receiver.state.governance.revision(), 2);
    assert_eq!(receiver.state.world.rules.max_edit_cells, 4);
    assert_eq!(receiver.state.world.revision(), 1);
    assert_eq!(
        receiver
            .state
            .governance
            .rules_at_revision(1)
            .unwrap()
            .max_edit_cells,
        8
    );
    assert_eq!(
        receiver.state.world.tile(Coord::new(8, 6)),
        Some(MaterialId::Brick)
    );

    // Re-publishing that old edit after governance advanced is stale even
    // though revision 1 remains reconstructible.
    let mut stale_journal = SemanticJournal::new(origin, 8).unwrap();
    let stale_packets = [
        stale_journal
            .publish(SemanticEvent::Governance(permissive_event.clone()))
            .unwrap(),
        stale_journal
            .publish(SemanticEvent::Governance(restrictive_event.clone()))
            .unwrap(),
        stale_journal
            .publish(SemanticEvent::World(authorized_edit.clone()))
            .unwrap(),
    ];
    let mut stale_receiver = ReplicaReceiver::new(ReplicaState::starter(), [origin]);
    stale_receiver.receive(&stale_packets[0]).unwrap();
    stale_receiver.receive(&stale_packets[1]).unwrap();
    let before_stale = stale_receiver.state.clone();
    assert_eq!(
        stale_receiver.receive(&stale_packets[2]),
        Err(ReceiveError::Divergence(
            Divergence::WorldGovernanceRevisionMismatch {
                claimed: 1,
                current: 2,
            }
        ))
    );
    assert_eq!(stale_receiver.state, before_stale);

    // Claiming the current revision instead cannot launder the old edit: the
    // revision-2 deck itself rejects the six-cell mutation.
    let mut forged = authorized_edit;
    forged.governance_revision = Some(2);
    let mut forged_journal = SemanticJournal::new(origin, 8).unwrap();
    let forged_packets = [
        forged_journal
            .publish(SemanticEvent::Governance(permissive_event))
            .unwrap(),
        forged_journal
            .publish(SemanticEvent::Governance(restrictive_event))
            .unwrap(),
        forged_journal
            .publish(SemanticEvent::World(forged))
            .unwrap(),
    ];
    let mut forged_receiver = ReplicaReceiver::new(ReplicaState::starter(), [origin]);
    forged_receiver.receive(&forged_packets[0]).unwrap();
    forged_receiver.receive(&forged_packets[1]).unwrap();
    let before_forged = forged_receiver.state.clone();
    assert!(matches!(
        forged_receiver.receive(&forged_packets[2]),
        Err(ReceiveError::Divergence(Divergence::WorldPolicyLimit {
            requested: 6,
            limit: 4,
        }))
    ));
    assert_eq!(forged_receiver.state, before_forged);
}

#[test]
fn legacy_world_events_decode_but_missing_authorization_provenance_fails_closed() {
    let origin = NodeIdentity::new(0x1E6A, 1);
    let mut world = World::starter();
    let mut legacy_event = world
        .apply_edit(
            "builder-7",
            EditOperation::Set {
                coord: Coord::new(3, 6),
                material: MaterialId::Brick,
            },
            &[],
        )
        .unwrap();
    legacy_event.governance_revision = None;
    let legacy = EventEnvelope {
        version: LEGACY_PROTOCOL_VERSION,
        event_id: TransportEventId {
            origin,
            sequence: 1,
        },
        event: SemanticEvent::World(legacy_event),
    };
    let encoded = legacy.encode().unwrap();
    assert_eq!(EventEnvelope::decode(&encoded).unwrap(), legacy);

    let mut receiver = ReplicaReceiver::new(ReplicaState::starter(), [origin]);
    let before = receiver.state.clone();
    assert_eq!(
        receiver.receive(&encoded),
        Err(ReceiveError::Divergence(
            Divergence::MissingWorldGovernanceProvenance
        ))
    );
    assert_eq!(receiver.state, before);
}

#[test]
fn contradictory_current_rule_projection_rejects_replay_without_partial_mutation() {
    let origin = NodeIdentity::new(0xC017, 1);
    let mut source_world = World::starter();
    let event = world_set(&mut source_world, 3, MaterialId::Brick);
    let mut journal = SemanticJournal::new(origin, 8).unwrap();
    let packet = journal.publish(SemanticEvent::World(event)).unwrap();

    let mut state = ReplicaState::starter();
    state.world.rules.max_edit_cells = 4;
    let before = state.clone();
    let mut receiver = ReplicaReceiver::new(state, [origin]);
    assert_eq!(
        receiver.receive(&packet),
        Err(ReceiveError::Divergence(
            Divergence::GovernanceRuleProjection { revision: 0 }
        ))
    );
    assert_eq!(receiver.state, before);
}

#[test]
fn malformed_version_checksum_and_unknown_origin_fail_closed_without_state_mutation() {
    let origin = NodeIdentity::new(0xBEEF, 1);
    let event = SemanticEvent::Learning {
        subject: "local-player".into(),
        event: learning_event(1, 0, 1_000),
    };
    let mut journal = SemanticJournal::new(origin, 8).unwrap();
    let packet = journal.publish(event).unwrap();

    let mut wrong_version = packet.clone();
    wrong_version[4] = 99;
    assert_eq!(
        EventEnvelope::decode(&wrong_version),
        Err(ProtocolError::UnsupportedVersion(99))
    );

    let mut corrupt = packet.clone();
    *corrupt.last_mut().unwrap() ^= 0x40;
    assert_eq!(
        EventEnvelope::decode(&corrupt),
        Err(ProtocolError::ChecksumMismatch)
    );

    let other = NodeIdentity::new(0x1234, 1);
    let mut receiver = ReplicaReceiver::new(ReplicaState::starter(), [other]);
    assert_eq!(
        receiver.receive(&packet),
        Err(ReceiveError::UnknownOrigin(origin))
    );
    assert_eq!(receiver.state, ReplicaState::starter());
}
