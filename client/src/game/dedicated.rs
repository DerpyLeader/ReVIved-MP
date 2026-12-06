//! Opt-in Xbox 1.0.2.1 remote bodies. The net tick publishes data only. All
//! entity and UI operations run on the input-dispatch home thread used by VIper.
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering::Relaxed};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use crate::core::{hook, session::GhostView};
use viper_rt::{
    command::{self as cmd, Args, Handle},
    engine,
    layout::{game as g, Link},
    math::Vec3,
    ui::{Arg, Movie},
};

#[derive(Clone)]
struct Peer {
    id: u8,
    name: String,
    at: Vec3,
    heading: f32,
    tag: Option<[f32; 2]>,
    camera: Option<super::Camera>,
    gait: f32,
    velocity: [f32; 3],
}

static INTERACTIVE: AtomicBool = AtomicBool::new(false);
static DESIRED: Mutex<Vec<Peer>> = Mutex::new(Vec::new());
static ALERTS: Mutex<VecDeque<String>> = Mutex::new(VecDeque::new());

pub fn announce(alerts: impl Iterator<Item = String>) {
    if let Ok(mut queue) = ALERTS.lock() {
        for alert in alerts {
            if queue.len() == 16 {
                queue.pop_front();
            }
            queue.push_back(alert);
        }
    }
}

static HOME: AtomicU32 = AtomicU32::new(0);
static CALLS: AtomicU64 = AtomicU64::new(0);
static WORLD: OnceLock<Mutex<World>> = OnceLock::new();
static LINK: OnceLock<Link> = OnceLock::new();

pub fn publish(views: &[GhostView], camera: Option<&super::Camera>, interactive: bool) {
    INTERACTIVE.store(interactive, Relaxed);
    if let Ok(mut dest) = DESIRED.lock() {
        dest.clear();
        for v in views {
            let [x, y, z] = v.state.pos;
            let at = Vec3::new(x as f32, y as f32, z as f32);
            if at.is_finite() && v.state.heading.is_finite() {
                dest.push(Peer {
                    id: v.id,
                    name: v.name.clone(),
                    at,
                    heading: v.state.heading,
                    camera: camera.copied(),
                    gait: (v.state.move_mode as u8).clamp(1, 3) as f32,
                    velocity: v.state.vel,
                    tag: camera
                        .and_then(|camera| camera.project([x, y, z + 0.88]))
                        .filter(|xy| xy.iter().all(|n| (0.0..=1.0).contains(n))),
                });
            }
        }
    }
}

pub fn install(base: usize) -> Result<(), String> {
    // Validate every game function used here in the mapped title. The SDK's
    // structures, virtuals and command signatures are pinned to the same revision.
    let sites = [
        g::CHEAT_PROCESS_PAD_INPUT,
        g::FIND_PLAYER_PED,
        g::GET_ARCHETYPE_FROM_HASH,
        g::PED_PARAMS_INIT,
        g::CREATE_PED_FROM_PARAMS,
        g::PED_POST_CREATE,
        g::STREAMING_REF_RELEASE,
        g::PED_DELETE,
        g::ENTITY_TO_SCRIPT_HANDLE,
        g::SCRIPT_HANDLE_TO_ENTITY,
        g::OUTFIT_REQUEST,
        g::ENTITY_SET_POSITION,
        g::LOCK_ENTER,
        g::LOCK_LEAVE,
        g::MEMORY_URL,
        g::GFX_CREATE_MOVIE,
        g::GAME_ALLOC,
        g::SF_MOVIE_VIEW_CTOR,
        g::UI_SCENE_CTOR,
        g::UI_SCENE_FIND,
        g::UI_SCENE_ADD,
        g::UI_SCENE_SET_VIEW,
        g::HASH32_NS,
        g::SCALEFORM_STORE_ADD_SLOT,
        g::SCALEFORM_STORE_ENTRY,
        g::MOVIE_COMPONENT_CTOR,
        g::MOVIE_DRAW_REGISTER,
        g::GFX_VALUE_RELEASE,
    ];
    let commands = [
        g::TASK_NAV_TO_COORD,
        g::OUTFIT_CREATE,
        g::OUTFIT_CAPTURE_PED,
        g::OUTFIT_REQUEST_ID,
        g::OUTFIT_REQUEST_IS_LOADED,
        g::PED_APPLY_OUTFIT_REQUEST,
        g::OUTFIT_RELEASE,
    ];
    for site in sites
        .into_iter()
        .chain(commands.into_iter().flat_map(|c| [c.handler, c.id]))
    {
        let mut bytes = vec![0; site.bytes.len()];
        if !site.is_known()
            || !super::mem::read_into(base + site.rva as usize, &mut bytes)
            || (bytes != site.bytes && !translated_lock(base, site))
        {
            return Err(format!("mapped title differs at {}", site.name));
        }
    }
    // Only the SDK's engine, command and UI routines are used. Those access
    // the title base directly. Rust allocations use the host DLL's allocator.
    let link = LINK.get_or_init(|| Link {
        game_base: base as u64,
        ..Link::unlinked()
    });
    unsafe {
        viper_rt::link::install(link);
    }
    WORLD.get_or_init(|| Mutex::new(World::default()));
    unsafe {
        hook::hook_entry(
            base + g::CHEAT_PROCESS_PAD_INPUT.rva as usize,
            &g::CHEAT_PROCESS_PAD_INPUT.bytes[..7],
            callback,
        )
    }
}

/// Larp rewrites the thread-local load in this function to its per-register
/// adapter. Verify the full untouched prefix, call site and target shape.
fn translated_lock(base: usize, site: viper_rt::layout::Site) -> bool {
    if site != g::LOCK_ENTER {
        return false;
    }
    let at = base + site.rva as usize;
    let mut code = [0; 27];
    let i = 18;
    if !super::mem::read_into(at, &mut code)
        || code[..i] != site.bytes[..i]
        || code[i] != 0xe8
        || code[i + 5..] != [0x0f, 0x1f, 0x40, 0]
    {
        return false;
    }
    let delta = i32::from_le_bytes(code[i + 1..i + 5].try_into().unwrap());
    let target = (at + i + 5).wrapping_add_signed(delta as isize);
    let mut thunk = [0; 17];
    super::mem::read_into(target, &mut thunk)
        && thunk[..12] == [0x65, 0x48, 0x8b, 4, 0x25, 0x58, 0, 0, 0, 0x48, 0x8d, 0x80]
        && thunk[16] == 0xc3
}

unsafe extern "C" fn callback(_: *mut hook::Regs) {
    CALLS.fetch_add(1, Relaxed);
    let tid = unsafe { windows_sys::Win32::System::Threading::GetCurrentThreadId() };
    if HOME
        .compare_exchange(0, tid, Relaxed, Relaxed)
        .is_err_and(|v| v != tid)
    {
        return;
    }
    let Ok(mut w) = WORLD.get().unwrap().try_lock() else {
        return;
    };
    let Ok(desired) = DESIRED.try_lock() else {
        return;
    };
    let mut peers = desired.clone();
    drop(desired);
    w.tick(&mut peers);
}

struct Actor {
    ptr: usize,
    generation: u32,
    outfit: Option<(u32, Instant)>,
    origin: Vec3,
    last_goal: Option<(Vec3, Instant)>,
    dressed: bool,
}

impl Actor {
    fn live(&self) -> bool {
        self.ptr != engine::local_ped()
            && engine::Pool::Peds.slot_of(self.ptr) == Some(self.generation)
    }
    fn release_outfit(&mut self) {
        if let Some((h, _)) = self.outfit.take() {
            unsafe {
                cmd::call(&g::OUTFIT_RELEASE, Args::new().u32(h), 0);
            }
        }
    }
    fn stream(&mut self, local: usize) {
        unsafe {
            let h = cmd::call(&g::OUTFIT_CREATE, &Args::new(), 1).u32();
            if h & 0xffff == 0xffff {
                return;
            }
            self.outfit = Some((h, Instant::now()));
            let capture = cmd::call(
                &g::OUTFIT_CAPTURE_PED,
                Args::new()
                    .handle(Handle(engine::script_handle(local)))
                    .u32(h),
                1,
            )
            .bool();
            if !capture || !engine::outfit_request(h) {
                self.release_outfit()
            }
        }
    }
    fn dress(&mut self) {
        let Some((h, at)) = self.outfit else { return };
        if at.elapsed() > Duration::from_secs(10) {
            self.release_outfit();
            return;
        }
        unsafe {
            let req = cmd::call(&g::OUTFIT_REQUEST_ID, Args::new().u32(h), 2);
            let (lo, hi) = (req.0[0], req.0[1] & 0xffff_ffff);
            if cmd::call(&g::OUTFIT_REQUEST_IS_LOADED, Args::new().u64(lo).u64(hi), 1).bool() {
                self.dressed = cmd::call(
                    &g::PED_APPLY_OUTFIT_REQUEST,
                    Args::new()
                        .handle(Handle(engine::script_handle(self.ptr)))
                        .u64(lo)
                        .u64(hi)
                        .bool(false),
                    1,
                )
                .bool();
                self.release_outfit();
            }
        }
    }
}

#[derive(Default)]
struct World {
    actors: BTreeMap<u8, Actor>,
    labels: BTreeSet<u8>,
    retry: BTreeMap<u8, Instant>,
    movie: Option<Movie>,
    ui_retry: Option<Instant>,
    extent: Option<[f32; 2]>,
    retiring: Vec<(usize, u32)>,
    retired: u64,
    furthest: f32,
    created: u64,
    removed: u64,
    drives: u64,
    tags: u64,
    alerts_shown: u64,
    last_alert: Option<Instant>,
    detail: String,
    menu: super::menu::Menu,
    menu_text: String,
}

impl World {
    fn tick(&mut self, peers: &mut [Peer]) {
        let local = engine::local_ped();
        let local_ok =
            engine::Pool::Peds.slot_of(local).is_some() && super::puppet::human_ped(local);
        self.retiring.retain(|(ptr, generation)| {
            let live = engine::Pool::Peds.slot_of(*ptr) == Some(*generation);
            if !live {
                self.retired += 1;
            }
            live
        });
        self.actors.retain(|id, a| {
            if peers.iter().any(|p| p.id == *id) && a.live() {
                return true;
            }
            a.release_outfit();
            if a.live() {
                unsafe { engine::delete_ped(a.ptr) };
                self.retiring.push((a.ptr, a.generation));
                self.removed += 1;
            }
            false
        });
        self.retry.retain(|id, _| peers.iter().any(|p| p.id == *id));
        for p in peers.iter_mut() {
            p.tag = None;
            if !local_ok {
                continue;
            }
            if !self.actors.contains_key(&p.id)
                && self
                    .retry
                    .get(&p.id)
                    .is_none_or(|t| t.elapsed() >= Duration::from_secs(2))
            {
                self.retry.insert(p.id, Instant::now());
                let hash = unsafe { engine::model_of(local) };
                if let Some(model) =
                    engine::lookup_model(hash).filter(|m| m.kind == g::archetype::TYPE_PED)
                {
                    // The current player's own live model is already resident.
                    let ptr = engine::create_ped(model.id, p.at, p.heading);
                    if let Some(generation) =
                        engine::Pool::Peds.slot_of(ptr).filter(|_| ptr != local)
                    {
                        let mut actor = Actor {
                            ptr,
                            generation,
                            outfit: None,
                            origin: p.at,
                            last_goal: None,
                            dressed: false,
                        };
                        actor.stream(local);
                        self.actors.insert(p.id, actor);
                        self.created += 1;
                    } else {
                        self.detail = "game refused spawn".into()
                    }
                } else {
                    self.detail = "local model unavailable".into()
                }
            }
            if let Some(actor) = self.actors.get_mut(&p.id) {
                self.furthest = self
                    .furthest
                    .max(unsafe { engine::position(actor.ptr) }.distance(actor.origin));
                actor.dress();
                let pos = unsafe { engine::position(actor.ptr) };
                p.tag = p
                    .camera
                    .and_then(|cam| cam.project([pos.x as f64, pos.y as f64, pos.z as f64 + 0.88]))
                    .filter(|xy| xy.iter().all(|n| (0.0..=1.0).contains(n)));
                let mut goal = p.at;
                if p.velocity.iter().all(|v| v.is_finite()) {
                    goal.x += (p.velocity[0] * 0.45).clamp(-2.0, 2.0);
                    goal.y += (p.velocity[1] * 0.45).clamp(-2.0, 2.0);
                }
                if pos.distance(goal) > 0.45
                    && actor.last_goal.is_none_or(|(last, time)| {
                        time.elapsed() >= Duration::from_millis(450)
                            && (last.distance(goal) > 0.65
                                || time.elapsed() >= Duration::from_secs(3))
                    })
                {
                    let handle = Handle(unsafe { engine::script_handle(actor.ptr) });
                    unsafe {
                        cmd::call(
                            &g::TASK_NAV_TO_COORD,
                            Args::new().handle(handle).vec3(goal).f32(p.gait),
                            0,
                        );
                    }
                    actor.last_goal = Some((goal, Instant::now()));
                    self.drives += 1;
                }
            }
        }
        let roster: Vec<_> = peers
            .iter()
            .map(|p| super::menu::Player {
                id: p.id,
                name: &p.name,
                at: self
                    .actors
                    .get(&p.id)
                    .filter(|a| a.dressed)
                    .map(|a| unsafe { engine::position(a.ptr) }),
            })
            .collect();
        let stats = format!(
            "Peers {}   Bodies {}   Tasks {}   Freed {}   Tags {}   Alerts {}",
            roster.len(),
            self.actors.len(),
            self.drives,
            self.retired,
            self.labels.len(),
            self.alerts_shown
        );
        self.menu.poll(
            &roster,
            if local_ok && INTERACTIVE.load(Relaxed) {
                local
            } else {
                0
            },
            &stats,
        );
        self.tags(peers);
    }

    fn tags(&mut self, peers: &[Peer]) {
        if self.movie.is_none()
            && (self.menu.open
                || peers.iter().any(|p| p.tag.is_some())
                || ALERTS.try_lock().is_ok_and(|q| !q.is_empty()))
            && self
                .ui_retry
                .is_none_or(|t| t.elapsed() >= Duration::from_secs(2))
        {
            self.ui_retry = Some(Instant::now());
            self.extent = movie_extent();
            if self.extent.is_none() {
                return;
            }
            match unsafe {
                Movie::create(
                    include_bytes!("../overlay/nametags/tags.gfx"),
                    "revived_player_tags",
                    0x7100,
                )
            } {
                Ok(m) => self.movie = Some(m),
                Err(e) => self.detail = e.into(),
            }
        }
        let Some(m) = &mut self.movie else { return };
        if !m.ready() {
            return;
        }
        if !m.on_screen() {
            if let Err(e) = m.show() {
                self.detail = e.into();
                return;
            }
        }
        if self
            .last_alert
            .is_none_or(|t| t.elapsed() >= Duration::from_secs(4))
        {
            if let Ok(mut queue) = ALERTS.try_lock() {
                if let Some(msg) = queue.front() {
                    if m.invoke("root.joinAlert", &[Arg::Str(msg)]) == Some(true) {
                        queue.pop_front();
                        self.last_alert = Some(Instant::now());
                        self.alerts_shown += 1;
                    }
                }
            }
        }
        if self
            .last_alert
            .is_some_and(|t| t.elapsed() >= Duration::from_secs(4))
            && m.invoke("root.joinAlert", &[Arg::Str("")]) == Some(true)
        {
            self.last_alert = None;
        }
        if self.menu_text != self.menu.text
            && m.invoke("root.debugMenu", &[Arg::Str(&self.menu.text)]) == Some(true)
        {
            self.menu_text.clone_from(&self.menu.text);
        }
        self.labels.retain(|id| {
            if !self.menu.hide_tags
                && self.actors.get(id).is_some_and(|a| a.dressed)
                && peers.iter().any(|p| p.id == *id && p.tag.is_some())
            {
                return true;
            }
            m.invoke(
                "root.playerTag",
                &[
                    Arg::Int(*id as i32),
                    Arg::Str(""),
                    Arg::Num(0.),
                    Arg::Num(0.),
                    Arg::Bool(false),
                ],
            ) != Some(true)
        });
        for p in peers.iter() {
            if self.menu.hide_tags || !self.actors.get(&p.id).is_some_and(|a| a.dressed) {
                continue;
            }
            if let Some([x, y]) = p.tag {
                if m.invoke(
                    "root.playerTag",
                    &[
                        Arg::Int(p.id as i32),
                        Arg::Str(&p.name),
                        Arg::Num((x * self.extent.unwrap()[0]) as f64),
                        Arg::Num((y * self.extent.unwrap()[1]) as f64),
                        Arg::Bool(true),
                    ],
                ) == Some(true)
                {
                    self.labels.insert(p.id);
                    self.tags += 1;
                } else {
                    self.detail = "tag movie call failed".into();
                }
            }
        }
    }
}

// The game renders embedded movies at its HUD resolution, which can be larger
// than the output window. Use the same live view extent used to create our movie.
fn movie_extent() -> Option<[f32; 2]> {
    use super::mem::{global_ptr, ptr_ok, read};
    use g::{movie_view as view, ui_scene as scene};
    let mgr = global_ptr(g::UI_SCENE_MGR as usize)?;
    let count = unsafe { read::<u32>(mgr + scene::MGR_SCENE_COUNT) }.min(256);
    let array = unsafe { read::<usize>(mgr + scene::MGR_SCENES) };
    if !ptr_ok(array) {
        return None;
    }
    (0..count).find_map(|i| unsafe {
        let s = read::<usize>(array + i as usize * 8);
        if !ptr_ok(s) {
            return None;
        }
        let v = read::<usize>(s + scene::VIEW);
        if !ptr_ok(v) {
            return None;
        }
        let size = read::<[f32; 2]>(v + view::EXTENT);
        size.iter()
            .all(|n| (1.0..=16384.0).contains(n))
            .then_some(size)
    })
}

pub fn take_menu_log() -> Option<String> {
    WORLD.get()?.try_lock().ok()?.menu.log.take()
}

pub fn report() -> String {
    let Some(w) = WORLD.get().and_then(|m| m.try_lock().ok()) else {
        return "dedicated: busy".into();
    };
    let dressed = w.actors.values().filter(|a| a.dressed).count();
    format!("dedicated: home={} calls={} bodies={} created={} dressed={} drives={} removed={} tags={} shown={} alerts={} freed={} max_travel={:.2}m viewport={:?} {}",
        HOME.load(Relaxed), CALLS.load(Relaxed), w.actors.len(), w.created, dressed, w.drives, w.removed, w.tags, w.labels.len(), w.alerts_shown, w.retired, w.furthest, w.extent, w.detail)
}
