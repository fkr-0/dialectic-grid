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

fn add_route(lines: &mut Vec<String>, world: &World, start: Coord, target: Coord) {
    lines.extend(route(world, start, target).into_iter().map(str::to_string));
}

fn phase7_script() -> Vec<String> {
    let game = Game::starter();
    let world = &game.world;
    let registry = campaign_location(CampaignLocationId::ContractRegistry).coord;
    let harbor = campaign_location(CampaignLocationId::HarborStudyCell).coord;
    let annex = actor_definition(NamedActorId::MiraVoss).location.coord();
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
    lines.extend(
        ["institution registry exit", "talk mira"]
            .into_iter()
            .map(str::to_string),
    );
    add_route(&mut lines, world, annex, PUBLIC_KEY_LAB_COORD);
    lines.extend(
        ["talk jun", "handoff continuity", "story", "factions", "q"]
            .into_iter()
            .map(str::to_string),
    );
    lines
}

#[test]
fn public_line_terminal_exercises_reciprocal_handoff_without_emergency_entitlement() {
    let lines = phase7_script();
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
        "Jun Park has authenticated Relay-17's handoff record",
        "CREDENTIAL HANDOFF case.registry-relay-handoff-17 @ Public Key Lab",
        "authentic",
        "entitlement",
        "mechanism.reciprocal-portable-transfer",
        "CREDENTIAL HANDOFF RESOLVED: case.registry-relay-handoff-17",
        "disposition=disposition.continuity-first",
        "service-state=service.reciprocal-transfer",
        "provider-exit-exercised=true",
        "emergency-authority-ticks=0",
        "objective=act2.credential-handoff-complete events=19",
        "SIGN-OFF: local node closed cleanly.",
    ] {
        assert!(
            stdout.contains(expected),
            "missing terminal evidence {expected:?}\n--- terminal output ---\n{stdout}"
        );
    }
}
