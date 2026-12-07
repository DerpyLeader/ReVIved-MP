//! A86 discovery probe: how a GTA VI car's paint is stored, so `VehicleState.colours` (B102) can be filled.
//!
//! GTA VI has no GTA V-style paint indices that we can name: the 816 ScriptHookVI names (A76) have no
//! GET/SET_VEHICLE_COLOURS. VIper models a car's look as **customisation items** ("recipes" in the SDK's names:
//! hashes, each with a slot, installed on the vehicle's appearance component) plus a **tint RGB** in the
//! drawable's shader parameters. This probe logs both for the nearest car, and (mode 2) tries a write, so a
//! runner job can tell which items are paint and whether the tint is the body colour.
//!
//! `REVIVED_PAINT_PROBE`: unset/0 = off (default, nothing runs); 1 = read only; 2 = read, then once per car:
//! set the tint to (255, 32, 32) and install the first allowed item that isn't installed, through VIper's
//! `ADD_VEHICLE_CUSTOM_ITEM` hash (`0xBAF45734DD937C4E`), then read back 3 s later. VIper and the SDK disagree
//! on that hash: the SDK calls `0xBAF4…` REMOVE_VEHICLE_RECIPE and `0xF8D9…` ADD_VEHICLE_RECIPE, VIper the
//! reverse. The readback settles it.
//!
//! The result goes into the dedicated report line as ` paint=...` (only while the probe is on).

use std::time::{Duration, Instant};

use viper_rt::{
    command::{self as cmd, Args, Handle},
    engine,
    layout::game as g,
};

#[derive(Default)]
pub struct PaintProbe {
    mode: u8,
    last_read: Option<Instant>,
    /// The car being watched (pointer) and when it was first seen.
    car: Option<(usize, Instant)>,
    /// Mode 2: (item tried, when written) once the write is done for this car.
    wrote: Option<(u32, Instant)>,
    /// Mode 2: the verdict for the current car, once read back.
    verdict: String,
    note: String,
}

impl PaintProbe {
    pub fn from_env() -> Self {
        let mode = std::env::var("REVIVED_PAINT_PROBE").ok().and_then(|v| v.trim().parse().ok()).unwrap_or(0);
        PaintProbe { mode, ..Default::default() }
    }

    pub fn on(&self) -> bool {
        self.mode > 0
    }

    /// Called from the world tick with the local player's ped (live, human). Reads every 2 s.
    pub fn tick(&mut self, local: usize) {
        if self.mode == 0 || self.last_read.is_some_and(|t| t.elapsed() < Duration::from_secs(2)) {
            return;
        }
        self.last_read = Some(Instant::now());
        // SAFETY: a live human ped (the caller checked); vehicles come from the live pool.
        let me = unsafe { engine::position(local) };
        let mine = unsafe { engine::ped_vehicle(local) };
        let near = mine.or_else(|| {
            engine::Pool::Vehicles
                .live()
                .into_iter()
                .map(|c| (unsafe { engine::position(c) }.distance(me), c))
                .filter(|(d, _)| *d < 15.0)
                .min_by(|a, b| a.0.total_cmp(&b.0))
                .map(|(_, c)| c)
        });
        let Some(car) = near else {
            self.note = "no car within 15 m".into();
            return;
        };
        if self.car.map(|(p, _)| p) != Some(car) {
            self.car = Some((car, Instant::now()));
            self.wrote = None;
            self.verdict.clear();
        }
        // SAFETY: `car` is a live vehicle from the pool (or the ped's own vehicle).
        let (tint, appearance, installed, allowed) = unsafe {
            (
                engine::vehicle_tint(car),
                engine::has_vehicle_appearance(car),
                engine::vehicle_installed_custom_items(car),
                engine::vehicle_custom_items(car),
            )
        };
        let q = |x: f32| (x.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
        let tint_s = tint.map_or("none".to_string(), |c| format!("{},{},{}", q(c[0]), q(c[1]), q(c[2])));
        // Installed items with their slot (from the allowed list; `?` = not in it).
        let slot_of = |h: u32| allowed.iter().find(|(a, _)| *a == h).map_or("?".to_string(), |(_, s)| s.to_string());
        let inst_s = installed.iter().take(16).map(|h| format!("{h:08x}/{}", slot_of(*h))).collect::<Vec<_>>().join(",");
        let mut slots: Vec<(u32, u32)> = Vec::new();
        for (_, s) in &allowed {
            match slots.iter_mut().find(|(k, _)| k == s) {
                Some((_, n)) => *n += 1,
                None => slots.push((*s, 1)),
            }
        }
        slots.sort();
        let slots_s = slots.iter().map(|(s, n)| format!("{s}:{n}")).collect::<Vec<_>>().join(",");

        if self.mode >= 2 && appearance {
            let since = self.car.map_or(Duration::ZERO, |(_, t)| t.elapsed());
            match self.wrote {
                None if since >= Duration::from_secs(4) => {
                    let pick = allowed.iter().map(|(h, _)| *h).find(|h| !installed.contains(h));
                    // SAFETY: (Handle, i32, i32, i32) and (Handle, u32) per VIper's layout; the appearance
                    // component exists (VIper's guard for ADD).
                    unsafe {
                        let h = Handle(engine::script_handle(car));
                        cmd::call(&g::SET_VEHICLE_TINT_RGB, Args::new().handle(h).u32(255).u32(32).u32(32), 0);
                        if let Some(item) = pick {
                            cmd::call(&g::ADD_VEHICLE_CUSTOM_ITEM, Args::new().handle(h).u32(item), 0);
                        }
                    }
                    self.wrote = Some((pick.unwrap_or(0), Instant::now()));
                }
                Some((item, at)) if self.verdict.is_empty() && at.elapsed() >= Duration::from_secs(3) => {
                    let tint_ok = tint.is_some_and(|c| q(c[0]) == 255 && q(c[1]) == 32 && q(c[2]) == 32);
                    let added = item != 0 && installed.contains(&item);
                    self.verdict = format!(
                        "write: tint_readback={} item={item:08x} add_0xBAF4={}",
                        if tint_ok { "yes" } else { "no" },
                        if item == 0 { "n/a".to_string() } else if added { "installed".to_string() } else { "not_installed".to_string() }
                    );
                }
                _ => {}
            }
        }
        // SAFETY: as above.
        let model = unsafe { engine::model_of(car) } as u32;
        self.note = format!(
            "car={model:08x} own={} appearance={} tint={tint_s} installed[{}]={inst_s} allowed[{}] slots={slots_s}{}{}",
            mine == Some(car),
            appearance,
            installed.len(),
            allowed.len(),
            if self.verdict.is_empty() { "" } else { " " },
            self.verdict
        );
    }

    /// ` paint=...` for the report line, or nothing while off.
    pub fn report(&self) -> String {
        if self.mode == 0 {
            String::new()
        } else {
            format!(" paint=[{}]", self.note)
        }
    }
}
