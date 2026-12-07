//! The tick side of the client (A71 overflow for B92): everything that happens once a frame,
//! against any `GameApi` (the real game or `MockGame`). No I/O: it takes messages from the net
//! thread, returns messages for it, and keeps what the overlay (A67) and the status file need.
//!
//! M1 (ghosts) only reads the game: local state goes out at 20 Hz, remote players are
//! interpolated (revived-net `InterpBuffer`) and projected with the game camera. Puppets (M2) will
//! call `puppet_*` from here.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use revived_net::proto::{Event, PlayerState, RefuseReason};
use revived_net::{InterpBuffer, SampleKind};

use crate::game::{Camera, GameApi, PuppetId};

/// A failed `puppet_create` is retried this often per player.
pub const PUPPET_RETRY_US: u64 = 1_000_000;

/// Local state goes out this often (the server relays at 20 Hz).
pub const SEND_EVERY_US: u64 = 50_000;

/// Net thread → tick.
#[derive(Clone, Debug, PartialEq)]
pub enum FromNet {
    Joined { player_id: u8, players: Vec<(u8, String)> },
    Refused { reason: RefuseReason, text: String },
    /// Other players' states, each with the server time it was taken at.
    Snapshot(Vec<(u8, u64, PlayerState)>),
    Event(Event),
    /// Server clock minus our clock (µs) and the round trip, from the net thread's ClockSync.
    Clock { offset_us: i64, rtt_us: u64 },
    Closed,
}

/// Tick → net thread.
#[derive(Clone, Debug, PartialEq)]
pub enum ToNet {
    State(PlayerState),
    Chat(String),
    /// The local outfit (A77).
    Outfit(Vec<[u32; 2]>),
    /// A shot the local player fired (B103/A78).
    Shot { origin: [f64; 3], dir: [f32; 3], weapon: u32 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Connecting,
    Joined,
    Refused,
    Closed,
}

impl Phase {
    pub fn name(self) -> &'static str {
        match self {
            Phase::Connecting => "connecting",
            Phase::Joined => "joined",
            Phase::Refused => "refused",
            Phase::Closed => "closed",
        }
    }
}

/// A remote player as the overlay draws it this frame.
#[derive(Clone, Debug, PartialEq)]
pub struct GhostView {
    pub id: u8,
    pub name: String,
    pub state: PlayerState,
    pub kind: SampleKind,
    /// Metres from the camera.
    pub dist: f64,
    /// 0..1 screen coordinates (outside 0..1 = off screen); `None` behind the camera or no camera.
    pub screen: Option<[f32; 2]>,
    /// Where the name tag goes: [`TAG_HEIGHT`] above `state.pos`, same convention as `screen`.
    pub tag: Option<[f32; 2]>,
    /// Which side the player is on, 0 = far left .. 1 = far right, also when behind the camera
    /// (for edge arrows). 0.5 without a camera.
    pub side: f32,
}

/// Name tags sit this far above a player's position (the ped's position is about hip height; the
/// head is ~0.9 m above it, A66).
pub const TAG_HEIGHT: f64 = 1.25;

/// 0..1 left-to-right side of `world` as seen from `cam`, valid behind the camera too: clip x over |w|.
fn side_of(cam: &Camera, world: [f64; 3]) -> f32 {
    let rel = [(world[0] - cam.pos[0]) as f32, (world[1] - cam.pos[1]) as f32, (world[2] - cam.pos[2]) as f32, 1.0];
    let m = &cam.view_proj;
    let x: f32 = (0..4).map(|r| rel[r] * m[r][0]).sum();
    let w: f32 = (0..4).map(|r| rel[r] * m[r][3]).sum();
    if w.abs() < 1e-6 {
        return if x < 0.0 { 0.0 } else { 1.0 };
    }
    (0.5 + 0.5 * x / w.abs()).clamp(0.0, 1.0)
}

pub struct Session {
    /// B105: local shots thrown away (not joined, out of the world, or over the per-tick cap).
    pub shots_dropped: u64,
    outfit_sent: Vec<[u32; 2]>,
    outfit_sent_us: Option<u64>,
    pub phase: Phase,
    pub player_id: Option<u8>,
    pub refused: Option<String>,
    names: BTreeMap<u8, String>,
    pub join_alerts: Vec<String>,
    buffers: BTreeMap<u8, InterpBuffer>,
    offset_us: Option<i64>,
    pub rtt_us: Option<u64>,
    last_send_us: Option<u64>,
    pub views: Vec<GhostView>,
    pub local: Option<PlayerState>,
    pub camera: Option<Camera>,
    pub in_world: bool,
    pub states_sent: u64,
    pub snapshots: u64,
    pub chat: Vec<(u8, String)>,
    /// A68: give remote players bodies through `puppet_*` (the `puppets` switch).
    pub puppets_on: bool,
    puppets: BTreeMap<u8, PuppetId>,
    puppet_retry_us: BTreeMap<u8, u64>,
    last_tick_us: Option<u64>,
    /// Set by the entry from the game's own report (log + status file).
    pub puppet_lines: Vec<String>,
}

impl Default for Session {
    fn default() -> Self {
        Self::new()
    }
}

impl Session {
    pub fn new() -> Self {
        Self {
            shots_dropped: 0,
            phase: Phase::Connecting,
            player_id: None,
            refused: None,
            names: BTreeMap::new(),
            join_alerts: Vec::new(),
            buffers: BTreeMap::new(),
            offset_us: None,
            rtt_us: None,
            last_send_us: None,
            outfit_sent: Vec::new(),
            outfit_sent_us: None,
            views: Vec::new(),
            local: None,
            camera: None,
            in_world: false,
            states_sent: 0,
            snapshots: 0,
            chat: Vec::new(),
            puppets_on: false,
            puppets: BTreeMap::new(),
            puppet_retry_us: BTreeMap::new(),
            last_tick_us: None,
            puppet_lines: Vec::new(),
        }
    }

    /// Takes in one message from the net thread. Returns a line for the log, if it's worth one.
    pub fn on_net(&mut self, m: FromNet) -> Option<String> {
        match m {
            FromNet::Joined { player_id, players } => {
                self.phase = Phase::Joined;
                self.player_id = Some(player_id);
                self.names = players.iter().cloned().collect();
                self.buffers.clear();
                self.join_alerts.clear();
                self.join_alerts.push(format!("Connected  |  {}/16 players", self.names.len() + 1));
                Some(format!("joined as #{player_id}; already in: {players:?}"))
            }
            FromNet::Refused { reason, text } => {
                self.phase = Phase::Refused;
                self.refused = Some(format!("{reason:?}: {text}"));
                Some(format!("refused by the server: {reason:?}: {text}"))
            }
            FromNet::Snapshot(players) => {
                self.snapshots += 1;
                for (id, t, state) in players {
                    if Some(id) != self.player_id {
                        self.buffers.entry(id).or_default().push(t, state);
                    }
                }
                None
            }
            FromNet::Event(Event::Join { id, name }) => {
                let line = format!("#{id} {name:?} joined");
                if Some(id) != self.player_id && self.names.insert(id, name.clone()).is_none() {
                    if self.join_alerts.len() == 16 { self.join_alerts.remove(0); }
                    self.join_alerts.push(format!("{name} connected  |  {}/16 players", self.names.len() + 1));
                }
                Some(line)
            }
            FromNet::Event(Event::Outfit { id, items }) => {
                let n = items.len();
                if let Ok(mut m) = crate::game::REMOTE_OUTFITS.lock() {
                    m.insert(id, items);
                }
                Some(format!("#{id} outfit: {n} items"))
            }
            FromNet::Event(Event::Shot { id, origin, dir, weapon }) => {
                if let Ok(mut q) = crate::game::REMOTE_SHOTS.lock() {
                    if q.len() < 64 {
                        q.push((id, origin, dir, weapon));
                    }
                }
                None
            }
            FromNet::Event(Event::Leave { id }) => {
                self.buffers.remove(&id);
                if let Ok(mut m) = crate::game::REMOTE_OUTFITS.lock() {
                    m.remove(&id);
                }
                Some(format!("#{id} {:?} left", self.names.remove(&id).unwrap_or_default()))
            }
            FromNet::Event(Event::Chat { id, text }) => {
                let line = format!("chat #{id}: {text}");
                self.chat.push((id, text));
                if self.chat.len() > 50 {
                    self.chat.remove(0);
                }
                Some(line)
            }
            FromNet::Event(e) => Some(format!("event: {e:?}")),
            FromNet::Clock { offset_us, rtt_us } => {
                self.offset_us = Some(offset_us);
                self.rtt_us = Some(rtt_us);
                None
            }
            FromNet::Closed => {
                self.phase = Phase::Closed;
                self.join_alerts.clear();
                self.buffers.clear();
                self.views.clear();
                Some("server closed the session or went silent".into())
            }
        }
    }

    /// The once-a-frame work. `now_us` is the shared client clock (the one the net thread uses).
    /// Returns messages for the net thread.
    pub fn tick<G: GameApi>(&mut self, game: &mut G, now_us: u64) -> Vec<ToNet> {
        let mut out = Vec::new();
        let dt = self.last_tick_us.map_or(0.0, |t| now_us.saturating_sub(t) as f32 / 1e6);
        self.last_tick_us = Some(now_us);
        // Players who left (or a closed session): hand their peds back.
        let gone: Vec<u8> = self.puppets.keys().filter(|id| !self.buffers.contains_key(id)).copied().collect();
        for id in gone {
            if let Some(p) = self.puppets.remove(&id) {
                game.puppet_remove(p);
            }
            self.puppet_retry_us.remove(&id);
        }
        self.in_world = game.in_world();
        // B103/B105: take the game's shots every tick, so none pile up before the join or during loading
        // and go out later as a burst from old positions. Sent below only when joined.
        let shots: Vec<([f64; 3], [f32; 3], u32)> =
            crate::game::LOCAL_SHOTS.lock().map(|mut q| std::mem::take(&mut *q)).unwrap_or_default();
        // The death camera isn't the gameplay camera, so in_world is false while the local player is
        // dead. Keep sending (others must see the death for as long as it lasts) and keep the
        // others' bodies (A74).
        let local = game.local_state();
        let dead = local.is_some_and(|s| s.has(revived_proto::flags::DEAD));
        if !self.in_world && !dead {
            self.shots_dropped += shots.len() as u64;
            self.views.clear();
            return out;
        }
        self.local = local;
        self.camera = game.camera();
        let joined = self.phase == Phase::Joined && self.local.is_some();
        self.shots_dropped += queue_shots(shots, joined, &mut out);
        if self.phase == Phase::Joined {
            if let Some(s) = self.local {
                // A77: our outfit, when it changes and every 10 s (late joiners get it within 10 s).
                let outfit = crate::game::LOCAL_OUTFIT.lock().map(|o| o.clone()).unwrap_or_default();
                if !outfit.is_empty()
                    && (outfit != self.outfit_sent || self.outfit_sent_us.is_none_or(|t| now_us.saturating_sub(t) >= 10_000_000))
                {
                    self.outfit_sent_us = Some(now_us);
                    self.outfit_sent = outfit.clone();
                    out.push(ToNet::Outfit(outfit));
                }
                if self.last_send_us.is_none_or(|t| now_us.saturating_sub(t) >= SEND_EVERY_US) {
                    self.last_send_us = Some(now_us);
                    self.states_sent += 1;
                    out.push(ToNet::State(s));
                }
            }
        }
        self.views.clear();
        let Some(offset) = self.offset_us else { return out };
        let server_now = (now_us as i64).saturating_add(offset).max(0) as u64;
        for (&id, buf) in self.buffers.iter_mut() {
            let Some((state, kind)) = buf.sample(server_now) else { continue };
            let head = [state.pos[0], state.pos[1], state.pos[2] + TAG_HEIGHT];
            let (dist, screen, tag, side) = match &self.camera {
                Some(c) => (c.distance(state.pos), c.project(state.pos), c.project(head), side_of(c, state.pos)),
                None => (f64::NAN, None, None, 0.5),
            };
            let name = self.names.get(&id).cloned().unwrap_or_else(|| format!("#{id}"));
            self.views.push(GhostView { id, name, state, kind, dist, screen, tag, side });
        }
        if self.puppets_on {
            for v in &self.views {
                let id = match self.puppets.get(&v.id) {
                    Some(&p) => p,
                    None => {
                        if self.puppet_retry_us.get(&v.id).is_some_and(|&t| now_us < t) {
                            continue;
                        }
                        match game.puppet_create(v.state.model) {
                            Some(p) => {
                                self.puppets.insert(v.id, p);
                                p
                            }
                            None => {
                                self.puppet_retry_us.insert(v.id, now_us + PUPPET_RETRY_US);
                                continue;
                            }
                        }
                    }
                };
                game.puppet_apply(id, &v.state, dt);
            }
        }
        out
    }

    /// Remote players that have a puppet now.
    pub fn puppet_count(&self) -> usize {
        self.puppets.len()
    }

    /// The local player's state as a revived-bot path line (`t x y z heading move`), for recording a
    /// real walk that follows the ground (`REVIVED_RECORD_PATH`). `None` outside the world.
    pub fn path_line(&self, t_s: f64) -> Option<String> {
        let l = self.local.filter(|_| self.in_world)?;
        Some(format!("{t_s:.2} {:.3} {:.3} {:.3} {:.4} {}", l.pos[0], l.pos[1], l.pos[2], l.heading, l.move_mode as u8))
    }

    /// The overlay's one-line HUD.
    pub fn hud(&self, version: &str) -> String {
        let mut s = format!("ReVIved {version} | {}", self.phase.name());
        if let Some(p) = self.player_id {
            let others = self.names.keys().filter(|&&id| id != p).count();
            let _ = write!(s, " as #{p} | {others} other{}", if others == 1 { "" } else { "s" });
        }
        if let Some(r) = self.rtt_us {
            let _ = write!(s, " | {:.0} ms", r as f64 / 1000.0);
        }
        s
    }

    /// One log line on where things stand.
    pub fn summary(&self) -> String {
        let mut s = format!(
            "{}{}, in world {}, sent {}, snapshots {}, rtt {}",
            self.phase.name(),
            self.player_id.map(|p| format!(" as #{p}")).unwrap_or_default(),
            self.in_world,
            self.states_sent,
            self.snapshots,
            self.rtt_us.map(|r| format!("{:.1} ms", r as f64 / 1000.0)).unwrap_or("-".into())
        );
        if let Some(l) = &self.local {
            let _ = write!(s, ", me at ({:.1}, {:.1}, {:.1}) heading {:.0} deg", l.pos[0], l.pos[1], l.pos[2], l.heading.to_degrees());
        }
        if self.shots_dropped > 0 {
            let _ = write!(s, ", local shots dropped {}", self.shots_dropped);
        }
        for v in &self.views {
            let _ = write!(
                s,
                "; {} at ({:.1}, {:.1}, {:.1}) {:.1} m {:?} screen {}",
                v.name,
                v.state.pos[0],
                v.state.pos[1],
                v.state.pos[2],
                v.dist,
                v.kind,
                v.screen.map(|p| format!("({:.3}, {:.3})", p[0], p[1])).unwrap_or("behind".into())
            );
        }
        s
    }

    /// The status file for the runner (JSON, written by the entry thread about once a second).
    pub fn status_json(&self, version: &str, budget: Option<&super::budget::BudgetReport>) -> String {
        let mut j = format!(
            "{{\"revived\":\"{version}\",\"phase\":\"{}\",\"player_id\":{},\"in_world\":{},\"states_sent\":{},\"snapshots\":{},\"rtt_ms\":{}",
            self.phase.name(),
            self.player_id.map_or("null".into(), |p| p.to_string()),
            self.in_world,
            self.states_sent,
            self.snapshots,
            self.rtt_us.map_or("null".into(), |r| format!("{:.2}", r as f64 / 1000.0)),
        );
        if let Some(r) = &self.refused {
            let _ = write!(j, ",\"refused\":\"{}\"", esc(r));
        }
        match &self.local {
            Some(l) => {
                let _ = write!(j, ",\"me\":[{:.2},{:.2},{:.2}]", l.pos[0], l.pos[1], l.pos[2]);
            }
            None => j.push_str(",\"me\":null"),
        }
        j.push_str(",\"ghosts\":[");
        for (i, v) in self.views.iter().enumerate() {
            if i > 0 {
                j.push(',');
            }
            let _ = write!(
                j,
                "{{\"id\":{},\"name\":\"{}\",\"pos\":[{:.2},{:.2},{:.2}],\"dist\":{},\"kind\":\"{:?}\",\"screen\":{}}}",
                v.id,
                esc(&v.name),
                v.state.pos[0],
                v.state.pos[1],
                v.state.pos[2],
                if v.dist.is_finite() { format!("{:.2}", v.dist) } else { "null".into() },
                v.kind,
                v.screen.map_or("null".into(), |p| format!("[{:.4},{:.4}]", p[0], p[1]))
            );
        }
        j.push(']');
        if self.puppets_on {
            j.push_str(",\"puppets\":[");
            for (i, l) in self.puppet_lines.iter().enumerate() {
                if i > 0 {
                    j.push(',');
                }
                let _ = write!(j, "\"{}\"", esc(l));
            }
            j.push(']');
        }
        if let Some(b) = budget {
            let _ = write!(j, ",\"budget\":{{\"ticks\":{},\"avg_us\":{:.1},\"max_us\":{:.1},\"over\":{}}}", b.ticks, b.avg_us, b.max_us, b.over);
        }
        j.push('}');
        j
    }
}

fn esc(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            c if (c as u32) < 0x20 => {
                let _ = write!(o, "\\u{:04x}", c as u32);
            }
            c => o.push(c),
        }
    }
    o
}

/// Most local shots sent per tick (B103); a tick is 16-50 ms, so this only bites on a backlog.
pub const MAX_SHOTS_PER_TICK: usize = 16;

/// B105: queues `shots` as `ToNet::Shot` when `send`, at most [`MAX_SHOTS_PER_TICK`]. Returns how many
/// were dropped.
fn queue_shots(shots: Vec<([f64; 3], [f32; 3], u32)>, send: bool, out: &mut Vec<ToNet>) -> u64 {
    let n = shots.len();
    if !send {
        return n as u64;
    }
    let keep = n.min(MAX_SHOTS_PER_TICK);
    out.extend(shots.into_iter().take(keep).map(|(origin, dir, weapon)| ToNet::Shot { origin, dir, weapon }));
    (n - keep) as u64
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::mock::MockGame;

    fn at(x: f64, y: f64) -> PlayerState {
        PlayerState { pos: [x, y, 0.0], ..Default::default() }
    }

    #[test]
    fn join_alerts_count_the_local_player_and_ignore_duplicate_joins() {
        let mut session = Session::new();
        session.on_net(FromNet::Joined { player_id: 1, players: vec![(2, "already here".into())] });
        let join = Event::Join { id: 3, name: "bot1".into() };
        session.on_net(FromNet::Event(join.clone()));
        session.on_net(FromNet::Event(join));
        assert_eq!(session.join_alerts, [
            "Connected  |  2/16 players",
            "bot1 connected  |  3/16 players",
        ]);
    }

    #[test]
    fn nothing_goes_out_before_joining_or_outside_the_world() {
        let mut s = Session::new();
        let mut g = MockGame::new();
        assert!(s.tick(&mut g, 0).is_empty());
        s.on_net(FromNet::Joined { player_id: 1, players: vec![] });
        let mut l = MockGame::loading();
        assert!(s.tick(&mut l, 1_000_000).is_empty());
        assert!(!s.in_world);
    }

    #[test]
    fn state_goes_out_at_20_hz() {
        let mut s = Session::new();
        let mut g = MockGame::new();
        s.on_net(FromNet::Joined { player_id: 1, players: vec![(2, "bot".into())] });
        let mut sent = 0;
        for f in 0..60u64 {
            g.advance(1.0 / 60.0);
            sent += s.tick(&mut g, f * 16_667).iter().filter(|m| matches!(m, ToNet::State(_))).count();
        }
        assert!((19..=21).contains(&sent), "{sent}");
    }

    #[test]
    fn ghosts_are_interpolated_named_projected_and_leave() {
        let mut s = Session::new();
        let mut g = MockGame::new();
        s.on_net(FromNet::Joined { player_id: 1, players: vec![(2, "bot".into())] });
        // Server clock = ours + 1 s.
        s.on_net(FromNet::Clock { offset_us: 1_000_000, rtt_us: 2_000 });
        let me = g.local_state().unwrap().pos;
        // The bot 10 m in front of the mock's chase camera, moving +x; a snapshot of mine is ignored.
        let ahead = |dx: f64| at(me[0] + dx, me[1] + 10.0);
        s.on_net(FromNet::Snapshot(vec![(2, 1_000_000, ahead(0.0)), (1, 1_000_000, at(0.0, 0.0))]));
        s.on_net(FromNet::Snapshot(vec![(2, 1_050_000, ahead(1.0))]));
        // Local 150 ms → server 1.15 s, drawn 100 ms behind = 1.05 s: the second snapshot.
        s.tick(&mut g, 125_000);
        assert_eq!(s.views.len(), 1);
        let v = &s.views[0];
        assert_eq!((v.id, v.name.as_str()), (2, "bot"));
        assert!((v.state.pos[0] - (me[0] + 0.5)).abs() < 1e-6, "{:?}", v.state.pos);
        assert!(v.dist > 5.0 && v.screen.is_some());
        let tag = v.tag.unwrap();
        assert!(tag[1] < v.screen.unwrap()[1], "tag above the feet");
        assert!(v.side > 0.5, "a bit right of centre: {}", v.side);
        assert_eq!(s.hud("0.0.4"), "ReVIved 0.0.4 | joined as #1 | 1 other | 2 ms");
        let line = s.summary();
        assert!(line.contains("joined as #1") && line.contains("bot at"), "{line}");
        let json = s.status_json("0.0.2", None);
        assert!(json.contains("\"phase\":\"joined\"") && json.contains("\"name\":\"bot\""), "{json}");
        s.on_net(FromNet::Event(Event::Leave { id: 2 }));
        s.tick(&mut g, 200_000);
        assert!(s.views.is_empty());
    }

    #[test]
    fn side_works_behind_the_camera() {
        let g = MockGame::new();
        let cam = g.camera().unwrap();
        // The mock camera looks along +y from (0, -5, 2): +x is to the right.
        assert!(side_of(&cam, [3.0, 5.0, 0.0]) > 0.5);
        assert!(side_of(&cam, [-3.0, 5.0, 0.0]) < 0.5);
        assert!(cam.project([3.0, -20.0, 0.0]).is_none());
        assert!(side_of(&cam, [3.0, -20.0, 0.0]) > 0.5, "behind and to the right");
        assert!(side_of(&cam, [-3.0, -20.0, 0.0]) < 0.5);
    }

    #[test]
    fn puppets_follow_ghosts_only_when_on() {
        use crate::core::mock::Call;
        let mut s = Session::new();
        let mut g = MockGame::new();
        s.on_net(FromNet::Joined { player_id: 1, players: vec![(2, "bot".into())] });
        s.on_net(FromNet::Clock { offset_us: 0, rtt_us: 1 });
        s.on_net(FromNet::Snapshot(vec![(2, 0, at(0.0, 10.0))]));
        s.tick(&mut g, 200_000);
        assert_eq!(s.views.len(), 1);
        assert!(g.take_calls().iter().all(|c| !matches!(c, Call::PuppetCreate { .. })), "off by default");
        s.puppets_on = true;
        s.tick(&mut g, 216_000);
        s.tick(&mut g, 232_000);
        let calls = g.take_calls();
        assert_eq!(calls.iter().filter(|c| matches!(c, Call::PuppetCreate { .. })).count(), 1, "{calls:?}");
        assert_eq!(calls.iter().filter(|c| matches!(c, Call::PuppetApply { .. })).count(), 2, "{calls:?}");
        assert_eq!(s.puppet_count(), 1);
        s.on_net(FromNet::Event(Event::Leave { id: 2 }));
        s.tick(&mut g, 248_000);
        assert!(g.take_calls().iter().any(|c| matches!(c, Call::PuppetRemove { .. })));
        assert_eq!(s.puppet_count(), 0);
    }

    #[test]
    fn refused_and_closed() {
        let mut s = Session::new();
        s.on_net(FromNet::Refused { reason: RefuseReason::Password, text: "no".into() });
        assert_eq!(s.phase, Phase::Refused);
        assert!(s.status_json("v", None).contains("\"refused\":\"Password: no\""));
        s.on_net(FromNet::Closed);
        assert_eq!(s.phase, Phase::Closed);
    }

    #[test]
    fn json_escapes() {
        assert_eq!(esc("a\"b\\c\n"), "a\\\"b\\\\c\\u000a");
    }

    #[test]
    fn local_shots_go_out_only_when_joined_and_capped() {
        let shot = ([1.0, 2.0, 3.0], [0.0, 1.0, 0.0], 7u32);
        let mut out = Vec::new();
        assert_eq!(queue_shots(vec![shot; 3], false, &mut out), 3, "not joined: all dropped");
        assert!(out.is_empty());
        assert_eq!(queue_shots(vec![shot; 2], true, &mut out), 0);
        assert_eq!(out.len(), 2);
        assert!(matches!(out[0], ToNet::Shot { weapon: 7, .. }));
        out.clear();
        assert_eq!(queue_shots(vec![shot; MAX_SHOTS_PER_TICK + 4], true, &mut out), 4, "backlog over the cap");
        assert_eq!(out.len(), MAX_SHOTS_PER_TICK);
    }
}
