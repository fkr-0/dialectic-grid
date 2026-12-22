use std::collections::{BTreeMap, VecDeque};
use std::io::Write;
use std::process::{Command as ProcessCommand, Stdio};

use dialectic_grid::campaign::{campaign_location, CampaignLocationId, PUBLIC_KEY_LAB_COORD};
use dialectic_grid::campaign_content::{
    actor_definition, NamedActorId, BREAKWATER_FORUM, TIDEGATE_SWITCHYARD,
};
use dialectic_grid::world::{Coord, World};
use dialectic_grid::Game;

fn route(world: &World, start: Coord, target: Coord) -> Vec<&'static str> {
    assert!(world.is_passable(start));
    assert!(world.is_passable(target));
    let mut queue = VecDeque::from([start]);
    let mut predecessor: BTreeMap<Coord, (Coord, &'static str)> = BTreeMap::new();
    predecessor.insert(start, (start, ""));
    let directions = [("w", 0, -1), ("a", -1, 0), ("d", 1, 0), ("s", 0, 1)];
    while let Some(current) = queue.pop_front() {
        if current == target {
            break;
        }
        for (command, dx, dy) in directions {
            let next = current.offset(dx, dy);
            if world.is_passable(next) && !predecessor.contains_key(&next) {
                predecessor.insert(next, (current, command));
                queue.push_back(next);
            }
        }
    }
    assert!(predecessor.contains_key(&target));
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

#[test]
fn phase21_cold_save_load_preserves_civic_synthesis_and_rejects_duplicate() {
    let save_path = std::env::temp_dir().join(format!(
        "dialectic-grid-phase21-{}-{}.save",
        std::process::id(),
        std::thread::current().name().unwrap_or("cold")
    ));
    let _ = std::fs::remove_file(&save_path);
    let path = save_path.to_str().unwrap();
    let mut script = phase21_script();
    assert_eq!(script.pop().as_deref(), Some("q"));
    script.extend([format!("save {path}"), "q".to_string()]);

    let run = |lines: Vec<String>| {
        let mut child = ProcessCommand::new(env!("CARGO_BIN_EXE_dialectic-grid"))
            .args(["--line", "--size", "500x24"])
            .env("NO_COLOR", "1")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        {
            let input = child.stdin.as_mut().unwrap();
            for line in lines {
                writeln!(input, "{line}").unwrap();
            }
        }
        let output = child.wait_with_output().unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8(output.stdout).unwrap()
    };

    let initial = run(script);
    assert!(initial.contains("SESSION SAVED:"), "{initial}");
    assert!(initial.contains("objective=act2.relay-civic-synthesis-complete events=33"));
    let restored = run(vec![
        format!("load {path}"),
        "story".into(),
        "factions".into(),
        "synthesize dissent".into(),
        "story".into(),
        "q".into(),
    ]);
    assert!(restored.contains("SESSION RESTORED:"), "{restored}");
    assert!(
        restored.contains("objective=act2.relay-civic-synthesis-complete events=33"),
        "{restored}"
    );
    // The bounded terminal status line truncates late fields of the 33-event projection.
    // The exact final objective and event count remain observable on `story`.
    assert!(
        !restored.contains("events=34"),
        "duplicate mutated campaign: {restored}"
    );
    std::fs::remove_file(save_path).unwrap();
}

fn add_route(lines: &mut Vec<String>, world: &World, start: Coord, target: Coord) {
    lines.extend(route(world, start, target).into_iter().map(str::to_string));
}

fn phase21_script() -> Vec<String> {
    let game = Game::starter();
    let world = &game.world;
    let registry = campaign_location(CampaignLocationId::ContractRegistry).coord;
    let harbor = campaign_location(CampaignLocationId::HarborStudyCell).coord;
    let annex = actor_definition(NamedActorId::MiraVoss).location.coord();
    let freehouse = actor_definition(NamedActorId::SableQuine).location.coord();
    let mut lines = vec!["story".to_string()];

    add_route(&mut lines, world, game.player.pos, registry);
    lines.extend(
        [
            "contract access-01",
            "contract sign access-01",
            "reason signature-consent invalid",
        ]
        .into_iter()
        .map(str::to_string),
    );
    add_route(&mut lines, world, registry, PUBLIC_KEY_LAB_COORD);
    lines.push("verify exception-07".into());
    add_route(&mut lines, world, PUBLIC_KEY_LAB_COORD, harbor);
    lines.push("civic present exception-07".into());

    add_route(&mut lines, world, harbor, annex);
    lines.extend(
        ["talk mira", "challenge registry separate"]
            .into_iter()
            .map(str::to_string),
    );
    add_route(&mut lines, world, annex, PUBLIC_KEY_LAB_COORD);
    lines.extend(
        [
            "quest rsa",
            "answer 55 40 27 confidence=90",
            "answer public encrypt private decrypt sign verify confidence=90",
            "answer textbook RSA random padding OAEP confidence=90",
            "answer graffiti coding signature fingerprint trust hybrid confidence=90",
            "quest elgamal",
            "answer 8 confidence=90",
            "answer 10 14 confidence=90",
            "answer fresh ephemeral random reuse confidence=90",
            "answer authenticate identity ephemeral forward secrecy hybrid confidence=90",
            "quest synthesis",
            "answer signature fingerprint key distribution trust confidence=90",
            "answer authenticate identity exchange encryption confidence=90",
            "answer ephemeral session forward secrecy long-term confidence=90",
            "answer asymmetric symmetric bulk authenticated trust key distribution confidence=90",
            "talk jun",
        ]
        .into_iter()
        .map(str::to_string),
    );

    add_route(&mut lines, world, PUBLIC_KEY_LAB_COORD, harbor);
    lines.extend(
        [
            "talk imani",
            "compact mutual-appeal-compact",
            "compact accept mutual-appeal-compact",
            "branch harbor",
        ]
        .into_iter()
        .map(str::to_string),
    );
    add_route(&mut lines, world, harbor, TIDEGATE_SWITCHYARD.coord);
    lines.extend(
        [
            "talk rafi",
            "challenge exception bounded",
            "settle tidegate reserve",
        ]
        .into_iter()
        .map(str::to_string),
    );
    add_route(
        &mut lines,
        world,
        TIDEGATE_SWITCHYARD.coord,
        BREAKWATER_FORUM.coord,
    );
    lines.extend(
        ["talk mara", "mandate breakwater audit"]
            .into_iter()
            .map(str::to_string),
    );

    add_route(
        &mut lines,
        world,
        BREAKWATER_FORUM.coord,
        PUBLIC_KEY_LAB_COORD,
    );
    lines.extend(
        [
            "quest institutional",
            "answer authenticated provenance identity legitimacy entitlement confidence=85",
            "answer signed assent consent voluntary material refusal confidence=90",
            "answer emergency necessity temporary authority sunset confidence=92",
            "answer situated agency responsibility solidarity confidence=95",
        ]
        .into_iter()
        .map(str::to_string),
    );
    add_route(&mut lines, world, PUBLIC_KEY_LAB_COORD, annex);
    lines.push("institution registry exit".into());
    add_route(&mut lines, world, annex, PUBLIC_KEY_LAB_COORD);
    lines.extend(
        ["talk jun", "handoff boundary"]
            .into_iter()
            .map(str::to_string),
    );
    add_route(
        &mut lines,
        world,
        PUBLIC_KEY_LAB_COORD,
        BREAKWATER_FORUM.coord,
    );
    lines.extend(
        ["talk mara", "hearing recovery"]
            .into_iter()
            .map(str::to_string),
    );
    add_route(&mut lines, world, BREAKWATER_FORUM.coord, annex);
    lines.extend(
        ["talk mira", "relay recover", "story"]
            .into_iter()
            .map(str::to_string),
    );
    add_route(&mut lines, world, annex, freehouse);
    lines.extend(
        ["talk sable", "counterparty rely", "story"]
            .into_iter()
            .map(str::to_string),
    );
    add_route(&mut lines, world, freehouse, harbor);
    lines.extend(
        ["talk imani", "harbor coordinate", "story"]
            .into_iter()
            .map(str::to_string),
    );
    add_route(&mut lines, world, harbor, TIDEGATE_SWITCHYARD.coord);
    lines.extend(
        [
            "talk nia",
            "interop record",
            "story",
            "talk tamsin",
            "labor record",
            "story",
        ]
        .into_iter()
        .map(str::to_string),
    );
    add_route(
        &mut lines,
        world,
        TIDEGATE_SWITCHYARD.coord,
        BREAKWATER_FORUM.coord,
    );
    lines.extend(
        ["talk mara", "public record", "story"]
            .into_iter()
            .map(str::to_string),
    );
    add_route(&mut lines, world, BREAKWATER_FORUM.coord, annex);
    lines.extend(
        ["talk mira", "docket record", "story", "factions"]
            .into_iter()
            .map(str::to_string),
    );
    add_route(&mut lines, world, annex, PUBLIC_KEY_LAB_COORD);
    lines.extend(
        ["talk jun", "notice index", "story", "factions"]
            .into_iter()
            .map(str::to_string),
    );
    add_route(&mut lines, world, PUBLIC_KEY_LAB_COORD, harbor);
    lines.extend(
        ["talk imani", "watch index", "story", "factions"]
            .into_iter()
            .map(str::to_string),
    );
    add_route(&mut lines, world, harbor, freehouse);
    lines.extend(
        ["talk sable", "annotate index", "story", "factions"]
            .into_iter()
            .map(str::to_string),
    );
    add_route(&mut lines, world, freehouse, TIDEGATE_SWITCHYARD.coord);
    lines.extend(
        ["talk rafi", "acknowledge dissent", "story", "factions"]
            .into_iter()
            .map(str::to_string),
    );
    add_route(&mut lines, world, TIDEGATE_SWITCHYARD.coord, harbor);
    lines.extend(
        ["talk imani", "answerability dissent", "story", "factions"]
            .into_iter()
            .map(str::to_string),
    );
    add_route(&mut lines, world, harbor, BREAKWATER_FORUM.coord);
    lines.extend(
        ["talk mara", "synthesize dissent", "story", "factions", "q"]
            .into_iter()
            .map(str::to_string),
    );
    lines
}

#[test]
fn breakwater_line_terminal_teaches_tidegate_closure_dissent_without_new_authority() {
    let lines = phase21_script();
    let mut child = ProcessCommand::new(env!("CARGO_BIN_EXE_dialectic-grid"))
        .args(["--line", "--size", "500x24"])
        .env("NO_COLOR", "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    {
        let stdin = child.stdin.as_mut().unwrap();
        for line in &lines {
            writeln!(stdin, "{line}").unwrap();
        }
    }
    let output = child.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.stderr.is_empty());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(!stdout.contains("\u{1b}["));
    for expected in [
        "INSTITUTIONAL BRANCH COMMITTED: choice.reciprocal-credential-exit",
        "CREDENTIAL HANDOFF RESOLVED: case.registry-relay-handoff-17",
        "disposition=disposition.authority-boundary-first",
        "service-state=service.exited-pending-terms",
        "provider-exit-exercised=true",
        "ACCOUNTABILITY HEARING hearing.relay-17-accountability",
        "service.exited-pending-terms",
        "ACCOUNTABILITY HEARING RESOLVED: hearing.relay-17-accountability",
        "remedy=remedy.recovery-and-close",
        "prior-service=service.exited-pending-terms",
        "aftermath-service=service.durable-closure",
        "recovery-state=recovery.durable-closure",
        "emergency-authority-ticks=0",
        "RELAY-17 IMPLEMENTATION DAY case.relay-17-implementation-day",
        "operation.recover-export",
        "RELAY-17 IMPLEMENTATION COMPLETE: case.relay-17-implementation-day",
        "operation=operation.recover-export",
        "artifact=artifact.relay-17-final-closure-record",
        "leaving service inactive",
        "objective=act2.relay-implementation-complete events=21",
        "RELAY-17 COUNTERPARTY RELIANCE case.relay-17-charter-freehouse-reliance",
        "phase9-artifact=artifact.relay-17-final-closure-record",
        "COUNTERPARTY RELIANCE RESOLVED: case.relay-17-charter-freehouse-reliance",
        "response=response.rely-within-scope",
        "acknowledgment-artifact=artifact.charter-freehouse-relay-17-closure-ack",
        "aftermath-service=service.durable-closure",
        "recovery-state=recovery.durable-closure",
        "counterparty-capacity-remaining=0",
        "refusal-or-exit-observed=true",
        "objective=act2.relay-counterparty-reliance-complete events=22",
        "RELAY-17 HARBOR DOWNSTREAM OBLIGATION case.relay-17-harbor-downstream-obligation",
        "phase10-response=response.rely-within-scope",
        "phase10-artifact=artifact.charter-freehouse-relay-17-closure-ack",
        "operation.harbor-coordinate-handoff",
        "HARBOR DOWNSTREAM OBLIGATION COMPLETE: case.relay-17-harbor-downstream-obligation",
        "operation=operation.harbor-coordinate-handoff",
        "local-artifact=artifact.harbor-relay-17-closure-handoff",
        "aftermath-service=service.durable-closure",
        "recovery-state=recovery.durable-closure",
        "harbor-coordination-capacity-remaining=0",
        "refusal-or-reroute-observed=true",
        "emergency-authority-ticks=0",
        "objective=act2.relay-downstream-obligation-complete events=23",
        "RELAY-17 TIDEGATE CIVIC SETTLEMENT case.relay-17-tidegate-civic-settlement",
        "Nia Calder 32,11",
        "operation.tidegate-record-outcome",
        "TIDEGATE CIVIC SETTLEMENT COMPLETE: case.relay-17-tidegate-civic-settlement",
        "operation=operation.tidegate-record-outcome",
        "phase11-operation=operation.harbor-coordinate-handoff",
        "phase11-artifact=artifact.harbor-relay-17-closure-handoff",
        "local-artifact=artifact.tidegate-relay-17-durable-closure-record",
        "nonfulfillment-or-nonservice-observed=true",
        "emergency-authority-ticks=0",
        "objective=act2.relay-civic-settlement-complete events=24",
        "RELAY-17 TIDEGATE LABOR SETTLEMENT case.relay-17-tidegate-shift-settlement",
        "Tamsin Vale 32,11",
        "operation.tidegate-record-load-observation",
        "TIDEGATE LABOR SETTLEMENT COMPLETE: case.relay-17-tidegate-shift-settlement",
        "operation=operation.tidegate-record-load-observation",
        "phase12-operation=operation.tidegate-record-outcome",
        "phase12-artifact=artifact.tidegate-relay-17-durable-closure-record",
        "local-artifact=artifact.tidegate-labor-durable-closure-load-observation",
        "relief-loading-capacity-remaining=2",
        "labor-duty-completed=false",
        "unresolved-load-observed=true",
        "objective=act2.relay-labor-settlement-complete events=25",
        "RELAY-17 BREAKWATER PUBLIC RESOURCE case.relay-17-breakwater-public-resource",
        "Mara Keene 24,14",
        "operation.breakwater-record-queue-observation",
        "BREAKWATER PUBLIC RESOURCE COMPLETE: case.relay-17-breakwater-public-resource",
        "operation=operation.breakwater-record-queue-observation",
        "civic-actor=npc.mara-keene",
        "phase13-operation=operation.tidegate-record-load-observation",
        "phase13-artifact=artifact.tidegate-labor-durable-closure-load-observation",
        "local-artifact=artifact.breakwater-durable-closure-queue-observation",
        "review-bench-capacity-remaining=1",
        "public-allocation-completed=false",
        "public-accountability-observed=true",
        "labor-duty-completed=false",
        "unresolved-load-observed=true",
        "objective=act2.relay-public-resource-complete events=26",
        "RELAY-17 REGISTRY CIVIC DOCKET case.relay-17-registry-civic-docket",
        "Mira Voss 40,4",
        "operation.registry-record-accountability-docket",
        "REGISTRY CIVIC DOCKET COMPLETE: case.relay-17-registry-civic-docket",
        "operation=operation.registry-record-accountability-docket",
        "registry-actor=npc.mira-voss",
        "phase14-operation=operation.breakwater-record-queue-observation",
        "phase14-artifact=artifact.breakwater-durable-closure-queue-observation",
        "local-artifact=artifact.registry-durable-closure-accountability-docket",
        "review-bench-capacity-remaining=1",
        "civic-review-admitted=false",
        "civic-accountability-recorded=true",
        "public-allocation-completed=false",
        "public-accountability-observed=true",
        "objective=act2.relay-civic-docket-complete events=27",
        "RELAY-17 PUBLIC KEY LAB CIVIC NOTICE case.relay-17-public-key-lab-audit-index",
        "Jun Park 36,16",
        "operation.public-key-lab-publish-accountability-index",
        "PUBLIC KEY LAB CIVIC NOTICE COMPLETE: case.relay-17-public-key-lab-audit-index",
        "public-actor=npc.jun-park",
        "phase15-operation=operation.registry-record-accountability-docket",
        "phase15-artifact=artifact.registry-durable-closure-accountability-docket",
        "local-artifact=artifact.public-key-lab-durable-closure-accountability-index",
        "review-bench-capacity-remaining=1",
        "civic-review-admitted=false",
        "civic-accountability-recorded=true",
        "objective=act2.relay-public-notice-complete events=28",
        "RELAY-17 HARBOR CIVIC WATCH case.relay-17-harbor-civic-watch-bulletin",
        "Imani Cross 18,10",
        "operation.harbor-mirror-accountability-watch-bulletin",
        "HARBOR CIVIC WATCH COMPLETE: case.relay-17-harbor-civic-watch-bulletin",
        "civic-actor=npc.imani-cross",
        "phase16-operation=operation.public-key-lab-publish-accountability-index",
        "phase16-artifact=artifact.public-key-lab-durable-closure-accountability-index",
        "local-artifact=artifact.harbor-durable-closure-accountability-watch-bulletin",
        "review-watch-completed=false",
        "accountability-watch-completed=true",
        "civic-readership-visible=true",
        "review-bench-capacity-remaining=1",
        "harbor-coordination-capacity-remaining=0",
        "emergency-authority-ticks=0",
        "objective=act2.relay-civic-watch-complete events=29",
        "RELAY-17 CHARTER PUBLIC ANNOTATION case.relay-17-charter-freehouse-public-annotation",
        "Sable Quine 28,10",
        "operation.charter-freehouse-annotate-accountability-watch-bulletin",
        "CHARTER PUBLIC ANNOTATION COMPLETE: case.relay-17-charter-freehouse-public-annotation",
        "annotation-actor=npc.sable-quine",
        "phase17-operation=operation.harbor-mirror-accountability-watch-bulletin",
        "phase17-artifact=artifact.harbor-durable-closure-accountability-watch-bulletin",
        "local-artifact=artifact.charter-freehouse-durable-closure-accountability-public-annotation",
        "objective=act2.relay-cross-tendency-annotation-complete events=30",
        "RELAY-17 TIDEGATE PUBLIC REASONING case.relay-17-tidegate-public-reasoning-register",
        "Rafi Soren 32,11",
        "operation.tidegate-register-accountability-dissent",
        "TIDEGATE PUBLIC REASONING COMPLETE: case.relay-17-tidegate-public-reasoning-register",
        "reasoning-actor=npc.rafi-soren",
        "phase18-operation=operation.charter-freehouse-annotate-accountability-watch-bulletin",
        "local-artifact=artifact.tidegate-durable-closure-accountability-dissent-register",
        "review-contestability-acknowledged=false",
        "accountability-dissent-registered=true",
        "public-reasoning-visible=true",
        "objective=act2.relay-public-reasoning-acknowledgment-complete events=31",
        "RELAY-17 HARBOR PUBLIC ANSWERABILITY case.relay-17-harbor-public-answerability-response",
        "operation.harbor-preserve-dissent-civic-memory",
        "HARBOR PUBLIC ANSWERABILITY COMPLETE: case.relay-17-harbor-public-answerability-response",
        "response-actor=npc.imani-cross",
        "phase19-artifact=artifact.tidegate-durable-closure-accountability-dissent-register",
        "local-artifact=artifact.harbor-durable-closure-accountability-civic-memory",
        "review-answerability-replied=false",
        "dissent-civic-memory-recorded=true",
        "public-answerability-visible=true",
        "objective=act2.relay-public-answerability-complete events=32",
        "RELAY-17 BREAKWATER CIVIC SYNTHESIS case.relay-17-breakwater-civic-synthesis-record",
        "Mara Keene 24,14",
        "operation.breakwater-contextualize-dissent-civic-memory",
        "BREAKWATER CIVIC SYNTHESIS COMPLETE: case.relay-17-breakwater-civic-synthesis-record",
        "synthesis-actor=npc.mara-keene",
        "phase20-artifact=artifact.harbor-durable-closure-accountability-civic-memory",
        "local-artifact=artifact.breakwater-durable-closure-accountability-civic-context",
        "review-answerability-synthesized=false",
        "dissent-context-taught=true",
        "public-civic-synthesis-visible=true",
        "objective=act2.relay-civic-synthesis-complete events=33",
        "SIGN-OFF: local node closed cleanly.",
    ] {
        assert!(
            stdout.contains(expected),
            "missing terminal evidence {expected:?}\n--- terminal output ---\n{stdout}"
        );
    }
}
