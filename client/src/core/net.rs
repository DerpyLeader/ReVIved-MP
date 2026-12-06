//! The client's net thread (A71 overflow for B92): owns the UDP socket and Agent B's `ClientLink`,
//! and talks to the tick through two mailboxes (std channels used single-producer,
//! single-consumer). No game memory is touched here.

use std::net::SocketAddr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, TryRecvError};
use std::sync::Arc;
use std::time::{Duration, Instant};

use revived_net::proto::{Event, Packet};
use revived_net::{ClientConfig, ClientLink, LinkEvent, Socket};

use super::session::{FromNet, ToNet};

/// The net thread's loop: until `stop` is set, the link closes or the tick side hangs up.
/// `epoch` is the clock both threads count µs from. `log` gets one line per event worth one.
#[allow(clippy::too_many_arguments)]
pub fn run(
    server: SocketAddr,
    cfg: ClientConfig,
    epoch: Instant,
    to_tick: Sender<FromNet>,
    from_tick: Receiver<ToNet>,
    stop: Arc<AtomicBool>,
    log: impl Fn(String),
) {
    let now = || epoch.elapsed().as_micros() as u64;
    let bind = if server.is_ipv6() { "[::]:0" } else { "0.0.0.0:0" };
    let mut sock = match Socket::bind(bind) {
        Ok(s) => s,
        Err(e) => {
            log(format!("net: can't open a UDP socket: {e}"));
            let _ = to_tick.send(FromNet::Closed);
            return;
        }
    };
    log(format!("net: connecting to {server} as {:?}", cfg.name));
    let mut link = ClientLink::new(cfg);
    let send = |sock: &Socket, p: &Packet| {
        if let Err(e) = sock.send(p, server) {
            log(format!("net: send failed: {e}"));
        }
    };
    let mut last_clock: Option<(i64, u64)> = None;
    loop {
        if stop.load(Ordering::Relaxed) {
            send(&sock, &link.bye());
            log("net: left (shutting down)".into());
            return;
        }
        let mut events = Vec::new();
        let (out, ev) = link.poll(now());
        out.iter().for_each(|p| send(&sock, p));
        events.extend(ev);
        loop {
            match sock.recv() {
                Ok(Some((p, from))) if from == server => {
                    let (out, ev) = link.receive(p, now());
                    out.iter().for_each(|p| send(&sock, p));
                    events.extend(ev);
                }
                Ok(Some(_)) => {}
                Ok(None) => break,
                Err(e) => {
                    log(format!("net: recv error: {e}"));
                    break;
                }
            }
        }
        let mut closed = false;
        for e in events {
            let m = match e {
                LinkEvent::Joined { player_id, players } => FromNet::Joined { player_id, players },
                LinkEvent::Refused { reason, text } => {
                    closed = true;
                    FromNet::Refused { reason, text }
                }
                LinkEvent::Snapshot { server_time_us, players } => FromNet::Snapshot(
                    players
                        .into_iter()
                        .map(|p| (p.id, server_time_us.saturating_sub(p.age_ms as u64 * 1000), p.state))
                        .collect(),
                ),
                LinkEvent::Event(ev) => FromNet::Event(ev),
                LinkEvent::Closed => {
                    closed = true;
                    FromNet::Closed
                }
            };
            if to_tick.send(m).is_err() {
                return; // the tick side is gone
            }
        }
        if let Some(b) = link.clock().best() {
            if last_clock != Some((b.offset_us, b.rtt_us)) {
                last_clock = Some((b.offset_us, b.rtt_us));
                let _ = to_tick.send(FromNet::Clock { offset_us: b.offset_us, rtt_us: b.rtt_us });
            }
        }
        if closed {
            return;
        }
        loop {
            match from_tick.try_recv() {
                Ok(ToNet::State(s)) => {
                    if let Some(p) = link.send_state(s, now()) {
                        send(&sock, &p);
                    }
                }
                Ok(ToNet::Chat(text)) => link.send_event(Event::Chat { id: 0, text }),
                Ok(ToNet::Outfit(items)) => link.send_event(Event::Outfit { id: 0, items }),
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => {
                    send(&sock, &link.bye());
                    return;
                }
            }
        }
        std::thread::sleep(Duration::from_millis(2));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::mock::MockGame;
    use crate::core::session::{Phase, Session};
    use revived_net::proto::PlayerState;
    use std::sync::mpsc::channel;

    /// The client (mock game + session + net thread) against Agent B's real server and a bot-like
    /// second client, all on loopback: the bot shows up as a projected ghost, and the server sees
    /// our state.
    #[test]
    fn mock_game_sees_a_second_player_through_the_real_server() {
        let mut srv_sock = Socket::bind("127.0.0.1:0").unwrap();
        let addr = srv_sock.local_addr().unwrap();
        let mut server = revived_server::Server::new(revived_server::Config::default(), [0, 0, 1]);
        let stop = Arc::new(AtomicBool::new(false));
        let srv_stop = stop.clone();
        let srv = std::thread::spawn(move || {
            let start = Instant::now();
            let mut next_tick = 0;
            let mut max_seen = 0;
            while !srv_stop.load(Ordering::Relaxed) {
                let t = start.elapsed().as_micros() as u64;
                while let Ok(Some((p, from))) = srv_sock.recv() {
                    for (q, to) in server.handle(p, from, t) {
                        let _ = srv_sock.send(&q, to);
                    }
                }
                if t >= next_tick {
                    next_tick = t + revived_server::TICK_US;
                    for (q, to) in server.tick(t) {
                        let _ = srv_sock.send(&q, to);
                    }
                }
                max_seen = max_seen.max(server.player_count());
                std::thread::sleep(Duration::from_millis(1));
            }
            max_seen
        });
        let epoch = Instant::now();
        let cfg = |name: &str| ClientConfig { name: name.into(), password: String::new(), version: [0, 0, 1], exe_sha256: [0; 32] };
        // The "bot": a second net thread whose tick side sends a fixed state 10 m ahead of the mock player.
        let (bot_in_tx, _bot_in_rx) = channel();
        let (bot_out_tx, bot_out_rx) = channel();
        let bstop = stop.clone();
        let bot = std::thread::spawn(move || run(addr, cfg("bot"), epoch, bot_in_tx, bot_out_rx, bstop, |_| {}));
        // Our client.
        let (in_tx, in_rx) = channel();
        let (out_tx, out_rx) = channel();
        let nstop = stop.clone();
        let net = std::thread::spawn(move || run(addr, cfg("me"), epoch, in_tx, out_rx, nstop, |_| {}));
        let mut s = Session::new();
        let mut g = MockGame::new();
        let mut seen = false;
        for _ in 0..300 {
            std::thread::sleep(Duration::from_millis(10));
            let _ = bot_out_tx.send(ToNet::State(PlayerState { pos: [0.0, 10.0, 0.0], ..Default::default() }));
            while let Ok(m) = in_rx.try_recv() {
                s.on_net(m);
            }
            for m in s.tick(&mut g, epoch.elapsed().as_micros() as u64) {
                out_tx.send(m).unwrap();
            }
            if s.views.iter().any(|v| v.name == "bot" && v.screen.is_some_and(|p| (p[0] - 0.5).abs() < 0.01)) {
                seen = true;
                break;
            }
        }
        stop.store(true, Ordering::Relaxed);
        net.join().unwrap();
        bot.join().unwrap();
        let max_players = srv.join().unwrap();
        assert_eq!(s.phase, Phase::Joined);
        assert!(seen, "no ghost: {}", s.summary());
        assert_eq!(max_players, 2);
        assert!(s.states_sent > 0 && s.rtt_us.is_some());
    }
}
