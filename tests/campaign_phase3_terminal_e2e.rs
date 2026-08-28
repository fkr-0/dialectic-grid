use std::collections::{BTreeMap, VecDeque};
use std::io::Write;
use std::process::{Command as ProcessCommand, Stdio};

use dialectic_grid::campaign::{
    campaign_location, CampaignLocationId, CampaignObjectiveId, CampaignState, FactionId,
    PUBLIC_KEY_LAB_COORD,
};
use dialectic_grid::campaign_content::{
    actor_definition, ActOneBranchId, NamedActorId, PhaseThreeResolutionId, TIDEGATE_SWITCHYARD,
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

fn add_route(lines: &mut Vec<String>, world: &World, start: Coord, target: Coord) {
    lines.extend(route(world, start, target).into_iter().map(str::to_string));
}

fn full_phase_three_script() -> Vec<String> {
    let game = Game::starter();
    let world = &game.world;
    let registry = campaign_location(CampaignLocationId::ContractRegistry).coord;
    let harbor = campaign_location(CampaignLocationId::HarborStudyCell).coord;
    let mira = actor_definition(NamedActorId::MiraVoss).location.coord();
    let sable = actor_definition(NamedActorId::SableQuine).location.coord();
    let mut lines = vec!["story".to_string(), "story sites".to_string()];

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
        ["talk mira", "challenge registry separate"]
            .into_iter()
            .map(str::to_string),
    );
    add_route(&mut lines, world, mira, PUBLIC_KEY_LAB_COORD);
    lines.extend(
        [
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
            "story",
        ]
        .into_iter()
        .map(str::to_string),
    );

    add_route(&mut lines, world, sable, TIDEGATE_SWITCHYARD.coord);
    lines.extend(
        [
            "talk rafi",
            "challenge exception forged",
            "story",
            "challenge exception bounded",
            "talk tamsin",
            "talk nia",
            "settle tidegate permanent",
            "story",
            "settle tidegate reserve",
            "story",
            "factions",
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
fn fresh_public_terminal_reaches_tidegate_and_commits_one_bounded_resolution() {
    let lines = full_phase_three_script();
    let output = run_terminal(&lines);
    assert!(!output.contains("\u{1b}["));
    for expected in [
        "site.tidegate-switchyard@32,11",
        "ACT I COMPLETE: branch.charter-counter-compact",
        "objective=act1.complete events=11",
        "next=talk npc.rafi-soren at 32,11",
        "RAFI SOREN:",
        "ARGUMENT NODE dialogue.tidegate-emergency-scope",
        "EMERGENCY SCOPE FAIL: choice.unjust-means-forged",
        "objective=act2.challenge-emergency-scope events=12",
        "EMERGENCY SCOPE PASS: choice.bound-scope-sunset-appeal",
        "authenticity=valid inference=bounded material-consent=unsettled legitimacy=unsettled",
        "TAMSIN VALE:",
        "NIA CALDER:",
        "BARGAIN NODE dialogue.tidegate-relief-bargain",
        "BARGAIN FAIL: choice.permanent-emergency-control",
        "objective=act2.resolve-tidegate-bargain events=13",
        "TIDEGATE SETTLED: resolution.mutual-capacity-reserve",
        "relief-capacity=2 action-window=2 exception-ticks=0",
        "branch=branch.charter-counter-compact preserved",
        "objective=act2.tidegate-dispute-complete events=14",
        "tidegate-resolution=resolution.mutual-capacity-reserve",
        "faction.harbor-mutual trust=1200 coalition=true capacity=0",
        "faction.charter-league trust=1500 coalition=true capacity=1",
        "faction.meshwrights trust=500 coalition=false capacity=2",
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
        CampaignObjectiveId::TidegateDisputeComplete
    );
    assert_eq!(
        game.campaign.branch(),
        Some(ActOneBranchId::CharterCounterCompact)
    );
    assert_eq!(
        game.campaign.phase_three_resolution(),
        Some(PhaseThreeResolutionId::MutualCapacityReserve)
    );
    assert_eq!(game.campaign.events().len(), 14);
    assert_eq!(game.campaign.faction(FactionId::CharterLeague).capacity, 1);
    assert_eq!(game.campaign.faction(FactionId::Meshwrights).capacity, 2);
    assert_eq!(game.campaign.phase_three_relief_capacity(), 2);
    assert_eq!(game.campaign.phase_three_collective_action_window(), 2);
    assert_eq!(game.campaign.phase_three_exception_ticks(), 0);
    assert_eq!(
        CampaignState::replay(game.campaign.events()).unwrap(),
        game.campaign,
    );
}
