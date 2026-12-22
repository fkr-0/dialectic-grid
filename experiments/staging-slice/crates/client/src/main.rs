use dg_domain::{
    BallotChoice, Capability, DecisionScope, GovernableKey, GovernableValue, PlayerState,
    VotingMechanism, WorldDelta, WorldSnapshot,
};
use dg_protocol::{
    decode_line, read_bounded_line, write_envelope, ClientRequest, Envelope, ServerResponse,
};
use std::{
    env, fs,
    io::{self, BufRead, BufReader, Write},
    net::TcpStream,
    path::PathBuf,
    time::Duration,
};

struct Args {
    addr: String,
    player: String,
    script: Option<PathBuf>,
    session: Option<PathBuf>,
}

struct Connection {
    writer: TcpStream,
    reader: BufReader<TcpStream>,
    next_id: u64,
}

#[derive(Clone)]
struct LocalView {
    snapshot: WorldSnapshot,
    base_rows: Vec<Vec<char>>,
}

fn main() {
    if let Err(err) = run() {
        eprintln!("dg-client: {err}");
        std::process::exit(2);
    }
}

fn run() -> Result<(), String> {
    let args = parse_args()?;
    let scripted = args.script.is_some();
    let resume_cursor = args
        .session
        .as_ref()
        .and_then(|p| fs::read_to_string(p).ok())
        .and_then(|s| s.trim().parse().ok())
        .unwrap_or(0);
    let mut conn = Connection::connect(&args.addr)?;
    let hello = conn.call(ClientRequest::Hello {
        player: args.player.clone(),
        resume_cursor,
    })?;
    let mut cursor = response_cursor(&hello).unwrap_or(resume_cursor);
    let mut view = match &hello {
        ServerResponse::Welcome { snapshot } => {
            println!(
                "WELCOME realm={} cursor={} resumed=false",
                snapshot.realm_id, snapshot.cursor
            );
            Some(LocalView::new(snapshot.clone()))
        }
        ServerResponse::Resumed {
            realm_id,
            cursor,
            deltas,
            ..
        } => {
            println!(
                "RESUMED realm={realm_id} cursor={cursor} deltas={}",
                deltas.len()
            );
            let snapshot = match conn.call(ClientRequest::Look)? {
                ServerResponse::Snapshot(snapshot) => snapshot,
                other => return Err(format!("resume look returned {other:?}")),
            };
            Some(LocalView::new(snapshot))
        }
        ServerResponse::Error { message, .. } => return Err(message.clone()),
        other => return Err(format!("unexpected hello response: {other:?}")),
    };
    persist_cursor(args.session.as_ref(), cursor)?;
    if let Some(v) = &view {
        render(v, scripted);
    }

    if let Some(script) = args.script {
        let file = fs::File::open(&script).map_err(|e| format!("{}: {e}", script.display()))?;
        for line in BufReader::new(file).lines() {
            let line = line.map_err(|e| e.to_string())?;
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            println!("COMMAND {line}");
            if line == "quit" {
                break;
            }
            execute(
                line,
                &mut conn,
                &mut view,
                &mut cursor,
                args.session.as_ref(),
                true,
            )?;
        }
    } else {
        println!("Controls: w/a/s/d move; look; chat TEXT; quest ID|CONFIDENCE|RESPONSE; coop TEXT; propose local gate; propose federated rate N; vote ID yes|no; tick N; ratify EVENT; digest; quit");
        let stdin = io::stdin();
        loop {
            print!("> ");
            io::stdout().flush().map_err(|e| e.to_string())?;
            let mut line = String::new();
            if stdin.read_line(&mut line).map_err(|e| e.to_string())? == 0 {
                break;
            }
            let line = line.trim();
            if line == "quit" {
                break;
            }
            if line.is_empty() {
                continue;
            }
            execute(
                line,
                &mut conn,
                &mut view,
                &mut cursor,
                args.session.as_ref(),
                false,
            )?;
        }
    }
    Ok(())
}

fn execute(
    line: &str,
    conn: &mut Connection,
    view: &mut Option<LocalView>,
    cursor: &mut u64,
    session: Option<&PathBuf>,
    scripted: bool,
) -> Result<(), String> {
    let request = parse_command(line)?;
    let response = conn.call(request)?;
    if let Some(c) = response_cursor(&response) {
        *cursor = c;
    }
    match &response {
        ServerResponse::Snapshot(snapshot) => {
            *view = Some(LocalView::new(snapshot.clone()));
            println!(
                "SNAPSHOT realm={} epoch={} cursor={} gate={} rate={}",
                snapshot.realm_id,
                snapshot.epoch,
                snapshot.cursor,
                snapshot.governable.public_gate_open,
                snapshot.governable.resource_rate
            );
        }
        ServerResponse::Delta { cursor, delta } => {
            if let Some(v) = view {
                v.apply(delta);
            }
            println!("DELTA cursor={cursor} {delta:?}");
        }
        ServerResponse::Quest { cursor, result } => println!(
            "QUEST cursor={cursor} id={} score={} xp={} resources={} unlock={:?} feedback={}",
            result.quest_id,
            result.score_permille,
            result.xp_awarded,
            result.resources_awarded,
            result.unlocked,
            result.feedback
        ),
        ServerResponse::Proposal(p) => println!(
            "PROPOSAL id={} scope={:?} status={:?} ballots={} eligible={} proof={:?}",
            p.id,
            p.scope,
            p.status,
            p.ballots.len(),
            p.eligible.len(),
            p.outcome_proof
        ),
        ServerResponse::Ack { cursor, message } => println!("ACK cursor={cursor} {message}"),
        ServerResponse::Digest { digest, cursor } => println!("DIGEST cursor={cursor} {digest}"),
        ServerResponse::Error { code, message } => return Err(format!("server {code}: {message}")),
        other => println!("RESPONSE {other:?}"),
    }
    persist_cursor(session, *cursor)?;
    if let Some(v) = view {
        render(v, scripted);
    }
    Ok(())
}

impl Connection {
    fn connect(addr: &str) -> Result<Self, String> {
        let writer = TcpStream::connect(addr).map_err(|e| format!("connect {addr}: {e}"))?;
        writer.set_nodelay(true).map_err(|e| e.to_string())?;
        writer
            .set_read_timeout(Some(Duration::from_secs(30)))
            .map_err(|e| e.to_string())?;
        writer
            .set_write_timeout(Some(Duration::from_secs(30)))
            .map_err(|e| e.to_string())?;
        let reader = BufReader::new(writer.try_clone().map_err(|e| e.to_string())?);
        Ok(Self {
            writer,
            reader,
            next_id: 1,
        })
    }

    fn call(&mut self, request: ClientRequest) -> Result<ServerResponse, String> {
        let id = self.next_id;
        self.next_id += 1;
        write_envelope(&mut self.writer, &Envelope::new(id, request)).map_err(|e| e.to_string())?;
        let line = read_bounded_line(&mut self.reader)
            .map_err(|e| e.to_string())?
            .ok_or("server closed connection")?;
        let env = decode_line::<ServerResponse>(&line).map_err(|e| e.to_string())?;
        if env.id != id && env.id != 0 {
            return Err(format!(
                "response id {} does not match request {id}",
                env.id
            ));
        }
        Ok(env.body)
    }
}

impl LocalView {
    fn new(snapshot: WorldSnapshot) -> Self {
        let mut base_rows: Vec<Vec<char>> = snapshot
            .rows
            .iter()
            .map(|row| row.chars().collect())
            .collect();
        for player in snapshot.players.values().filter(|p| p.connected) {
            if let Some(cell) = base_rows
                .get_mut(player.position.y as usize)
                .and_then(|r| r.get_mut(player.position.x as usize))
            {
                *cell = '.';
            }
        }
        Self {
            snapshot,
            base_rows,
        }
    }

    fn apply(&mut self, delta: &WorldDelta) {
        match delta {
            WorldDelta::PlayerJoined(player) => {
                self.snapshot
                    .players
                    .insert(player.id.clone(), player.clone());
            }
            WorldDelta::PlayerMoved { id, to, .. } => {
                if let Some(player) = self.snapshot.players.get_mut(id) {
                    player.position = *to;
                }
            }
            WorldDelta::Progression {
                id,
                xp,
                resources,
                item,
            } => {
                if let Some(player) = self.snapshot.players.get_mut(id) {
                    player.xp = *xp;
                    player.resources = *resources;
                    if let Some(item) = item {
                        player.inventory.insert(item.clone());
                    }
                }
            }
            WorldDelta::Chat(message) => {
                self.snapshot.recent_chat.push(message.clone());
                if self.snapshot.recent_chat.len() > 32 {
                    self.snapshot.recent_chat.remove(0);
                }
            }
            WorldDelta::GovernableChanged {
                key: GovernableKey::PublicGateOpen,
                value: GovernableValue::Bool(open),
            } => {
                self.snapshot.governable.public_gate_open = *open;
                if let Some(cell) = self.base_rows.get_mut(10).and_then(|r| r.get_mut(15)) {
                    *cell = if *open { '/' } else { '+' };
                }
            }
            WorldDelta::GovernableChanged {
                key: GovernableKey::ResourceRate,
                value: GovernableValue::U32(rate),
            } => self.snapshot.governable.resource_rate = *rate,
            WorldDelta::GovernableChanged {
                key: GovernableKey::ArchiveLampPeriod,
                value: GovernableValue::U32(period),
            } => self.snapshot.governable.archive_lamp_period = *period,
            _ => {}
        }
    }
}

fn render(view: &LocalView, plain: bool) {
    if !plain {
        print!("\x1b[2J\x1b[H");
    }
    println!(
        "DIALECTIC GRID :: realm={} epoch={} cursor={} gate={} rate={}",
        view.snapshot.realm_id,
        view.snapshot.epoch,
        view.snapshot.cursor,
        view.snapshot.governable.public_gate_open,
        view.snapshot.governable.resource_rate
    );
    println!("    00000000001111111111222222222233");
    println!("    01234567890123456789012345678901");
    let mut rows = view.base_rows.clone();
    for player in view.snapshot.players.values().filter(|p| p.connected) {
        if let Some(cell) = rows
            .get_mut(player.position.y as usize)
            .and_then(|r| r.get_mut(player.position.x as usize))
        {
            *cell = player.id.chars().next().unwrap_or('@').to_ascii_uppercase();
        }
    }
    for (y, row) in rows.iter().enumerate() {
        println!("MAP {y:02} {}", row.iter().collect::<String>());
    }
    let roster = view
        .snapshot
        .players
        .values()
        .map(player_summary)
        .collect::<Vec<_>>()
        .join(" | ");
    println!("PLAYERS {roster}");
}

fn player_summary(p: &PlayerState) -> String {
    format!(
        "{}@{},{} xp={} r={} online={}",
        p.id, p.position.x, p.position.y, p.xp, p.resources, p.connected
    )
}

fn response_cursor(response: &ServerResponse) -> Option<u64> {
    match response {
        ServerResponse::Welcome { snapshot } | ServerResponse::Snapshot(snapshot) => {
            Some(snapshot.cursor)
        }
        ServerResponse::Resumed { cursor, .. }
        | ServerResponse::Delta { cursor, .. }
        | ServerResponse::Quest { cursor, .. }
        | ServerResponse::Ack { cursor, .. }
        | ServerResponse::Digest { cursor, .. } => Some(*cursor),
        _ => None,
    }
}

fn persist_cursor(path: Option<&PathBuf>, cursor: u64) -> Result<(), String> {
    if let Some(path) = path {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        fs::write(path, cursor.to_string()).map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn parse_command(line: &str) -> Result<ClientRequest, String> {
    match line {
        "w" => return Ok(ClientRequest::Move { dx: 0, dy: -1 }),
        "a" => return Ok(ClientRequest::Move { dx: -1, dy: 0 }),
        "s" => return Ok(ClientRequest::Move { dx: 0, dy: 1 }),
        "d" => return Ok(ClientRequest::Move { dx: 1, dy: 0 }),
        "look" => return Ok(ClientRequest::Look),
        "digest" => return Ok(ClientRequest::StateDigest),
        _ => {}
    }
    if let Some(body) = line.strip_prefix("chat ") {
        return Ok(ClientRequest::Chat { body: body.into() });
    }
    if let Some(body) = line.strip_prefix("quest ") {
        let mut parts = body.splitn(3, '|');
        let quest_id = parts
            .next()
            .ok_or("quest needs ID|CONFIDENCE|RESPONSE")?
            .trim();
        let confidence = parts
            .next()
            .ok_or("quest needs confidence")?
            .trim()
            .parse()
            .map_err(|_| "confidence must be 0..100")?;
        let response = parts.next().ok_or("quest needs response")?.trim();
        return Ok(ClientRequest::Quest {
            quest_id: quest_id.into(),
            response: response.into(),
            confidence,
        });
    }
    if let Some(body) = line.strip_prefix("coop ") {
        return Ok(ClientRequest::Coop {
            puzzle_id: "commons-counterpoint".into(),
            contribution: body.into(),
        });
    }
    if line == "propose local gate" {
        return Ok(ClientRequest::Propose {
            scope: DecisionScope::RealmLocal,
            mechanism: VotingMechanism::SimpleMajority,
            key: GovernableKey::PublicGateOpen,
            value: GovernableValue::Bool(true),
            quorum_permille: 500,
            sunset_after: None,
        });
    }
    if let Some(rate) = line.strip_prefix("propose federated rate ") {
        return Ok(ClientRequest::Propose {
            scope: DecisionScope::Federated,
            mechanism: VotingMechanism::SimpleMajority,
            key: GovernableKey::ResourceRate,
            value: GovernableValue::U32(rate.parse().map_err(|_| "rate must be an integer")?),
            quorum_permille: 500,
            sunset_after: None,
        });
    }
    if let Some(body) = line.strip_prefix("vote ") {
        let mut p = body.split_whitespace();
        let proposal_id = p
            .next()
            .ok_or("vote ID yes|no")?
            .parse()
            .map_err(|_| "proposal id must be integer")?;
        let choice = match p.next().ok_or("vote needs choice")? {
            "yes" => BallotChoice::Yes,
            "no" => BallotChoice::No,
            "abstain" => BallotChoice::Abstain,
            _ => return Err("vote choice must be yes|no|abstain".into()),
        };
        return Ok(ClientRequest::Vote {
            proposal_id,
            choice,
        });
    }
    if let Some(n) = line.strip_prefix("tick ") {
        return Ok(ClientRequest::Tick {
            steps: n.parse().map_err(|_| "tick count must be integer")?,
        });
    }
    if let Some(event_id) = line.strip_prefix("ratify ") {
        return Ok(ClientRequest::RatifyFederated {
            event_id: event_id.into(),
            quorum_permille: 500,
        });
    }
    if let Some(quest_id) = line.strip_prefix("publish ") {
        return Ok(ClientRequest::PublishContent {
            quest_id: quest_id.into(),
        });
    }
    if let Some(node_id) = line.strip_prefix("revoke ") {
        return Ok(ClientRequest::RevokePeer {
            node_id: node_id.into(),
        });
    }
    if let Some(body) = line.strip_prefix("pull ") {
        let mut p = body.split_whitespace();
        let peer_node = p.next().ok_or("pull NODE ADDR CAP [SINCE]")?.into();
        let peer_addr = p.next().ok_or("pull NODE ADDR CAP [SINCE]")?.into();
        let capability = parse_capability(p.next().ok_or("pull needs capability")?)?;
        let since = p
            .next()
            .unwrap_or("0")
            .parse()
            .map_err(|_| "since must be integer")?;
        return Ok(ClientRequest::FederationPull {
            peer_node,
            peer_addr,
            since,
            capability,
        });
    }
    Err(format!("unknown command: {line}"))
}

fn parse_capability(s: &str) -> Result<Capability, String> {
    match s {
        "content" => Ok(Capability::Content),
        "presence" => Ok(Capability::Presence),
        "governance" => Ok(Capability::Governance),
        _ => Err("capability must be content|presence|governance".into()),
    }
}

fn parse_args() -> Result<Args, String> {
    let mut addr = None;
    let mut player = None;
    let mut script = None;
    let mut session = None;
    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--addr" => addr = args.next(),
            "--player" => player = args.next(),
            "--script" => script = args.next().map(PathBuf::from),
            "--session" => session = args.next().map(PathBuf::from),
            "--help" | "-h" => return Err(
                "usage: dg-client --addr HOST:PORT --player ID [--script FILE] [--session FILE]"
                    .into(),
            ),
            other => return Err(format!("unknown argument: {other}")),
        }
    }
    Ok(Args {
        addr: addr.ok_or("--addr is required")?,
        player: player.ok_or("--player is required")?,
        script,
        session,
    })
}
