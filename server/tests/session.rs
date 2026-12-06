//! Server + ClientLinks with no sockets: handshake, password, build and version checks, relay,
//! chat, leave and timeout, over a link that can drop packets.

use std::net::SocketAddr;

use revived_net::proto::{Event, Packet, PlayerState, RefuseReason};
use revived_net::{ClientConfig, ClientLink, LinkEvent, LinkState};
use revived_server::{Config, Server, TICK_US};

const V: [u16; 3] = [0, 0, 1];

fn addr(n: u16) -> SocketAddr {
    SocketAddr::from(([127, 0, 0, 1], 40000 + n))
}

fn cfg(name: &str, password: &str) -> ClientConfig {
    ClientConfig { name: name.into(), password: password.into(), version: V, exe_sha256: [7; 32] }
}

struct Client {
    link: ClientLink,
    addr: SocketAddr,
    events: Vec<LinkEvent>,
    /// Drop every packet to or from this client while set.
    cut: bool,
}

struct World {
    server: Server,
    clients: Vec<Client>,
    now: u64,
    /// Packets in flight: (to client index or None = server, from, packet).
    wire: Vec<(Option<usize>, SocketAddr, Packet)>,
    /// Chance of dropping each packet, both ways.
    loss: f64,
    rng: u64,
}

impl World {
    fn new(c: Config) -> Self {
        Self { server: Server::new(c, V), clients: Vec::new(), now: 1_000_000, wire: Vec::new(), loss: 0.0, rng: 0x9E37_79B9_7F4A_7C15 }
    }

    fn add(&mut self, c: ClientConfig) -> usize {
        let n = self.clients.len();
        self.clients.push(Client { link: ClientLink::new(c), addr: addr(n as u16), events: Vec::new(), cut: false });
        n
    }

    fn put(&mut self, to: Option<usize>, from: SocketAddr, p: Packet) {
        // xorshift, deterministic so a failure reproduces.
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 7;
        self.rng ^= self.rng << 17;
        if ((self.rng % 1_000_000) as f64) < self.loss * 1e6 {
            return;
        }
        // Every packet goes through a real encode/decode.
        let p = Packet::decode(&p.encode().unwrap()).unwrap();
        self.wire.push((to, from, p));
    }

    fn deliver(&mut self) {
        while !self.wire.is_empty() {
            let batch = std::mem::take(&mut self.wire);
            for (to, from, p) in batch {
                match to {
                    None => {
                        let ci = self.clients.iter().position(|c| c.addr == from).unwrap();
                        if self.clients[ci].cut {
                            continue;
                        }
                        for (q, a) in self.server.handle(p, from, self.now) {
                            let ci = self.clients.iter().position(|c| c.addr == a).unwrap();
                            let sa = addr(999);
                            self.put(Some(ci), sa, q);
                        }
                    }
                    Some(ci) => {
                        if self.clients[ci].cut {
                            continue;
                        }
                        let (out, evs) = self.clients[ci].link.receive(p, self.now);
                        self.clients[ci].events.extend(evs);
                        let a = self.clients[ci].addr;
                        for q in out {
                            self.put(None, a, q);
                        }
                    }
                }
            }
        }
    }

    /// One 50 ms step: clients poll and send state, server ticks.
    fn step(&mut self, state_of: impl Fn(usize, u64) -> Option<PlayerState>) {
        self.now += TICK_US;
        for ci in 0..self.clients.len() {
            let (out, ev) = self.clients[ci].link.poll(self.now);
            self.clients[ci].events.extend(ev);
            let a = self.clients[ci].addr;
            for q in out {
                self.put(None, a, q);
            }
            if let Some(s) = state_of(ci, self.now) {
                if let Some(q) = self.clients[ci].link.send_state(s, self.now) {
                    self.put(None, a, q);
                }
            }
        }
        self.deliver();
        let out = self.server.tick(self.now);
        for (q, a) in out {
            let ci = self.clients.iter().position(|c| c.addr == a).unwrap();
            self.put(Some(ci), addr(999), q);
        }
        self.deliver();
    }

    fn run(&mut self, steps: usize) {
        for _ in 0..steps {
            self.step(|ci, t| Some(walker(ci, t)));
        }
    }
}

fn walker(ci: usize, t: u64) -> PlayerState {
    PlayerState { pos: [ci as f64 * 100.0 + t as f64 / 1e6, 0.0, 10.0], ..Default::default() }
}

fn snapshots(c: &Client) -> Vec<&LinkEvent> {
    c.events.iter().filter(|e| matches!(e, LinkEvent::Snapshot { .. })).collect()
}

fn chat(c: &Client) -> Vec<(u8, String)> {
    c.events
        .iter()
        .filter_map(|e| match e {
            LinkEvent::Event(Event::Chat { id, text }) => Some((*id, text.clone())),
            _ => None,
        })
        .collect()
}

#[test]
fn two_players_join_and_see_each_other() {
    let mut w = World::new(Config { motd: "hello".into(), ..Config::default() });
    let a = w.add(cfg("alice", ""));
    let b = w.add(cfg("bob", ""));
    w.run(20);
    assert_eq!(w.clients[a].link.player_id(), Some(1));
    assert_eq!(w.clients[b].link.player_id(), Some(2));
    assert_eq!(w.server.player_count(), 2);
    assert!(w.clients[a].link.clock().best().is_some(), "Ping/Pong ran");
    // Each sees only the other, at its newest position, with a small age.
    let LinkEvent::Snapshot { players, .. } = snapshots(&w.clients[a]).last().unwrap() else { unreachable!() };
    assert_eq!(players.len(), 1);
    assert_eq!(players[0].id, 2);
    assert!(players[0].state.pos[0] > 100.0);
    assert!(players[0].age_ms <= 50);
    // alice heard bob join; motd arrived as chat from id 0.
    assert!(w.clients[a].events.contains(&LinkEvent::Event(Event::Join { id: 2, name: "bob".into() })));
    assert_eq!(chat(&w.clients[b])[0], (0, "hello".into()));
    assert!(w.clients[b].events.iter().any(|e| matches!(e, LinkEvent::Event(Event::Clock { .. }))));
    // bob already knew alice from his Welcome.
    assert!(matches!(&w.clients[b].events[0], LinkEvent::Joined { player_id: 2, players } if players == &vec![(1, "alice".to_string())]));
}

#[test]
fn password_challenge_and_refusal() {
    let mut w = World::new(Config { password: "s3cret".into(), ..Config::default() });
    let good = w.add(cfg("good", "s3cret"));
    let bad = w.add(cfg("bad", "guess"));
    w.run(10);
    assert!(w.clients[good].link.player_id().is_some());
    assert_eq!(
        w.clients[bad].link.state(),
        &LinkState::Refused { reason: RefuseReason::Password, text: "wrong password".into() }
    );
    assert_eq!(w.server.player_count(), 1);
}

#[test]
fn version_build_full_and_name_checks() {
    let mut want = [0u8; 32];
    want[0] = 1;
    let mut w = World::new(Config { exe_sha256: Some(want), max_players: 2, ..Config::default() });
    let wrong_build = w.add(cfg("a", ""));
    let wrong_ver = w.add(ClientConfig { version: [0, 1, 0], exe_sha256: want, ..cfg("b", "") });
    let ok1 = w.add(ClientConfig { exe_sha256: want, ..cfg("c", "") });
    let same_name = w.add(ClientConfig { exe_sha256: want, ..cfg("C", "") });
    w.run(5);
    let ok2 = w.add(ClientConfig { exe_sha256: want, version: [0, 0, 9], ..cfg("d", "") });
    w.run(5);
    let full = w.add(ClientConfig { exe_sha256: want, ..cfg("e", "") });
    w.run(5);
    let reason = |i: usize| match w.clients[i].link.state() {
        LinkState::Refused { reason, .. } => Some(*reason),
        _ => None,
    };
    assert_eq!(reason(wrong_build), Some(RefuseReason::WrongBuild));
    assert_eq!(reason(wrong_ver), Some(RefuseReason::WrongVersion));
    assert_eq!(reason(same_name), Some(RefuseReason::NameTaken));
    assert!(w.clients[ok1].link.player_id().is_some());
    assert!(w.clients[ok2].link.player_id().is_some(), "patch version may differ");
    assert_eq!(reason(full), Some(RefuseReason::Full));
}

#[test]
fn chat_relays_with_the_sender_id() {
    let mut w = World::new(Config::default());
    let a = w.add(cfg("alice", ""));
    let b = w.add(cfg("bob", ""));
    w.run(5);
    w.clients[a].link.send_event(Event::Chat { id: 99, text: "hi bob".into() });
    w.run(5);
    assert_eq!(chat(&w.clients[b]), vec![(1, "hi bob".to_string())], "id is the server's, not the sender's claim");
    assert!(chat(&w.clients[a]).is_empty(), "not echoed back");
}

#[test]
fn bye_and_timeout_send_leave() {
    let mut w = World::new(Config::default());
    let a = w.add(cfg("alice", ""));
    let b = w.add(cfg("bob", ""));
    let c = w.add(cfg("carol", ""));
    w.run(5);
    let bye = w.clients[b].link.bye();
    let from = w.clients[b].addr;
    w.put(None, from, bye);
    w.deliver();
    w.run(2);
    assert!(w.clients[a].events.contains(&LinkEvent::Event(Event::Leave { id: 2 })));
    w.clients[c].cut = true;
    w.run(10_000_000 / TICK_US as usize + 2);
    assert!(w.clients[a].events.contains(&LinkEvent::Event(Event::Leave { id: 3 })));
    assert_eq!(w.server.player_names(), vec![(1, "alice".to_string())]);
    // carol's side gives up on the silent server too.
    assert_eq!(w.clients[c].link.state(), &LinkState::Closed);
}

#[test]
fn joins_and_chat_survive_packet_loss() {
    for seed in 1..=20u64 {
        let mut w = World::new(Config { password: "pw".into(), ..Config::default() });
        w.loss = 0.3; // both ways, Challenge and Welcome included
        w.rng ^= seed.wrapping_mul(0x2545_F491_4F6C_DD1D);
        let a = w.add(cfg("alice", "pw"));
        let b = w.add(cfg("bob", "pw"));
        // Hello is resent every 500 ms and a join takes two round trips: 8 s is plenty at 30 %.
        w.run(160);
        assert!(w.clients[a].link.player_id().is_some(), "seed {seed}");
        assert!(w.clients[b].link.player_id().is_some(), "seed {seed}");
        for i in 0..10 {
            w.clients[a].link.send_event(Event::Chat { id: 0, text: format!("m{i}") });
        }
        w.run(60);
        let alice = w.clients[a].link.player_id().unwrap();
        let got: Vec<String> = chat(&w.clients[b]).into_iter().filter(|(id, _)| *id == alice).map(|(_, t)| t).collect();
        assert_eq!(got, (0..10).map(|i| format!("m{i}")).collect::<Vec<_>>(), "seed {seed}: exactly once, in order");
        assert!(snapshots(&w.clients[b]).len() > 20, "seed {seed}");
    }
}

#[test]
fn restarted_client_rejoins_a_password_server() {
    let mut w = World::new(Config { password: "pw".into(), ..Config::default() });
    let a = w.add(cfg("alice", "pw"));
    w.run(5);
    w.clients[a].link = ClientLink::new(cfg("alice", "pw"));
    w.run(5);
    assert_eq!(w.clients[a].link.player_id(), Some(1));
    w.clients[a].link = ClientLink::new(cfg("alice", "nope"));
    w.run(5);
    assert!(matches!(w.clients[a].link.state(), LinkState::Refused { reason: RefuseReason::Password, .. }));
}

#[test]
fn rejoin_from_the_same_address_keeps_the_id() {
    let mut w = World::new(Config::default());
    let a = w.add(cfg("alice", ""));
    w.run(5);
    // The client restarts on the same port: new link, seq from 0 again.
    w.clients[a].link = ClientLink::new(cfg("alice", ""));
    w.clients[a].events.clear();
    w.run(5);
    assert_eq!(w.clients[a].link.player_id(), Some(1));
    assert_eq!(w.server.player_count(), 1);
    assert!(snapshots(&w.clients[a]).len() >= 4, "new link's packets are not taken for stale ones");
}

#[test]
fn a_late_hello_starts_a_new_session_and_the_client_follows() {
    let mut w = World::new(Config::default());
    let a = w.add(cfg("alice", ""));
    let b = w.add(cfg("bob", ""));
    w.run(5);
    let session = w.clients[a].link.conn().session;
    // A copy of alice's first Hello, delayed in the network, turns up now.
    let late = revived_net::raw(revived_net::proto::Message::Hello {
        name: "alice".into(),
        password_hash: [0; 32],
        version: V,
        exe_sha256: [7; 32],
    });
    let from = w.clients[a].addr;
    w.put(None, from, late);
    w.deliver();
    w.run(5);
    assert_ne!(w.clients[a].link.conn().session, session, "client moved to the new session");
    assert_eq!(w.clients[a].link.player_id(), Some(1));
    w.clients[a].events.clear();
    w.clients[b].events.clear();
    w.clients[b].link.send_event(Event::Chat { id: 0, text: "still there?".into() });
    w.run(5);
    assert_eq!(chat(&w.clients[a]), vec![(2, "still there?".to_string())]);
    assert!(snapshots(&w.clients[a]).len() >= 4);
    assert_eq!(w.server.player_count(), 2);
}

#[test]
fn sixteen_clients_receive_every_other_players_vehicle_state() {
    let mut world = World::new(Config::default());
    for i in 0..16 {
        world.add(cfg(&format!("peer{i}"), ""));
    }
    let overflow = world.add(cfg("overflow", ""));
    for _ in 0..60 {
        world.step(|i, t| {
            let mut state = walker(i, t);
            state.set_vehicle(Some(Default::default()));
            Some(state)
        });
    }
    assert!(world.clients[overflow].events.iter().any(|event| matches!(event,
        LinkEvent::Refused { reason: RefuseReason::Full, .. })));
    for client in &world.clients[..16] {
        let ids: std::collections::BTreeSet<_> = client.events.iter().filter_map(|event| {
            match event {
                LinkEvent::Snapshot { server_time_us, players } if *server_time_us == world.now => Some(players),
                _ => None,
            }
        }).flatten().map(|entry| {
            assert!(entry.state.vehicle.is_some());
            entry.id
        }).collect();
        assert_eq!(ids.len(), 15);
    }
}
