//! revived-bot: a fake player that replays a recorded path, for one-PC tests. Owner: Agent B (B91).
//!
//! ```text
//! revived-bot [--server 127.0.0.1:7777] [--name bot] [--password PW] [--path FILE]
//!             [--circle X,Y,Z] [--offset X,Y,Z] [--exe-sha256 HEX] [--seconds N] [--chat TEXT]
//! ```
//! `--path` replays a path file (format in revived-net `path`: `t x y z heading move [veh…]`),
//! looping. Without it the bot walks a 10 m circle round `--circle` (default 0,0,0).
//! `--exe-sha256` is the larp.exe hash to present when the server has a build check.
//! `--seconds` stops after N seconds (0 = run until killed). `--chat` says TEXT once joined.
//! Logs go to stdout. Exit code 0 on a clean stop, 3 if refused, 4 if the server went silent.

use std::net::{SocketAddr, ToSocketAddrs};
use std::process::ExitCode;
use std::time::{Duration, Instant};

use revived_net::path::Path;
use revived_net::proto::{parse_hex32, Event};
use revived_net::{ClientConfig, ClientLink, LinkEvent, Socket};

const USAGE: &str = "usage: revived-bot [--server HOST:PORT] [--name NAME] [--password PW] [--path FILE] \
[--circle X,Y,Z] [--offset X,Y,Z] [--exe-sha256 HEX] [--seconds N] [--chat TEXT]";
const SEND_EVERY_US: u64 = 50_000;

struct Args {
    server: SocketAddr,
    name: String,
    password: String,
    path: Path,
    exe: [u8; 32],
    seconds: f64,
    chat: Option<String>,
}

fn xyz(s: &str) -> Result<[f64; 3], String> {
    let v: Vec<f64> = s.split(',').map(|x| x.trim().parse::<f64>()).collect::<Result<_, _>>().map_err(|_| format!("{s:?}: expected X,Y,Z"))?;
    v.try_into().map_err(|_| format!("{s:?}: expected X,Y,Z"))
}

fn parse_args(argv: &[String]) -> Result<Args, String> {
    let mut server = "127.0.0.1:7777".to_string();
    let (mut name, mut password) = ("bot".to_string(), String::new());
    let (mut path_file, mut circle, mut offset) = (None, [0.0; 3], [0.0; 3]);
    let (mut exe, mut seconds, mut chat) = ([0u8; 32], 0.0, None);
    let mut i = 0;
    while i < argv.len() {
        let flag = argv[i].as_str();
        if flag == "-h" || flag == "--help" {
            return Err(USAGE.into());
        }
        let v = argv.get(i + 1).ok_or(format!("{flag} needs a value\n{USAGE}"))?.clone();
        match flag {
            "--server" => server = v,
            "--name" => name = v,
            "--password" => password = v,
            "--path" => path_file = Some(v),
            "--circle" => circle = xyz(&v)?,
            "--offset" => offset = xyz(&v)?,
            "--exe-sha256" => exe = parse_hex32(&v).ok_or("--exe-sha256: expected 64 hex digits")?,
            "--seconds" => seconds = v.parse().map_err(|_| format!("--seconds: {v:?} is not a number"))?,
            "--chat" => chat = Some(v),
            _ => return Err(format!("unknown argument {flag:?}\n{USAGE}")),
        }
        i += 2;
    }
    let server = server.to_socket_addrs().map_err(|e| format!("--server {server}: {e}"))?.next().ok_or("--server: no address")?;
    let mut path = match path_file {
        Some(f) => {
            let text = std::fs::read_to_string(&f).map_err(|e| format!("can't read {f}: {e}"))?;
            Path::parse(&text).map_err(|e| format!("{f}: {e}"))?
        }
        None => Path::circle(circle, 10.0, 1.5),
    };
    path.offset(offset);
    Ok(Args { server, name, password, path, exe, seconds, chat })
}

fn version() -> [u16; 3] {
    let v: Vec<u16> = env!("CARGO_PKG_VERSION").split('.').map(|x| x.parse().unwrap_or(0)).collect();
    [v[0], v[1], v[2]]
}

fn main() -> ExitCode {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    let args = match parse_args(&argv) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
    };
    let bind = if args.server.is_ipv6() { "[::]:0" } else { "0.0.0.0:0" };
    let mut sock = match Socket::bind(bind) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("can't open a udp socket: {e}");
            return ExitCode::from(1);
        }
    };
    let start = Instant::now();
    let now_us = || start.elapsed().as_micros() as u64;
    let log = |msg: String| println!("[{:9.3}] {msg}", start.elapsed().as_secs_f64());
    log(format!(
        "revived-bot {} as {:?} -> {} ({} keyframes, {:.1} s loop)",
        env!("CARGO_PKG_VERSION"),
        args.name,
        args.server,
        args.path.len(),
        args.path.duration()
    ));
    let mut link = ClientLink::new(ClientConfig {
        name: args.name.clone(),
        password: args.password.clone(),
        version: version(),
        exe_sha256: args.exe,
    });
    let send = |sock: &Socket, p: &revived_net::proto::Packet| {
        if let Err(e) = sock.send(p, args.server) {
            println!("[{:9.3}] send failed: {e}", start.elapsed().as_secs_f64());
        }
    };
    let mut joined_at: Option<u64> = None;
    let mut next_send = 0u64;
    let mut next_status = 5_000_000u64;
    let mut snaps = 0u64;
    let mut others = 0usize;
    let code = loop {
        let t = now_us();
        if args.seconds > 0.0 && t as f64 / 1e6 >= args.seconds {
            send(&sock, &link.bye());
            log("done (--seconds reached)".into());
            break ExitCode::SUCCESS;
        }
        let mut events = Vec::new();
        let (out, ev) = link.poll(t);
        out.iter().for_each(|p| send(&sock, p));
        events.extend(ev);
        loop {
            match sock.recv() {
                Ok(Some((p, from))) if from == args.server => {
                    let (out, ev) = link.receive(p, now_us());
                    out.iter().for_each(|p| send(&sock, p));
                    events.extend(ev);
                }
                Ok(Some(_)) => {}
                Ok(None) => break,
                Err(e) => {
                    log(format!("recv error: {e}"));
                    break;
                }
            }
        }
        let mut stop = None;
        for e in events {
            match e {
                LinkEvent::Joined { player_id, players } => {
                    joined_at = Some(now_us());
                    log(format!("joined as #{player_id}; already in: {players:?}"));
                    if let Some(text) = &args.chat {
                        link.send_event(Event::Chat { id: 0, text: text.clone() });
                    }
                }
                LinkEvent::Refused { reason, text } => {
                    log(format!("refused: {reason:?}: {text}"));
                    stop = Some(ExitCode::from(3));
                }
                LinkEvent::Snapshot { players, .. } => {
                    snaps += 1;
                    others = players.len();
                }
                LinkEvent::Event(ev) => log(format!("event: {ev:?}")),
                LinkEvent::Closed => {
                    log("server closed the session or went silent".into());
                    stop = Some(ExitCode::from(4));
                }
            }
        }
        if let Some(c) = stop {
            break c;
        }
        if let Some(j) = joined_at {
            let t = now_us();
            if t >= next_send {
                next_send = t + SEND_EVERY_US;
                let state = args.path.sample((t - j) as f64 / 1e6);
                if let Some(p) = link.send_state(state, t) {
                    send(&sock, &p);
                }
            }
            if t >= next_status {
                next_status = t + 5_000_000;
                let s = args.path.sample((t - j) as f64 / 1e6);
                let rtt = link.clock().best().map(|s| format!("{:.1} ms", s.rtt_us as f64 / 1000.0)).unwrap_or("-".into());
                log(format!(
                    "at ({:.1}, {:.1}, {:.1}); {snaps} snapshots, {others} others, rtt {rtt}, {} packets unacked",
                    s.pos[0],
                    s.pos[1],
                    s.pos[2],
                    link.conn().stats.sent.saturating_sub(link.conn().stats.acked)
                ));
            }
        }
        std::thread::sleep(Duration::from_millis(2));
    };
    code
}
