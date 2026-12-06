//! Local-only debug menu. Character actions are restricted to the local ped.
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

#[derive(Default)]
pub struct Menu {
    pressed: [bool; 6],
    tab: usize,
    index: usize,
    peer_id: Option<u8>,
    pub open: bool,
    pub hide_tags: bool,
    saved: Option<Vec3>,
    /// A long teleport waiting for the destination's collision to load (A74).
    travel: Option<(Vec3, Instant)>,
    message: String,
    pub text: String,
    pub log: Option<String>,
}

pub struct Player<'a> {
    pub id: u8,
    pub name: &'a str,
    pub at: Option<Vec3>,
}

/// How long a long teleport waits for collision before giving up (the player stays put).
const TRAVEL_TIMEOUT: Duration = Duration::from_secs(10);

impl Menu {
    /// Advances a pending long teleport: keeps asking for the destination's collision, and moves
    /// the player only once `ground_z` finds ground near the destination height (no falling
    /// through an unloaded world). Runs every tick, menu open or not.
    fn travel_step(&mut self, local: usize) {
        let Some((at, since)) = self.travel else { return };
        if local == 0 {
            return;
        }
        engine::request_collision_at(at);
        let ground = engine::ground_z(Vec3::new(at.x, at.y, at.z + 3.0)).filter(|z| (z - at.z).abs() <= 6.0);
        if let Some(z) = ground {
            unsafe { engine::set_ped_position(local, Vec3::new(at.x, at.y, z + 0.2), true) };
            self.travel = None;
            self.message = format!("Teleported ({:.1} s to load)", since.elapsed().as_secs_f32());
            self.log = Some(format!("long teleport landed at {:.1}, {:.1}, {:.1} after {:.1} s", at.x, at.y, z, since.elapsed().as_secs_f32()));
        } else if since.elapsed() >= TRAVEL_TIMEOUT {
            self.travel = None;
            self.message = "Destination didn't load in 10 s; stayed here".into();
            self.log = Some(format!("long teleport to {:.1}, {:.1}, {:.1} timed out", at.x, at.y, at.z));
        }
    }

    pub fn poll(&mut self, players: &[Player], local: usize, stats: &str) {
        self.travel_step(local);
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
        let [toggle, tab, prev, next, apply, alternate] =
            std::array::from_fn(|i| down[i] && !self.pressed[i]);
        self.pressed = down;
        if toggle {
            self.open = !self.open;
        }
        if !self.open || local == 0 {
            self.text.clear();
            return;
        }
        let here = unsafe { engine::position(local) };
        if tab {
            self.tab = (self.tab + 1) % 3;
            self.index = 0;
            self.peer_id = None;
            self.message.clear();
        }
        let presets = PRESETS.get().map(Vec::as_slice).unwrap_or_default();
        if self.tab == 0 {
            self.index = self
                .peer_id
                .and_then(|id| players.iter().position(|p| p.id == id))
                .unwrap_or(0);
        }
        let len = match self.tab {
            0 => players.len(),
            1 => presets.len(),
            _ => 0,
        };
        if len > 0 {
            self.index = self.index.min(len - 1);
            if prev {
                self.index = (self.index + len - 1) % len;
            }
            if next {
                self.index = (self.index + 1) % len;
            }
            if alternate && self.tab == 1 {
                self.index = (self.index + 25) % len;
            }
        }
        let mut target = None;
        let page = match self.tab {
            0 => {
                match players.get(self.index) {
                    Some(p) => {
                        self.peer_id = Some(p.id);
                        target = p.at;
                        let distance =
                            p.at.map(|at| format!("{:.1} m away", here.distance(at)))
                                .unwrap_or_else(|| "body loading".into());
                        format!("PLAYERS  {}/{}\n#{}  {}   ({distance})\nF11  Teleport to player",self.index+1,len,p.id,p.name)
                    }
                    None => "PLAYERS\nNo remote players in view".into(),
                }
            }
            1 => match presets.get(self.index) {
                Some(p) => {
                    target = Some(p.at);
                    format!("TELEPORT PRESETS  {}/{}\n{}  ({:.0} m away)\nF11  Teleport   F6  Skip 25",self.index+1,len,p.name,here.distance(p.at))
                }
                None => {
                    "TELEPORT PRESETS\nSet REVIVED_PRESETS to a tab-separated location list".into()
                }
            },
            _ => {
                if alternate {
                    self.saved = Some(here);
                    self.message = "Saved this position".into();
                }
                if next {
                    self.hide_tags = !self.hide_tags;
                }
                if prev {
                    self.log = Some(format!(
                        "{stats} | local {:.2}, {:.2}, {:.2}",
                        here.x, here.y, here.z
                    ));
                    self.message = "Diagnostics written to revived.log".into();
                }
                target = self.saved;
                format!("DIAGNOSTICS\n{stats}\nLocal {:.2}, {:.2}, {:.2}\nF9  Log snapshot   F10  Tags: {}\nF6  Save position   F11  Return",here.x,here.y,here.z,if self.hide_tags {"off"} else {"on"})
            }
        };
        if apply {
            self.message = match target {
                Some(at)
                    if at.is_finite()
                        && here.distance(at) <= 35.0
                        && (at.z - here.z).abs() <= 3.0 =>
                {
                    unsafe { engine::set_ped_position(local, at, true) };
                    "Teleported local player".into()
                }
                // Far: load the destination's collision first, then land on its ground.
                Some(at) if at.is_finite() => {
                    self.travel = Some((at, Instant::now()));
                    format!("Loading the destination ({:.0} m)...", here.distance(at))
                }
                Some(_) => "Destination is not a valid position".into(),
                None => "No destination selected".into(),
            };
        }
        self.text = format!(
            "REVIved   F8 Close   F7 Tab   F9/F10 Browse\n\n{page}\n{}",
            self.message
        );
    }
}
