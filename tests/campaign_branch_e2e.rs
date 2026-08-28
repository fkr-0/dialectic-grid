use std::collections::{BTreeMap, VecDeque};
use std::io::Write;
use std::process::{Command as ProcessCommand, Stdio};

use dialectic_grid::campaign::{
    campaign_location, CampaignLocationId, CampaignObjectiveId, CampaignState, FactionId,
    PUBLIC_KEY_LAB_COORD,
};
use dialectic_grid::campaign_content::{actor_definition, ActOneBranchId, NamedActorId};
use dialectic_grid::command::parse;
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

fn full_charter_script() -> Vec<String> {
    let game = Game::starter();
    let world = &game.world;
    let registry = campaign_location(CampaignLocationId::ContractRegistry).coord;
    let harbor = campaign_location(CampaignLocationId::HarborStudyCell).coord;
    let mira = actor_definition(NamedActorId::MiraVoss).location.coord();
    let sable = actor_definition(NamedActorId::SableQuine).location.coord();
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

    add_route(&mut lines, world, harbor, mira);
    lines.extend(
        [
            "talk mira",
            "challenge registry deny-authenticity",
            "story",
            "challenge registry separate",
        ]
        .into_iter()
        .map(str::to_string),
    );
    add_route(&mut lines, world, mira, PUBLIC_KEY_LAB_COORD);
    lines.extend(
        [
            "talk jun",
            "quest rsa",
            "answer 55 40 27 confidence=90",
            "answer public private encrypt decrypt sign verify confidence=90",
            "answer padding random oaep textbook confidence=90",
            "answer signature fingerprint trust hybrid graffiti coding confidence=90",
            "quest elgamal",
            "answer 8 confidence=90",
            "answer 10 14 confidence=90",
            "answer fresh ephemeral random reuse confidence=90",
            "answer authenticate identity ephemeral forward secrecy hybrid confidence=90",
            "quest synthesis",
            "answer signature fingerprint key distribution trust confidence=90",
            "answer authenticate identity exchange encryption confidence=90",
            "story",
            "talk jun",
        ]
        .into_iter()
        .map(str::to_string),
    );

    add_route(&mut lines, world, PUBLIC_KEY_LAB_COORD, sable);
    lines.extend(
        [
            "talk sable",
            "compact night-loop-pass",
            "compact refuse night-loop-pass",
            "branch charter",
            "branch charter",
            "story",
            "factions",
            "progress",
            "q",
        ]
        .into_iter()
        .map(str::to_string),
    );
    lines
}

fn run_in_process(lines: &[String]) -> Game {
    let mut game = Game::starter();
    for line in lines {
        let quit = game.execute(parse(line).unwrap());
        if quit {
            break;
        }
    }
    game
}

fn run_terminal(lines: &[String]) -> String {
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
        for line in lines {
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
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn fresh_terminal_completes_charter_branch_through_real_learning_authority() {
    let lines = full_charter_script();
    let output = run_terminal(&lines);
    assert!(!output.contains("\u{1b}["));
    for expected in [
        "objective=act1.reach-registry",
        "CIVIC DELTA: evidence.exception-07 presented to faction.harbor-mutual",
        "MIRA VOSS:",
        "ARGUMENT FAIL: choice.deny-authenticity",
        "objective=act1.challenge-registry-scope events=6",
        "ARGUMENT PASS: choice.separate-credential-eligibility",
        "KNOWLEDGE LOCK: Jun needs existing learning authority",
        "QUEST CLEAR: RSA Printshop",
        "QUEST CLEAR: ElGamal Rooftop Relay",
        "STAGE PASS: Authenticated exchange",
        "crypto-gate=ready; talk jun at 36,16",
        "JUN PARK: CRYPTO CIRCUIT VERIFIED learning-cursor=10",
        "SABLE QUINE:",
        "COMPACT contract.night-loop-pass [North Loop Cooperative Night Pass]",
        "COMPACT DECISION: contract.night-loop-pass=refuse",
        "ACT I COMPLETE: branch.charter-counter-compact",
        "STORY LOCK: Act I branch is already committed",
        "objective=act1.complete events=11",
        "branch=branch.charter-counter-compact",
        "unlock=unlock.voluntary-service-exchange",
        "faction.harbor-mutual trust=1200 coalition=true capacity=0",
        "faction.charter-league trust=1500 coalition=true capacity=2",
        "faction.review-bench trust=250 coalition=false capacity=1",
        "faction.meshwrights trust=500 coalition=false capacity=2",
        "PLAYER DELTA STATE: xp=1050 rep=18 insight=52 cipher-parts=12 trust-marks=2",
        "SIGN-OFF: local node closed cleanly.",
    ] {
        assert!(
            output.contains(expected),
            "missing terminal evidence {expected:?}\n--- terminal output ---\n{output}"
        );
    }

    let game = run_in_process(&lines);
    assert_eq!(
        game.campaign.current_objective(),
        CampaignObjectiveId::ActOneComplete
    );
    assert_eq!(
        game.campaign.branch(),
        Some(ActOneBranchId::CharterCounterCompact)
    );
    assert_eq!(game.campaign.events().len(), 11);
    assert_eq!(
        game.player.xp, 1_050,
        "duplicate branch command must not farm XP"
    );
    assert_eq!(game.player.reputation, 18);
    assert_eq!(game.player.resources.insight, 52);
    assert_eq!(game.player.resources.cipher_parts, 12);
    assert_eq!(game.player.resources.trust_marks, 2);
    assert_eq!(
        game.campaign
            .faction(FactionId::CharterLeague)
            .trust_basis_points,
        1_500
    );
    assert_eq!(
        CampaignState::replay(game.campaign.events()).unwrap(),
        game.campaign,
        "campaign event replay is the supported state-recovery proof",
    );
}
