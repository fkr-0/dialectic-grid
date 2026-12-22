//! Cross-domain oracle: governance voters, federation principals, and snapshots
//! are distinct authorities. No real socket or external transport is used.
use dialectic_grid::federation::snapshot::{RealmId, SnapshotError, SnapshotReceiver};
use dialectic_grid::federation::transport::{
    AuthenticatedLoopbackAuthority, RealmCapability, TransportError,
};
use dialectic_grid::federation::{
    NodeIdentity, ReceiveDisposition, ReplicaState, SemanticEvent, SemanticJournal,
};
use dialectic_grid::governance::{GovernanceState, RuleChange, VoteChoice, VotingRule};
use dialectic_grid::world::{Coord, EditOperation, MaterialId, World};

const REALM: RealmId = RealmId(0xC65F75);
const SOURCE: NodeIdentity = NodeIdentity::new(0xA11CE, 1);
const TARGET: NodeIdentity = NodeIdentity::new(0xB0B, 2);

fn receiver(node: NodeIdentity) -> SnapshotReceiver {
    SnapshotReceiver::new(REALM, node, ReplicaState::starter(), [SOURCE]).unwrap()
}

fn govern(
    governance: &mut GovernanceState,
    world: &mut World,
    limit: usize,
) -> dialectic_grid::governance::GovernanceEvent {
    let id = governance
        .propose(
            "local-player",
            RuleChange::MaxEditCells(limit),
            VotingRule::default_local(),
        )
        .unwrap();
    governance
        .vote(id, "local-player", VoteChoice::Yes)
        .unwrap();
    governance.resolve(id, &mut world.rules).unwrap()
}

#[test]
fn snapshot_catchup_preserves_historical_authority_but_not_a_rewritten_lineage() {
    let mut source = receiver(SOURCE);
    let mut target = receiver(TARGET);
    let mut journal = SemanticJournal::new(SOURCE, 2).unwrap();
    let mut world = World::starter();
    let mut governance = GovernanceState::starter();

    let permissive = govern(&mut governance, &mut world, 8);
    let edit = world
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
    let restrictive = govern(&mut governance, &mut world, 4);
    for event in [
        SemanticEvent::Governance(permissive),
        SemanticEvent::World(edit),
        SemanticEvent::Governance(restrictive),
    ] {
        let packet = journal.publish(event).unwrap();
        assert_eq!(
            source.receive(&packet).unwrap(),
            ReceiveDisposition::Applied { events: 1 }
        );
    }
    assert_eq!(
        source
            .receiver()
            .state
            .governance
            .rules_at_revision(1)
            .unwrap()
            .max_edit_cells,
        8
    );
    assert_eq!(source.receiver().state.world.rules.max_edit_cells, 4);
    let image = source
        .capture_snapshot(target.snapshot_request(SOURCE).unwrap(), &journal)
        .unwrap();
    let mut authority = AuthenticatedLoopbackAuthority::new(REALM, [SOURCE, TARGET]).unwrap();
    let (_, endpoint) = authority.connect(SOURCE, TARGET, 8).unwrap();
    let before = target.receiver().state.clone();
    let mut wrong_lineage = image.clone();
    wrong_lineage.base_lineage_hash ^= 1;
    assert!(matches!(
        target.install(wrong_lineage, endpoint.binding()),
        Err(SnapshotError::SnapshotBaseMismatch { .. })
    ));
    assert_eq!(target.receiver().state, before);
    target.install(image, endpoint.binding()).unwrap();
    assert_eq!(target.receiver().state, source.receiver().state);
    assert_eq!(target.receiver().state.world.revision(), 1);
    assert_eq!(
        target
            .receiver()
            .state
            .governance
            .rules_at_revision(1)
            .unwrap()
            .max_edit_cells,
        8
    );
}

#[test]
fn revocation_of_queued_governance_and_snapshot_is_atomic_and_not_a_vote() {
    let mut authority =
        AuthenticatedLoopbackAuthority::new_restricted(REALM, [SOURCE, TARGET]).unwrap();
    authority
        .grant_capability(SOURCE, RealmCapability::Governance)
        .unwrap();
    let (mut sender, mut endpoint) = authority.connect(SOURCE, TARGET, 8).unwrap();
    let mut journal = SemanticJournal::new(SOURCE, 8).unwrap();
    let mut governance = GovernanceState::starter();
    let mut world = World::starter();
    let packet = journal
        .publish(SemanticEvent::Governance(govern(
            &mut governance,
            &mut world,
            8,
        )))
        .unwrap();
    sender.send_event(packet).unwrap();
    let mut target = receiver(TARGET);
    let before = target.receiver().state.clone();
    authority
        .revoke_capability(SOURCE, RealmCapability::Governance)
        .unwrap();
    assert_eq!(
        endpoint.receive_event(&mut target),
        Err(TransportError::CapabilityDenied {
            node: SOURCE,
            capability: RealmCapability::Governance
        })
    );
    assert_eq!(target.receiver().state, before);
    assert_eq!(target.receiver().cursor(SOURCE).unwrap().next_sequence, 1);
    assert!(target
        .receiver()
        .state
        .governance
        .electorate()
        .contains("local-player"));
    assert!(!target
        .receiver()
        .state
        .governance
        .electorate()
        .contains("0xA11CE"));
    // The federation node is permitted or revoked by the realm authority;
    // it never becomes a governance voter by authenticating as a transport peer.
}
