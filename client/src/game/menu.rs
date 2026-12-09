//! The F8 menu: players, trainer (A137), teleports, PvP and diagnostics. Local only: it moves and changes the
//! local player; what needs game commands it hands to the trainer as [`Action`]s (`dedicated::trainer`).
//!
//! Keys: F8 open/close, F7 next page, F9/F10 up/down (Shift: 10 at a time), F11 do it, F6 the page's second
//! action (shown on each page).
use std::time::{Duration, Instant};
use std::{path::Path, sync::OnceLock};

use viper_rt::{engine, math::Vec3};
use windows_sys::Win32::{
    System::Threading::GetCurrentProcessId,
    UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId},
};

#[link(name = "user32")]
extern "system" {
    fn GetAsyncKeyState(key: i32) -> i16;
}

pub struct Preset {
    name: String,
    at: Vec3,
}
static PRESETS: OnceLock<Vec<Preset>> = OnceLock::new();

pub fn load_presets(path: &Path) -> Result<usize, String> {
    let data = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let mut rows = Vec::new();
    for row in data.lines().filter(|row| !row.trim().is_empty()) {
        let fields: Vec<_> = row.split('\t').collect();
        let [name, x, y, z] = fields.as_slice() else {
            continue;
        };
        let (Ok(x), Ok(y), Ok(z)) = (x.parse(), y.parse(), z.parse()) else {
            continue;
        };
        let at = Vec3::new(x, y, z);
        if !name.is_empty() && at.is_finite() {
            rows.push(Preset {
                name: name.chars().filter(|c| !c.is_control()).take(72).collect(),
                at,
            });
        }
    }
    rows.sort_by(|a, b| a.name.cmp(&b.name));
    let len = rows.len();
    PRESETS.set(rows).map_err(|_| "presets already loaded")?;
    Ok(len)
}

/// What the menu asks the trainer to do (it has the game commands; the menu only has positions).
#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    /// Into player `id`'s car (our copy of it), in a free seat.
    IntoCar(u8),
    God(bool),
    NeverWanted(bool),
    Heal,
    Repair,
    /// Spawn a vehicle of this model next to us and put us in it (replaces the last one spawned).
    Spawn(u64),
    /// Play as this ped model; `None`: back to our own character.
    Model(Option<u64>),
    /// A chat line or server command (`/passive on`).
    Chat(String),
}

/// What the trainer shows on the menu's pages.
#[derive(Default)]
pub struct View<'a> {
    pub god: bool,
    pub never_wanted: bool,
    /// Vehicle categories: (name, [(model hash, label)]).
    pub vehicles: &'a [(&'static str, Vec<(u64, String)>)],
    /// Ped models to play as: (None = our own character, label).
    pub models: &'a [(Option<u64>, String)],
    /// PvP: our state in words, and one line per other player.
    pub pvp_me: String,
    pub pvp_others: Vec<String>,
    /// Passive now (F11 on the PvP page turns it the other way).
    pub passive: bool,
    /// Teams server: F6 cycles our team.
    pub teams: bool,
    pub team: u8,
    /// The newest chat lines (server replies to /passive, /pvp).
    pub chat: Vec<String>,
    /// The trainer's answer to the last action.
    pub result: &'a str,
}

#[derive(Default)]
pub struct Menu {
    pressed: [bool; 6],
    tab: usize,
    /// Selected row per page.
    index: [usize; TABS.len()],
    /// Selected vehicle category.
    category: usize,
    peer_id: Option<u8>,
    pub open: bool,
    pub hide_tags: bool,
    saved: Option<Vec3>,
    /// A long teleport waiting for the destination's collision to load (A74): (where, since, height known).
    travel: Option<(Vec3, Instant, bool)>,
    message: String,
    pub text: String,
    pub log: Option<String>,
    /// Actions for the trainer, taken every tick.
    pub actions: Vec<Action>,
}

pub struct Player<'a> {
    pub id: u8,
    pub name: &'a str,
    pub at: Option<Vec3>,
    /// Our copy of their car exists (they drive or ride).
    pub in_car: bool,
}

/// How long a long teleport waits for collision before giving up (the player stays put).
const TRAVEL_TIMEOUT: Duration = Duration::from_secs(10);
const TABS: [&str; 7] = ["PLAYERS", "SELF", "VEHICLES", "MODEL", "TELEPORT", "PVP", "DIAGNOSTICS"];
const SELF_ROWS: [&str; 5] = ["God mode", "Never wanted", "Heal", "Teleport to waypoint", "Repair my vehicle"];
const PVP_ROWS: usize = 2;

impl Menu {
    /// Advances a pending long teleport: keeps asking for the destination's collision, and moves the player
    /// (or the car they sit in) only once `ground_z` finds ground near the destination height (no falling
    /// through an unloaded world). A waypoint has no height: any ground below 1500 m counts. Runs every tick,
    /// menu open or not (called by the trainer's tick).
    pub fn travel_step(&mut self, local: usize) {
        let Some((at, since, exact)) = self.travel else { return };
        if local == 0 {
            return;
        }
        engine::request_collision_at(at);
        let from = if exact { Vec3::new(at.x, at.y, at.z + 3.0) } else { Vec3::new(at.x, at.y, 1500.0) };
        let ground = engine::ground_z(from).filter(|z| !exact || (z - at.z).abs() <= 6.0);
        if let Some(z) = ground {
            let to = Vec3::new(at.x, at.y, z + 0.2);
            match unsafe { engine::ped_vehicle(local) } {
                Some(car) => unsafe {
                    engine::set_entity_position(car, Vec3::new(to.x, to.y, to.z + 1.0), true);
                },
                None => unsafe { engine::set_ped_position(local, to, true) },
            }
            self.travel = None;
            self.message = format!("Teleported ({:.1} s to load)", since.elapsed().as_secs_f32());
            self.log = Some(format!("long teleport landed at {:.1}, {:.1}, {:.1} after {:.1} s", at.x, at.y, z, since.elapsed().as_secs_f32()));
        } else if since.elapsed() >= TRAVEL_TIMEOUT {
            self.travel = None;
            self.message = "Destination didn't load in 10 s; stayed here".into();
            self.log = Some(format!("long teleport to {:.1}, {:.1}, {:.1} timed out", at.x, at.y, at.z));
        }
    }

    /// Teleports to `at` now if it is close and level, else after its collision loads.
    fn go(&mut self, local: usize, here: Vec3, at: Vec3) -> String {
        if !at.is_finite() {
            return "Destination is not a valid position".into();
        }
        if here.distance(at) <= 35.0 && (at.z - here.z).abs() <= 3.0 && unsafe { engine::ped_vehicle(local) }.is_none() {
            unsafe { engine::set_ped_position(local, at, true) };
            return "Teleported".into();
        }
        self.travel = Some((at, Instant::now(), true));
        format!("Loading the destination ({:.0} m)...", here.distance(at))
    }

    /// To the map waypoint (A137): its height comes from the height map when it has one, else from the
    /// ground once loaded.
    pub fn waypoint(&mut self, local: usize) -> String {
        let Some((x, y)) = engine::waypoint() else {
            return "No waypoint set: mark one on the map first".into();
        };
        let here = unsafe { engine::position(local) };
        match engine::terrain_height(x, y) {
            Some(h) => self.travel = Some((Vec3::new(x, y, h), Instant::now(), true)),
            None => self.travel = Some((Vec3::new(x, y, 0.0), Instant::now(), false)),
        }
        self.log = Some(format!("waypoint teleport to {x:.1}, {y:.1}"));
        format!("To the waypoint ({:.0} m)...", (here.x - x).hypot(here.y - y))
    }

    /// The menu's page and keys; `local` is 0 while the player can't use it (pauses, cutscenes). Long teleports
    /// are stepped by the caller ([`Menu::travel_step`]), so test commands can use them too.
    pub fn poll(&mut self, players: &[Player], local: usize, stats: &str, view: &View) {
        const KEYS: [i32; 6] = [0x77, 0x76, 0x78, 0x79, 0x7a, 0x75]; // F8, F7, F9, F10, F11, F6
        let mut pid = 0;
        let foreground = unsafe { GetForegroundWindow() };
        if foreground.is_null() {
            return;
        }
        unsafe { GetWindowThreadProcessId(foreground, &mut pid) };
        if pid != unsafe { GetCurrentProcessId() } {
            return;
        }
        let down = KEYS.map(|key| unsafe { GetAsyncKeyState(key) } < 0);
        let [toggle, tab, prev, next, apply, alternate] = std::array::from_fn(|i| down[i] && !self.pressed[i]);
        self.pressed = down;
        let shift = unsafe { GetAsyncKeyState(0x10) } < 0;
        if toggle {
            self.open = !self.open;
        }
        if !self.open || local == 0 {
            self.text.clear();
            return;
        }
        let here = unsafe { engine::position(local) };
        if tab {
            self.tab = (self.tab + 1) % TABS.len();
            self.peer_id = None;
            self.message.clear();
        }
        let presets = PRESETS.get().map(Vec::as_slice).unwrap_or_default();
        if self.tab == 0 {
            if let Some(i) = self.peer_id.and_then(|id| players.iter().position(|p| p.id == id)) {
                self.index[0] = i;
            }
        }
        if self.tab == 2 && alternate && !view.vehicles.is_empty() {
            self.category = (self.category + 1) % view.vehicles.len();
            self.index[2] = 0;
        }
        let cars = view.vehicles.get(self.category);
        let len = match self.tab {
            0 => players.len(),
            1 => SELF_ROWS.len(),
            2 => cars.map_or(0, |c| c.1.len()),
            3 => view.models.len(),
            4 => presets.len() + 1,
            5 => PVP_ROWS,
            _ => 0,
        };
        let step = if shift { 10 } else { 1 };
        let i = &mut self.index[self.tab];
        if len > 0 {
            *i = (*i).min(len - 1);
            if prev {
                *i = (*i + len - step % len) % len;
            }
            if next {
                *i = (*i + step) % len;
            }
        }
        let i = *i;
        let mut msg = None;
        let page = match self.tab {
            0 => match players.get(i) {
                Some(p) => {
                    self.peer_id = Some(p.id);
                    if apply {
                        msg = Some(match p.at {
                            Some(at) => self.go(local, here, at),
                            None => "Their body is still loading".into(),
                        });
                    }
                    if alternate {
                        msg = Some(if p.in_car {
                            self.actions.push(Action::IntoCar(p.id));
                            format!("Into {}'s car...", p.name)
                        } else {
                            "They are not in a car".into()
                        });
                    }
                    let distance = p.at.map(|at| format!("{:.0} m away", here.distance(at))).unwrap_or_else(|| "body loading".into());
                    let car = if p.in_car { "  [in a car]" } else { "" };
                    let list: String = players
                        .iter()
                        .enumerate()
                        .map(|(k, q)| format!("{} #{} {}\n", if k == i { ">" } else { " " }, q.id, q.name))
                        .collect();
                    format!("PLAYERS  {}/{len}   {distance}{car}\n{list}F11  Teleport to player   F6  Into their car", i + 1)
                }
                None => "PLAYERS\nNo other players here yet".into(),
            },
            1 => {
                if apply {
                    msg = Some(match i {
                        0 => {
                            self.actions.push(Action::God(!view.god));
                            format!("God mode {}", if view.god { "off" } else { "on" })
                        }
                        1 => {
                            self.actions.push(Action::NeverWanted(!view.never_wanted));
                            format!("Never wanted {}", if view.never_wanted { "off" } else { "on" })
                        }
                        2 => {
                            self.actions.push(Action::Heal);
                            "Healed".into()
                        }
                        3 => self.waypoint(local),
                        _ => {
                            self.actions.push(Action::Repair);
                            "Repairing...".into()
                        }
                    });
                }
                let rows: String = SELF_ROWS
                    .iter()
                    .enumerate()
                    .map(|(k, name)| {
                        let state = match k {
                            0 => if view.god { "  ON" } else { "  off" },
                            1 => if view.never_wanted { "  ON" } else { "  off" },
                            _ => "",
                        };
                        format!("{} {name}{state}\n", if k == i { ">" } else { " " })
                    })
                    .collect();
                format!("SELF\n{rows}F11  Do it / switch")
            }
            2 => match cars {
                Some((cat, list)) if !list.is_empty() => {
                    let (hash, label) = &list[i];
                    if apply {
                        self.actions.push(Action::Spawn(*hash));
                        msg = Some(format!("Spawning {label}..."));
                    }
                    let near: String = (i.saturating_sub(2)..(i + 3).min(list.len()))
                        .map(|k| format!("{} {}\n", if k == i { ">" } else { " " }, list[k].1))
                        .collect();
                    format!("VEHICLES  {cat} ({}/{})  {}/{len}\n{near}F11  Spawn and get in   F6  Next category\nShift+F9/F10  10 at a time", self.category + 1, view.vehicles.len(), i + 1)
                }
                Some((cat, _)) => format!("VEHICLES  {cat}\nNone in this category\nF6  Next category"),
                None => "VEHICLES\nReading the game's vehicle list...".into(),
            },
            3 => match view.models.get(i) {
                Some((hash, label)) => {
                    if apply {
                        self.actions.push(Action::Model(*hash));
                        msg = Some(format!("Changing to {label}..."));
                    }
                    let near: String = (i.saturating_sub(2)..(i + 3).min(view.models.len()))
                        .map(|k| format!("{} {}\n", if k == i { ">" } else { " " }, view.models[k].1))
                        .collect();
                    format!("MODEL  {}/{len}\n{near}F11  Play as this   (on foot only)\nShift+F9/F10  10 at a time", i + 1)
                }
                None => "MODEL\nReading the game's models...".into(),
            },
            4 => {
                if i == 0 {
                    if apply {
                        msg = Some(self.waypoint(local));
                    }
                    format!("TELEPORT  1/{len}\n> Map waypoint\nF11  Teleport (in a car: with the car)")
                } else {
                    let p = &presets[i - 1];
                    if apply {
                        msg = Some(self.go(local, here, p.at));
                    }
                    format!("TELEPORT  {}/{len}\n> {}  ({:.0} m away)\nF11  Teleport   Shift+F9/F10  10 at a time", i + 1, p.name, here.distance(p.at))
                }
            }
            5 => {
                if apply {
                    let line = match i {
                        0 if view.passive => "/passive off",
                        0 => "/passive on",
                        _ => "/pvp status",
                    };
                    self.actions.push(Action::Chat(line.into()));
                    msg = Some(format!("Sent {line}"));
                }
                if alternate && view.teams {
                    let team = (view.team + 1) % 5;
                    self.actions.push(Action::Chat(format!("/team {team}")));
                    msg = Some(format!("Sent /team {team}"));
                }
                let rows = [if view.passive { "Leave passive mode (PvP on)" } else { "Passive mode (nobody can hurt you)" }, "Ask the server for my status"];
                let rows: String = rows.iter().enumerate().map(|(k, r)| format!("{} {r}\n", if k == i { ">" } else { " " })).collect();
                let others: String = view.pvp_others.iter().map(|l| format!("  {l}\n")).collect();
                let chat: String = view.chat.iter().rev().take(3).rev().map(|l| format!("  {l}\n")).collect();
                let team = if view.teams { "   F6  Next team" } else { "" };
                format!("PVP   {}\n{rows}{others}{chat}F11  Do it{team}", view.pvp_me)
            }
            _ => {
                if alternate {
                    self.saved = Some(here);
                    msg = Some("Saved this position".into());
                }
                if next {
                    self.hide_tags = !self.hide_tags;
                }
                if prev {
                    self.log = Some(format!("{stats} | local {:.2}, {:.2}, {:.2}", here.x, here.y, here.z));
                    msg = Some("Diagnostics written to revived.log".into());
                }
                if apply {
                    msg = Some(match self.saved {
                        Some(at) => self.go(local, here, at),
                        None => "No position saved (F6 saves one)".into(),
                    });
                }
                format!(
                    "DIAGNOSTICS\n{stats}\nLocal {:.2}, {:.2}, {:.2}\nF9  Log snapshot   F10  Tags: {}\nF6  Save position   F11  Return",
                    here.x,
                    here.y,
                    here.z,
                    if self.hide_tags { "off" } else { "on" }
                )
            }
        };
        if let Some(m) = msg {
            self.message = m;
        } else if !view.result.is_empty() && self.message.ends_with("...") {
            // The trainer's answer replaces "Spawning ...", "Changing to ...".
            self.message = view.result.to_string();
        }
        self.text = format!(
            "ReVIved   F8 Close   F7 Page {}/{}: {}   F9/F10 Browse\n\n{page}\n{}",
            self.tab + 1,
            TABS.len(),
            TABS[self.tab],
            self.message
        );
    }
}
