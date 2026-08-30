use dialectic_grid::federation::snapshot::{RealmId, SnapshotAssembler, SnapshotReceiver};
use dialectic_grid::federation::transport::{
    AuthenticatedLoopbackAuthority, RealmCapabilities, RealmCapability, TransportError,
    MAX_REALM_MEMBERS,
};
use dialectic_grid::federation::{
    NodeIdentity, ReceiveDisposition, ReplicaState, SemanticEvent, SemanticJournal,
};
use dialectic_grid::knowledge::{LearningEvent, QuestId};
use dialectic_grid::world::{Coord, EditOperation, MaterialId};

const REALM: RealmId = RealmId(0x000D_1A1E_CA11);
const SOURCE: NodeIdentity = NodeIdentity::new(0xA11CE, 1);
const TARGET: NodeIdentity = NodeIdentity::new(0xB0B, 2);

fn receiver(local: NodeIdentity) -> SnapshotReceiver {
    SnapshotReceiver::new(REALM, local, ReplicaState::starter(), [SOURCE]).unwrap()
}

fn publish_world(journal: &mut SemanticJournal, state: &ReplicaState, x: i32) -> Vec<u8> {
    let mut world = state.world.clone();
    let event = world
        .apply_edit(
            "builder-7",
            EditOperation::Set {
                coord: Coord::new(x, 6),
                material: MaterialId::Brick,
            },
            &[],
        )
        .unwrap();
    journal.publish(SemanticEvent::World(event)).unwrap()
}

fn publish_learning(journal: &mut SemanticJournal) -> Vec<u8> {
    journal
        .publish(SemanticEvent::Learning {
            subject: "local-player".into(),
            event: LearningEvent {
                event_sequence: 1,
                quest: QuestId::RsaWorkshop,
                stage_index: 0,
                score: 80,
                confidence: 75,
                mastery_before: 0,
                mastery_after: 2_000,
                xp_delta: 80,
                insight_delta: 4,
                cipher_parts_delta: 1,
                trust_marks_delta: 0,
                reputation_delta: 1,
                advanced: true,
                quest_completed: false,
            },
        })
        .unwrap()
}

#[test]
fn restricted_realm_is_default_deny_scoped_and_revocation_is_live() {
    let mut authority = AuthenticatedLoopbackAuthority::new_restricted(REALM, [SOURCE, TARGET])
        .expect("restricted authority");
    assert_eq!(
        authority.capabilities(SOURCE).unwrap(),
        RealmCapabilities::none()
    );
    let (mut sender, mut receiver_endpoint) = authority.connect(SOURCE, TARGET, 8).unwrap();
    let mut target = receiver(TARGET);
    let mut journal = SemanticJournal::new(SOURCE, 16).unwrap();

    let first = publish_world(&mut journal, &target.receiver().state, 3);
    assert_eq!(
        sender.send_event(first.clone()),
        Err(TransportError::CapabilityDenied {
            node: SOURCE,
            capability: RealmCapability::World,
        })
    );
    assert_eq!(receiver_endpoint.pending_inbound(), 0);

    authority
        .grant_capability(SOURCE, RealmCapability::World)
        .unwrap();
    sender.send_event(first).unwrap();
    assert_eq!(
        receiver_endpoint.receive_event(&mut target).unwrap(),
        ReceiveDisposition::Applied { events: 1 }
    );

    let mut learning_journal = SemanticJournal::new(SOURCE, 16).unwrap();
    let learning = publish_learning(&mut learning_journal);
    assert_eq!(
        sender.send_event(learning),
        Err(TransportError::CapabilityDenied {
            node: SOURCE,
            capability: RealmCapability::Learning,
        })
    );

    let queued = publish_world(&mut journal, &target.receiver().state, 4);
    sender.send_event(queued.clone()).unwrap();
    let before = target.receiver().state.clone();
    authority
        .revoke_capability(SOURCE, RealmCapability::World)
        .unwrap();
    assert_eq!(
        receiver_endpoint.receive_event(&mut target),
        Err(TransportError::CapabilityDenied {
            node: SOURCE,
            capability: RealmCapability::World,
        })
    );
    assert_eq!(target.receiver().state, before);
    assert_eq!(receiver_endpoint.pending_inbound(), 0);

    authority
        .grant_capability(SOURCE, RealmCapability::World)
        .unwrap();
    sender.send_event(queued).unwrap();
    assert_eq!(
        receiver_endpoint.receive_event(&mut target).unwrap(),
        ReceiveDisposition::Applied { events: 1 }
    );
}

#[test]
fn snapshot_service_requires_an_independent_capability() {
    let mut source = receiver(SOURCE);
    let mut journal = SemanticJournal::new(SOURCE, 16).unwrap();
    let packet = publish_world(&mut journal, &source.receiver().state, 3);
    source.receive(&packet).unwrap();
    let target = receiver(TARGET);
    let snapshot = source
        .capture_snapshot(target.snapshot_request(SOURCE).unwrap(), &journal)
        .unwrap();
    let first_chunk = snapshot.chunks().unwrap().remove(0);

    let mut authority = AuthenticatedLoopbackAuthority::new_restricted(REALM, [SOURCE, TARGET])
        .expect("restricted authority");
    authority
        .grant_capability(SOURCE, RealmCapability::World)
        .unwrap();
    let (mut sender, mut receiver_endpoint) = authority.connect(SOURCE, TARGET, 8).unwrap();
    assert_eq!(
        sender.send_snapshot_chunk(first_chunk.clone()),
        Err(TransportError::CapabilityDenied {
            node: SOURCE,
            capability: RealmCapability::Snapshot,
        })
    );

    authority
        .grant_capability(SOURCE, RealmCapability::Snapshot)
        .unwrap();
    sender.send_snapshot_chunk(first_chunk).unwrap();
    authority
        .revoke_capability(SOURCE, RealmCapability::Snapshot)
        .unwrap();
    let mut assembler = SnapshotAssembler::default();
    assert_eq!(
        receiver_endpoint.receive_snapshot_chunk(&mut assembler),
        Err(TransportError::CapabilityDenied {
            node: SOURCE,
            capability: RealmCapability::Snapshot,
        })
    );
    assert!(!assembler.is_complete());
    assert!(assembler.missing_chunks().is_empty());
}

#[test]
fn realm_membership_and_capability_state_are_bounded() {
    let members: Vec<_> = (0..=MAX_REALM_MEMBERS)
        .map(|index| NodeIdentity::new(index as u64 + 1, index as u32 + 1))
        .collect();
    assert!(matches!(
        AuthenticatedLoopbackAuthority::new_restricted(REALM, members),
        Err(TransportError::TooManyMembers { count, limit })
            if count == MAX_REALM_MEMBERS + 1 && limit == MAX_REALM_MEMBERS
    ));

    let mut authority = AuthenticatedLoopbackAuthority::new_restricted(REALM, [SOURCE, TARGET])
        .expect("restricted authority");
    let unknown = NodeIdentity::new(0xDEAD, 99);
    assert_eq!(
        authority.grant_capability(unknown, RealmCapability::Governance),
        Err(TransportError::UnknownMember(unknown))
    );
}
