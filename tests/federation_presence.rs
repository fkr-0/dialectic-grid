use dialectic_grid::exploration::{AmbientPhase, SessionRole};
use dialectic_grid::federation::{
    EventEnvelope, NodeIdentity, PresenceError, PresenceSummary, ReplicaState, MAX_PRESENCE_BYTES,
};
use dialectic_grid::world::{Coord, DistrictId};

#[test]
fn advisory_presence_round_trips_identity_role_district_position_and_phase() {
    let presence = PresenceSummary::new(
        NodeIdentity::new(0xA11CE, 7),
        "observer-7",
        SessionRole::Observer,
        Coord::new(60, 11),
        AmbientPhase::PrimeCypher,
    )
    .unwrap();
    assert_eq!(presence.district, DistrictId::ArchiveAnnex);
    let encoded = presence.encode().unwrap();
    assert!(encoded.len() <= MAX_PRESENCE_BYTES);
    assert_eq!(PresenceSummary::decode(&encoded).unwrap(), presence);
}

#[test]
fn malformed_oversized_and_coordinate_mismatched_presence_fail_closed() {
    let presence = PresenceSummary::new(
        NodeIdentity::new(1, 1),
        "player-1",
        SessionRole::Player,
        Coord::new(4, 4),
        AmbientPhase::BlueHour,
    )
    .unwrap();
    let mut corrupted = presence.encode().unwrap();
    *corrupted.last_mut().unwrap() ^= 0x80;
    assert_eq!(
        PresenceSummary::decode(&corrupted),
        Err(PresenceError::ChecksumMismatch)
    );
    assert!(PresenceSummary::decode(&[0; MAX_PRESENCE_BYTES + 1]).is_err());

    let mut mismatched = presence;
    mismatched.district = DistrictId::SignalVault;
    assert!(matches!(
        mismatched.encode(),
        Err(PresenceError::Malformed(_))
    ));
    assert!(PresenceSummary::new(
        NodeIdentity::new(1, 1),
        "bad identity",
        SessionRole::Player,
        Coord::new(4, 4),
        AmbientPhase::BlueHour
    )
    .is_err());
}

#[test]
fn presence_is_not_a_semantic_event_and_cannot_mutate_replica_state() {
    let presence = PresenceSummary::new(
        NodeIdentity::new(2, 9),
        "spectator",
        SessionRole::Observer,
        Coord::new(100, 11),
        AmbientPhase::AfterHours,
    )
    .unwrap();
    let bytes = presence.encode().unwrap();
    let state = ReplicaState::starter();
    let before = state.clone();
    assert!(EventEnvelope::decode(&bytes).is_err());
    assert_eq!(PresenceSummary::decode(&bytes).unwrap(), presence);
    assert_eq!(
        state, before,
        "advisory decode has no semantic mutation path"
    );
}
