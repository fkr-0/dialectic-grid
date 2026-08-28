use std::collections::{BTreeMap, VecDeque};
use std::io::Write;
use std::process::{Command as ProcessCommand, Stdio};

use dialectic_grid::campaign::{
    campaign_location, CampaignLocationId, CampaignObjectiveId, CampaignState, FactionId,
    PUBLIC_KEY_LAB_COORD,
};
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

fn script() -> Vec<String> {
    let game = Game::starter();
    let registry = campaign_location(CampaignLocationId::ContractRegistry).coord;
    let cell = campaign_location(CampaignLocationId::HarborStudyCell).coord;
    let mut lines = vec!["story".to_string(), "story sites".to_string()];
    lines.extend(
        route(&game.world, game.player.pos, registry)
            .into_iter()
            .map(str::to_string),
    );
    lines.extend(
        [
            "contract access-01",
            "contract sign access-01",
            "reason signature-consent valid",
            "reason signature-consent invalid",
            "evidence",
        ]
        .into_iter()
        .map(str::to_string),
    );
    lines.extend(
        route(&game.world, registry, PUBLIC_KEY_LAB_COORD)
            .into_iter()
            .map(str::to_string),
    );
    lines.push("verify exception-07".into());
    lines.extend(
        route(&game.world, PUBLIC_KEY_LAB_COORD, cell)
            .into_iter()
            .map(str::to_string),
    );
    lines.extend(
        ["civic present exception-07", "story", "factions", "q"]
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
fn fresh_public_terminal_completes_first_campaign_contest_and_replays_semantics() {
    let lines = script();
    let output = run_terminal(&lines);
    assert!(!output.contains("\u{1b}["));
    for expected in [
        "objective=act1.reach-registry",
        "site.contract-registry@6,4",
        "CONTRACT contract.access-01 [Universal Access Covenant 01]",
        "CONTRACT SIGNED: contract.access-01 authenticity=valid consent=structurally-constrained",
        "ARGUMENT FAIL: score=0",
        "ARGUMENT PASS: claim.signature-implies-consent verdict=invalid score=100",
        "evidence.exception-07=held-unverified",
        "EVIDENCE VERIFIED: evidence.exception-07 signer=registry.notice-key fingerprint=D1-A1-EC-07 authenticity=valid",
        "CIVIC DELTA: evidence.exception-07 presented to faction.harbor-mutual",
        "objective=act1.first-contest-complete",
        "faction.harbor-mutual trust=1500 coalition=true",
        "faction.charter-league trust=0 coalition=false",
        "SIGN-OFF: local node closed cleanly.",
    ] {
        assert!(output.contains(expected), "missing terminal evidence {expected:?}");
    }

    let game = run_in_process(&lines);
    assert_eq!(
        game.campaign.current_objective(),
        CampaignObjectiveId::FirstContestComplete
    );
    assert_eq!(game.campaign.events().len(), 5);
    assert_eq!(
        game.campaign
            .faction(FactionId::HarborMutual)
            .trust_basis_points,
        1_500
    );
    assert_eq!(
        game.campaign
            .faction(FactionId::CharterLeague)
            .trust_basis_points,
        0
    );
    assert_eq!(
        CampaignState::replay(game.campaign.events()).unwrap(),
        game.campaign
    );
}
