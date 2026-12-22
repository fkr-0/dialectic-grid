use dg_domain::Capability;
use dg_protocol::{
    decode_line, read_bounded_line, write_envelope, ClientRequest, Envelope, ServerResponse,
};
use std::{env, io::BufReader, net::TcpStream, time::Duration};

fn main() {
    if let Err(err) = run() {
        eprintln!("dg-admin: {err}");
        std::process::exit(2);
    }
}

fn run() -> Result<(), String> {
    let mut args = env::args().skip(1);
    let addr = args.next().ok_or("usage: dg-admin HOST:PORT COMMAND ...")?;
    let command = args.next().ok_or("command required")?;
    let request = match command.as_str() {
        "publish" => ClientRequest::PublishContent {
            quest_id: args.next().ok_or("publish QUEST")?,
        },
        "pull" => ClientRequest::FederationPull {
            peer_node: args.next().ok_or("pull NODE ADDR CAP [SINCE]")?,
            peer_addr: args.next().ok_or("pull NODE ADDR CAP [SINCE]")?,
            capability: parse_cap(&args.next().ok_or("pull NODE ADDR CAP [SINCE]")?)?,
            since: args
                .next()
                .unwrap_or_else(|| "0".into())
                .parse()
                .map_err(|_| "SINCE must be integer")?,
        },
        "revoke" => ClientRequest::RevokePeer {
            node_id: args.next().ok_or("revoke NODE")?,
        },
        "digest" => ClientRequest::StateDigest,
        _ => return Err("command must be publish|pull|revoke|digest".into()),
    };
    let mut stream = TcpStream::connect(&addr).map_err(|e| format!("connect {addr}: {e}"))?;
    stream
        .set_read_timeout(Some(Duration::from_secs(30)))
        .map_err(|e| e.to_string())?;
    write_envelope(&mut stream, &Envelope::new(1, request)).map_err(|e| e.to_string())?;
    let mut reader = BufReader::new(stream);
    let line = read_bounded_line(&mut reader)
        .map_err(|e| e.to_string())?
        .ok_or("server closed connection")?;
    let response = decode_line::<ServerResponse>(&line)
        .map_err(|e| e.to_string())?
        .body;
    match response {
        ServerResponse::Error { code, message } => Err(format!("server {code}: {message}")),
        other => {
            println!("{other:?}");
            Ok(())
        }
    }
}

fn parse_cap(value: &str) -> Result<Capability, String> {
    match value {
        "content" => Ok(Capability::Content),
        "presence" => Ok(Capability::Presence),
        "governance" => Ok(Capability::Governance),
        _ => Err("CAP must be content|presence|governance".into()),
    }
}
