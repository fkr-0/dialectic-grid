use std::collections::{BTreeMap, VecDeque};
use std::io::Write;
use std::process::{Command as ProcessCommand, Stdio};

use dialectic_grid::command::parse;
use dialectic_grid::federation::snapshot::{
    ChunkDisposition, RealmId, SnapshotAssembler, SnapshotReceiver,
};
use dialectic_grid::federation::transport::AuthenticatedLoopbackAuthority;
use dialectic_grid::federation::{
    DeterministicLink, LinkAction, NodeIdentity, ReceiveDisposition, ReplicaReceiver, ReplicaState,
    SemanticEvent, SemanticJournal,
};
use dialectic_grid::interaction::{entity_definition, SemanticEntityId, SemanticEntityState};
use dialectic_grid::mastery::{SYNTH_CONTEXTUAL_TRUST, SYNTH_VERIFIABLE_PUBLICATION};
use dialectic_grid::world::{Coord, EditOperation, MaterialId, World};
use dialectic_grid::{Game, KnowledgeDomain, MasteryGraph, QuestId};

const REALM: RealmId = RealmId(0x000D_1A1E_C721);
const SOURCE: NodeIdentity = NodeIdentity::new(0xD1A1EC7, 1);
const TARGET: NodeIdentity = NodeIdentity::new(0xB0B, 2);
const RAW_CELL_FRAME_FLOOR: usize = 960;

fn route(world: &World, start: Coord, target: Coord) -> Vec<&'static str> {
    assert!(world.is_passable(start), "route start must be passable");
    assert!(world.is_passable(target), "route target must be passable");

    let mut queue = VecDeque::from([start]);
    let mut predecessor: BTreeMap<Coord, (Coord, &'static str)> = BTreeMap::new();
    predecessor.insert(start, (start, ""));

    // Fixed direction order makes the terminal script deterministic across runs.
    let directions = [("w", 0, -1), ("a", -1, 0), ("d", 1, 0), ("s", 0, 1)];
    while let Some(current) = queue.pop_front() {
        if current == target {
            break;
        }
        for (command, dx, dy) in directions {
            let next = current.offset(dx, dy);
            if !world.is_passable(next) || predecessor.contains_key(&next) {
                continue;
            }
            predecessor.insert(next, (current, command));
            queue.push_back(next);
        }
    }

    assert!(
        predecessor.contains_key(&target),
        "canonical world must expose a walkable route to {target:?}"
    );
    let mut reversed = Vec::new();
    let mut cursor = target;
    while cursor != start {
        let (previous, command) = predecessor[&cursor];
        reversed.push(command);
        cursor = previous;
    }
    reversed.reverse();
    reversed
}

fn scripted_public_commands() -> Vec<String> {
    let game = Game::starter();
    let lab = game
        .world
        .landmarks
        .iter()
        .find(|landmark| landmark.domain == KnowledgeDomain::PublicKeyCrypto)
        .expect("canonical Key Exchange Lab")
        .coord;
    let keeper = entity_definition(SemanticEntityId::SwitchboardKeeper).coord;
    let relay = entity_definition(SemanticEntityId::ProvenanceRelay).coord;

    let mut script = Vec::new();
    script.extend(
        route(&game.world, game.player.pos, lab)
            .into_iter()
            .map(str::to_string),
    );
    script.extend(
        [
            "interact",
            "quest synthesis",
            "answer signature fingerprint key distribution trust confidence=90",
            "answer authenticate identity exchange encryption confidence=90",
            "answer ephemeral session forward secrecy long-term confidence=90",
            "answer asymmetric symmetric bulk authenticated trust key distribution confidence=90",
            "progress",
        ]
        .into_iter()
        .map(str::to_string),
    );
    script.extend(
        route(&game.world, lab, keeper)
            .into_iter()
            .map(str::to_string),
    );
    script.extend(
        ["nearby", "use keeper.switchboard", "mastery"]
            .into_iter()
            .map(str::to_string),
    );
    script.extend(
        route(&game.world, keeper, relay)
            .into_iter()
            .map(str::to_string),
    );
    script.extend(
        [
            "nearby",
            "use console.provenance-relay",
            "nearby",
            "use console.provenance-relay",
            "mastery",
            "progress",
            "nearby",
            "interactlog",
            "q",
        ]
        .into_iter()
        .map(str::to_string),
    );
    script
}

fn replay_public_commands(script: &[String]) -> Game {
    let mut game = Game::starter();
    for line in script {
        let quit = game.execute(
            parse(line)
                .unwrap_or_else(|error| panic!("script command {line:?} must parse: {error}")),
        );
        if quit {
            assert_eq!(line, "q");
            break;
        }
    }
    game
}

fn run_terminal(script: &[String]) -> String {
    let mut child = ProcessCommand::new(env!("CARGO_BIN_EXE_dialectic-grid"))
        .args(["--size", "220x24"])
        .env("NO_COLOR", "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn dialectic-grid terminal binary");
    {
        let stdin = child.stdin.as_mut().expect("piped stdin");
        for line in script {
            writeln!(stdin, "{line}").expect("write terminal script");
        }
    }
    let output = child.wait_with_output().expect("collect terminal output");
    assert!(
        output.status.success(),
        "terminal script failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.stderr.is_empty(), "terminal script wrote stderr");
    String::from_utf8(output.stdout).expect("terminal output is UTF-8")
}

fn publish_semantic_path(
    game: &Game,
    journal: &mut SemanticJournal,
    source: &mut SnapshotReceiver,
) -> Vec<Vec<u8>> {
    let mut packets = Vec::new();
    for event in &game.learning_events {
        let packet = journal
            .publish(SemanticEvent::Learning {
                subject: game.player.id.clone(),
                event: event.clone(),
            })
            .unwrap();
        assert_eq!(
            source.receive(&packet).unwrap(),
            ReceiveDisposition::Applied { events: 1 }
        );
        packets.push(packet);
    }
    for event in &game.interaction_events {
        let packet = journal
            .publish(SemanticEvent::Interaction {
                subject: game.player.id.clone(),
                event: event.clone(),
            })
            .unwrap();
        assert_eq!(
            source.receive(&packet).unwrap(),
            ReceiveDisposition::Applied { events: 1 }
        );
        packets.push(packet);
    }
    packets
}

#[test]
fn full_public_terminal_mastery_world_and_federation_e2e() {
    let script = scripted_public_commands();
    let terminal = run_terminal(&script);

    // Assertions target semantic status text, never ANSI/color or frame geometry.
    assert!(!terminal.contains("\u{1b}["));
    for semantic in [
        "KEY EXCHANGE LAB @ 36,16",
        "QUEST CLEAR: Public-Key Synthesis",
        "keeper.switchboard:waiting:ready",
        "INTERACTION DELTA: #1 keeper.switchboard waiting=>authorized synthesis=synth.verifiable-publication",
        "INTERACTION DELTA: #2 console.provenance-relay dormant=>prepared synthesis=none",
        "INTERACTION DELTA: #3 console.provenance-relay prepared=>attested synthesis=synth.contextual-trust",
        "MASTERY GRAPH: nodes=8 edges=7",
        "pkc.identity-trust=complete",
        "pkc.authenticated-exchange=complete",
        "trust-marks=0",
        "console.provenance-relay:attested:ready",
        "INTERACTION LOG: 3 kept; cursor=4 latest #3 console.provenance-relay",
        "SIGN-OFF: local node closed cleanly.",
    ] {
        assert!(
            terminal.contains(semantic),
            "terminal output is missing semantic evidence {semantic:?}"
        );
    }

    // Replay the exact same public command script in-process so its generated semantic
    // learning/interaction events are the ones fed into federation below.
    let game = replay_public_commands(&script);
    let graph = MasteryGraph::canonical().unwrap();
    assert_eq!(
        game.player.pos,
        entity_definition(SemanticEntityId::ProvenanceRelay).coord
    );
    assert!(game
        .player
        .crypto_quests
        .progress(QuestId::PublicKeySynthesis)
        .completed());
    assert_eq!(game.learning_events.len(), 4);
    assert_eq!(game.interaction_events.len(), 3);
    assert_eq!(game.player.resources.trust_marks, 0);
    assert_eq!(
        game.interactions
            .entity_state(SemanticEntityId::SwitchboardKeeper),
        Some(SemanticEntityState::KeeperAuthorized)
    );
    assert_eq!(
        game.interactions
            .entity_state(SemanticEntityId::ProvenanceRelay),
        Some(SemanticEntityState::RelayAttested)
    );
    assert!(game
        .mastery
        .node_mastered(&graph, SYNTH_VERIFIABLE_PUBLICATION));
    assert!(game.mastery.node_mastered(&graph, SYNTH_CONTEXTUAL_TRUST));

    let mut source =
        SnapshotReceiver::new(REALM, SOURCE, ReplicaState::starter(), [SOURCE]).unwrap();
    let mut journal = SemanticJournal::new(SOURCE, 32).unwrap();
    let packets = publish_semantic_path(&game, &mut journal, &mut source);
    let packet_sizes = packets.iter().map(Vec::len).collect::<Vec<_>>();
    assert_eq!(packet_sizes, vec![86, 86, 86, 86, 91, 91, 91]);
    assert!(packets
        .iter()
        .all(|packet| packet.len() < RAW_CELL_FRAME_FLOOR));

    // First prove the seven terminal-produced semantic events converge on a clean receiver.
    let mut clean = ReplicaReceiver::new(ReplicaState::starter(), [SOURCE]);
    let mut semantic_link = DeterministicLink::default();
    for packet in &packets {
        for delivered in semantic_link.send(packet.clone(), LinkAction::Deliver) {
            clean.receive(&delivered).unwrap();
        }
    }
    assert_eq!(clean.state, source.receiver().state);
    assert_eq!(semantic_link.counters().rendered_frame_bytes_sent, 0);

    // Then cold-start another clean receiver through the existing authenticated loopback
    // snapshot seam and continue with exactly one post-snapshot semantic delta.
    let mut target =
        SnapshotReceiver::new(REALM, TARGET, ReplicaState::starter(), [SOURCE]).unwrap();
    let request = target.snapshot_request(SOURCE).unwrap();
    let snapshot = source.capture_snapshot(request, &journal).unwrap();
    let snapshot_bytes = snapshot.encode().unwrap().len();
    assert_eq!(snapshot_bytes, 2737);
    let chunks = snapshot.chunks().unwrap();
    assert_eq!(chunks.len(), 3);

    let mut authority = AuthenticatedLoopbackAuthority::new(REALM, [SOURCE, TARGET]).unwrap();
    let (mut source_endpoint, mut target_endpoint) = authority.connect(SOURCE, TARGET, 32).unwrap();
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
    let installed = target
        .receiver()
        .state
        .learning
        .get(&game.player.id)
        .expect("snapshot learner projection");
    assert_eq!(installed.cursor, 4);
    assert_eq!(installed.interaction_cursor(), 3);
    assert_eq!(installed.mastery_graph, game.mastery);
    assert_eq!(installed.interactions, game.interactions);
    assert_eq!(installed.trust_marks, 0);

    let mut candidate = source.receiver().state.world.clone();
    let world_event = candidate
        .apply_edit_authorized(
            "builder-7",
            EditOperation::Set {
                coord: Coord::new(3, 6),
                material: MaterialId::Brick,
            },
            &[],
            source.receiver().state.governance.revision(),
        )
        .unwrap();
    let post_delta = journal.publish(SemanticEvent::World(world_event)).unwrap();
    assert_eq!(post_delta.len(), 107);
    source.receive(&post_delta).unwrap();
    source_endpoint.send_event(post_delta).unwrap();
    assert_eq!(
        target_endpoint.receive_event(&mut target).unwrap(),
        ReceiveDisposition::Applied { events: 1 }
    );
    assert_eq!(target.receiver().state, source.receiver().state);

    let counters = source_endpoint.counters();
    assert_eq!(counters.snapshot_chunk_bytes_sent, 2893);
    assert_eq!(counters.semantic_event_bytes_sent, 107);
    assert_eq!(counters.rendered_frame_bytes_sent, 0);
    println!(
        "phase21 terminal-e2e packets={packet_sizes:?} total={} snapshot-bytes={} chunks={} chunk-wire-bytes={} post-delta={} frame-floor={} rendered-frame-bytes={}",
        packet_sizes.iter().sum::<usize>(),
        snapshot_bytes,
        chunks.len(),
        counters.snapshot_chunk_bytes_sent,
        counters.semantic_event_bytes_sent,
        RAW_CELL_FRAME_FLOOR,
        counters.rendered_frame_bytes_sent
    );
}
