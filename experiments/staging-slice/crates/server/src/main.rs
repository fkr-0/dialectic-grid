use dg_domain::{Capability, PeerTrust};
use dg_protocol::{
    decode_line, read_bounded_line, write_envelope, ClientRequest, Envelope, ServerResponse,
};
use dg_runtime::{persistence, RealmRuntime, SessionStart};
use std::{
    collections::BTreeSet,
    env,
    io::BufReader,
    net::{TcpListener, TcpStream},
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    thread,
    time::Duration,
};

struct Args {
    realm: String,
    listen: String,
    state: PathBuf,
    trusts: Vec<PeerTrust>,
}

fn main() {
    if let Err(err) = run() {
        eprintln!("dg-server: {err}");
        std::process::exit(2);
    }
}

fn run() -> Result<(), String> {
    let args = parse_args()?;
    let persisted = persistence::load(&args.state).map_err(|e| e.to_string())?;
    let mut runtime = match persisted {
        Some(p) => {
            if p.realm_id != args.realm {
                return Err(format!(
                    "state belongs to realm {}, not {}",
                    p.realm_id, args.realm
                ));
            }
            RealmRuntime::from_persisted(p)
        }
        None => RealmRuntime::new(&args.realm),
    };
    for trust in args.trusts {
        runtime.set_peer(trust);
    }
    persistence::save(&args.state, &runtime.persisted()).map_err(|e| e.to_string())?;
    let runtime = Arc::new(Mutex::new(runtime));
    let listener =
        TcpListener::bind(&args.listen).map_err(|e| format!("bind {}: {e}", args.listen))?;
    eprintln!(
        "dg-server realm={} listen={} state={}",
        args.realm,
        args.listen,
        args.state.display()
    );
    for incoming in listener.incoming() {
        match incoming {
            Ok(stream) => {
                let runtime = Arc::clone(&runtime);
                let state = args.state.clone();
                thread::spawn(move || {
                    if let Err(err) = handle_connection(stream, runtime, state) {
                        eprintln!("connection: {err}");
                    }
                });
            }
            Err(err) => eprintln!("accept: {err}"),
        }
    }
    Ok(())
}

fn handle_connection(
    mut stream: TcpStream,
    runtime: Arc<Mutex<RealmRuntime>>,
    state_path: PathBuf,
) -> Result<(), String> {
    stream.set_nodelay(true).map_err(|e| e.to_string())?;
    stream
        .set_read_timeout(Some(Duration::from_secs(30)))
        .map_err(|e| e.to_string())?;
    let reader_stream = stream.try_clone().map_err(|e| e.to_string())?;
    let mut reader = BufReader::new(reader_stream);
    let mut player: Option<String> = None;
    loop {
        let line = match read_bounded_line(&mut reader) {
            Ok(Some(line)) => line,
            Ok(None) => break,
            Err(err) => {
                let response = ServerResponse::Error {
                    code: "wire".into(),
                    message: err.to_string(),
                };
                let _ = write_envelope(&mut stream, &Envelope::new(0, response));
                break;
            }
        };
        let env = match decode_line::<ClientRequest>(&line) {
            Ok(env) => env,
            Err(err) => {
                let response = ServerResponse::Error {
                    code: "decode".into(),
                    message: err.to_string(),
                };
                write_envelope(&mut stream, &Envelope::new(0, response))
                    .map_err(|e| e.to_string())?;
                continue;
            }
        };
        let request_id = env.id;
        let response = dispatch(env.body, &mut player, &runtime);
        write_envelope(&mut stream, &Envelope::new(request_id, response))
            .map_err(|e| e.to_string())?;
        save_runtime(&runtime, &state_path)?;
    }
    if let Some(id) = player {
        runtime
            .lock()
            .map_err(|_| "runtime lock poisoned")?
            .disconnect(&id);
        save_runtime(&runtime, &state_path)?;
    }
    Ok(())
}

fn dispatch(
    request: ClientRequest,
    session_player: &mut Option<String>,
    runtime: &Arc<Mutex<RealmRuntime>>,
) -> ServerResponse {
    if let ClientRequest::FederationPull {
        peer_node,
        peer_addr,
        since,
        capability,
    } = request
    {
        return federation_pull(runtime, &peer_node, &peer_addr, since, capability)
            .unwrap_or_else(error_response);
    }

    let mut rt = match runtime.lock() {
        Ok(rt) => rt,
        Err(_) => return error_response("runtime lock poisoned".into()),
    };
    let result: Result<ServerResponse, String> = (|| match request {
        ClientRequest::Hello {
            player,
            resume_cursor,
        } => {
            let start = rt.hello(&player, resume_cursor)?;
            *session_player = Some(player);
            Ok(match start {
                SessionStart::Full(snapshot) => ServerResponse::Welcome { snapshot },
                SessionStart::Resumed {
                    realm_id,
                    epoch,
                    cursor,
                    deltas,
                } => ServerResponse::Resumed {
                    realm_id,
                    epoch,
                    cursor,
                    deltas,
                },
            })
        }
        ClientRequest::Move { dx, dy } => {
            let p = require_player(session_player)?;
            let delta = rt.move_player(p, dx, dy)?;
            Ok(ServerResponse::Delta {
                cursor: rt.cursor,
                delta,
            })
        }
        ClientRequest::Look => Ok(ServerResponse::Snapshot(rt.snapshot())),
        ClientRequest::Quest {
            quest_id,
            response,
            confidence,
        } => {
            let p = require_player(session_player)?;
            let result = rt.answer_quest(p, &quest_id, &response, confidence)?;
            Ok(ServerResponse::Quest {
                cursor: rt.cursor,
                result,
            })
        }
        ClientRequest::Chat { body } => {
            let p = require_player(session_player)?;
            let delta = rt.chat(p, &body)?;
            Ok(ServerResponse::Delta {
                cursor: rt.cursor,
                delta,
            })
        }
        ClientRequest::Coop {
            puzzle_id,
            contribution,
        } => {
            let p = require_player(session_player)?;
            let delta = rt.coop(p, &puzzle_id, &contribution)?;
            Ok(ServerResponse::Delta {
                cursor: rt.cursor,
                delta,
            })
        }
        ClientRequest::Propose {
            scope,
            mechanism,
            key,
            value,
            quorum_permille,
            sunset_after,
        } => {
            let p = require_player(session_player)?;
            Ok(ServerResponse::Proposal(rt.propose(
                p,
                scope,
                mechanism,
                key,
                value,
                quorum_permille,
                sunset_after,
            )?))
        }
        ClientRequest::Vote {
            proposal_id,
            choice,
        } => {
            let p = require_player(session_player)?;
            Ok(ServerResponse::Proposal(rt.vote(p, proposal_id, choice)?))
        }
        ClientRequest::Tick { steps } => {
            rt.tick(steps)?;
            Ok(ServerResponse::Snapshot(rt.snapshot()))
        }
        ClientRequest::FederationExport {
            requester_node,
            since,
            capability,
        } => {
            let events = rt.federation_export(&requester_node, since, capability)?;
            let next_cursor = events
                .iter()
                .map(|e| e.origin_cursor)
                .max()
                .unwrap_or(since);
            Ok(ServerResponse::FederationBatch {
                next_cursor,
                events,
            })
        }
        ClientRequest::PublishContent { quest_id } => {
            let event = rt.publish_content(&quest_id)?;
            Ok(ServerResponse::Ack {
                cursor: rt.cursor,
                message: format!("published {}", event.event_id),
            })
        }
        ClientRequest::RatifyFederated {
            event_id,
            quorum_permille,
        } => {
            let p = require_player(session_player)?;
            Ok(ServerResponse::Proposal(rt.ratify_federated(
                p,
                &event_id,
                quorum_permille,
            )?))
        }
        ClientRequest::RevokePeer { node_id } => {
            rt.revoke_peer(&node_id)?;
            Ok(ServerResponse::Ack {
                cursor: rt.cursor,
                message: format!("revoked {node_id}"),
            })
        }
        ClientRequest::StateDigest => Ok(ServerResponse::Digest {
            digest: rt.state_digest(),
            cursor: rt.cursor,
        }),
        ClientRequest::Shutdown => Err(
            "remote shutdown is disabled; terminate the process through local supervision".into(),
        ),
        ClientRequest::FederationPull { .. } => unreachable!("handled before lock"),
    })();
    result.unwrap_or_else(error_response)
}

fn federation_pull(
    runtime: &Arc<Mutex<RealmRuntime>>,
    peer_node: &str,
    peer_addr: &str,
    since: u64,
    capability: Capability,
) -> Result<ServerResponse, String> {
    let local_node = runtime
        .lock()
        .map_err(|_| "runtime lock poisoned")?
        .realm_id
        .clone();
    let mut stream =
        TcpStream::connect(peer_addr).map_err(|e| format!("connect peer {peer_addr}: {e}"))?;
    stream
        .set_read_timeout(Some(Duration::from_secs(15)))
        .map_err(|e| e.to_string())?;
    stream
        .set_write_timeout(Some(Duration::from_secs(15)))
        .map_err(|e| e.to_string())?;
    let request = ClientRequest::FederationExport {
        requester_node: local_node,
        since,
        capability,
    };
    write_envelope(&mut stream, &Envelope::new(1, request)).map_err(|e| e.to_string())?;
    let mut reader = BufReader::new(stream);
    let line = read_bounded_line(&mut reader)
        .map_err(|e| e.to_string())?
        .ok_or("peer closed without response")?;
    let response = decode_line::<ServerResponse>(&line)
        .map_err(|e| e.to_string())?
        .body;
    match response {
        ServerResponse::FederationBatch {
            next_cursor,
            events,
        } => {
            let imported = runtime
                .lock()
                .map_err(|_| "runtime lock poisoned")?
                .import_federated(peer_node, events)?;
            let cursor = runtime.lock().map_err(|_| "runtime lock poisoned")?.cursor;
            Ok(ServerResponse::Ack {
                cursor,
                message: format!(
                    "pulled {imported} new events from {peer_node}; peer_cursor={next_cursor}"
                ),
            })
        }
        ServerResponse::Error { message, .. } => Err(format!("peer rejected export: {message}")),
        other => Err(format!("unexpected peer response: {other:?}")),
    }
}

fn require_player(player: &Option<String>) -> Result<&str, String> {
    player
        .as_deref()
        .ok_or_else(|| "send Hello before player actions".into())
}

fn error_response(message: String) -> ServerResponse {
    ServerResponse::Error {
        code: "request".into(),
        message,
    }
}

fn save_runtime(runtime: &Arc<Mutex<RealmRuntime>>, path: &Path) -> Result<(), String> {
    let persisted = runtime
        .lock()
        .map_err(|_| "runtime lock poisoned")?
        .persisted();
    persistence::save(path, &persisted).map_err(|e| e.to_string())
}

fn parse_args() -> Result<Args, String> {
    let mut realm = None;
    let mut listen = None;
    let mut state = None;
    let mut trusts = Vec::new();
    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--realm" => realm = args.next(),
            "--listen" => listen = args.next(),
            "--state" => state = args.next().map(PathBuf::from),
            "--trust" => trusts.push(parse_trust(&args.next().ok_or("--trust requires NODE:CAPS[:gov]")?)?),
            "--help" | "-h" => return Err("usage: dg-server --realm ID --listen HOST:PORT --state FILE [--trust NODE:content+presence+governance:gov]".into()),
            other => return Err(format!("unknown argument: {other}")),
        }
    }
    Ok(Args {
        realm: realm.ok_or("--realm is required")?,
        listen: listen.ok_or("--listen is required")?,
        state: state.ok_or("--state is required")?,
        trusts,
    })
}

fn parse_trust(spec: &str) -> Result<PeerTrust, String> {
    let mut parts = spec.split(':');
    let node_id = parts
        .next()
        .filter(|s| !s.is_empty())
        .ok_or("trust node is empty")?
        .to_string();
    let caps = parts.next().ok_or("trust capabilities are required")?;
    let governance_opt_in = parts.next() == Some("gov");
    if parts.next().is_some() {
        return Err("invalid trust specification".into());
    }
    let mut capabilities = BTreeSet::new();
    for cap in caps.split('+') {
        capabilities.insert(match cap {
            "content" => Capability::Content,
            "presence" => Capability::Presence,
            "governance" => Capability::Governance,
            other => return Err(format!("unknown capability {other}")),
        });
    }
    Ok(PeerTrust {
        node_id,
        capabilities,
        revoked: false,
        governance_opt_in,
    })
}
