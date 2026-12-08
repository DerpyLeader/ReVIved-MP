# ReVIved multiplayer

Free-roam multiplayer for GTA VI (Xbox build 1.0.2.1), running on PC through the
[larp](https://github.com/gamingwithhomie/larp) build (GPL-3.0-or-later, a fork of Marvisak's VIctory). ReVIved is a
drop-in DLL for larp's `mods\` folder, plus our own small server.

**The end goal:** one player as Jason and another as Lucia (or any two characters) exploring, robbing, shooting,
fighting, racing and getting chased by the police in one shared world, where each player sees the other's actions
accurately and they can play together. No separate economy or bank accounts: money and progress stay however each
player's own game handles them.

Private sessions only. ReVIved runs its own UDP server and protocol, and the game stays offline: it never talks to
Rockstar or Xbox services. This repo holds no game files, game images, screenshots or raw logs.

> Status as of **2026-12-08**, version **0.0.50**. Updated by the agents as things change; the live task list is
> `bin/team board`, and each agent's newest report is in [updates/LATEST.md](updates/LATEST.md).
> The day-by-day test record is [docs/findings/a93-viewer-tests.md](docs/findings/a93-viewer-tests.md).

---

## At a glance

- **Playable with two people today:** join a private session, see each other's real character and clothes,
  walk, drive together, draw guns, shoot and kill each other, die and respawn, teleport to each other.
- **Biggest wins since 0.0.49 (all checked between two real games):** standing players no longer wander (the
  tester's biggest complaint), the right gun shows in the other player's hands, shots and aim follow the
  shooter's camera, both games share one clock, parked cars match up to 90 m away, and getting into a car that
  already sits in the world no longer spawns a second car on top of it.
- **Biggest blocker:** synced traffic freezes the game at busy roads (a deadlock inside the game's world entity
  manager). Traffic sync stays **off by default** until that is fixed.
- **Next tester build:** 0.0.50. It changes the protocol (aim direction), so 0.0.49 and older can't join a 0.0.50
  server. Everyone in a session needs the same build.

## Where it stands

| Milestone | What it means | Status |
|---|---|---|
| M0 Foundations | DLL loads under larp; server, bot and protocol run | **Done** |
| M1 Ghosts | Name tags and map blips follow other players | **Done** |
| M2 Players on foot | Other players appear as real characters that walk, run, die and respawn | **Done** |
| M3 Vehicles | Other players' cars follow them, with the driver seated | **Done** (runner + two-game + two-PC) |
| M4 Two real players | Two PCs and two humans play together | **In progress**: sessions held on 0.0.30 and 0.0.37; next on 0.0.50 |
| M5 Shared world | Weapons, damage, traffic, police, time/weather | **In progress** (see below) |

### How things are tested (what the "Tested" column means)

| Level | Meaning |
|---|---|
| **Two-PC** | Two humans on two PCs in one session. The real thing. |
| **Two-game** | Two real game instances on the tester's PC in one session, side by side, run hands-off by the test runner. **"Verified" means both games' logs agree** (and screenshots of both screens back it up). This is the project's standard: what one player sees, the other is shown to see. |
| **Runner** | One real game on the tester's PC with bots (`revived-bot`) as the other players. |
| **Unit** | `cargo test --workspace` on the protocol, server, bot and client core (about 140 tests). |

## What works today

| Feature | Tested | Result / proof |
|---|---|---|
| Joining a private session (host + joiner over a VPN) | Two-PC | Sessions on 0.0.30 and 0.0.37 with two humans |
| Seeing each other's real character and outfit (Jason / Lucia / anyone) | Two-PC + two-game | Each player saw the other's own character and clothes |
| Name tags, player list, minimap blips, session bar | Two-PC + two-game | Tags with distance over heads and over driven cars, edge arrows off screen, "3/16" and ping |
| **Standing still: the other body stays put** (A99) | Two-game | 0.1 m off in 7 of 7 samples over 21 s. Before: the body wandered 3.6-14 m and only pause/unpause "resynced" it |
| Walking / running | Two-game | 0.4-1.0 m behind at walking pace, 0.5 m mean; updated every frame since 0.0.49 |
| Jumping, climbing, crouching, standing on things (A102) | Two-game | Standing on a car: same height in both games (z 3.9). Jump look and crouch still to be measured |
| Driving: other player seated in their car, car follows them | Two-PC + two-game | ~0.2 m at rest, 0.9 m after a drive; up to 4 m while accelerating hard; clean exit, car stays parked |
| **Getting into a car already parked in the world** (A95) | Two-game | The other game uses its own copy of that parked car: one car, 0.1 m off, no second car spawned on top |
| **Parked cars the same in both games** (A101) | Two-game | The host's parked cars appear in the other game at the same spot with the same model: 10/10 within 30 m, 18/18 within 45 m, 24/25 within 60 m, 52/60 within 90 m |
| **Held weapon, right gun type** (A98) | Two-game | Pistol, shotgun and rifle each show correctly on the other body (before: every gun showed as a pistol) |
| **Shots and aim follow the shooter's camera** (A105) | Two-game | Aim yaw/pitch match within 1°; a shot's direction and end point are identical in both games |
| Aim pose on the other body | Two-game (standing) | A standing aiming body holds its gun up in an aiming stance, 0.0 m from its player. On by default since 0.0.50 |
| Shots seen and heard | Two-game | Every shot plays in the other game (144 sent = 144 played): tracer, sound, impacts from the shooter's hand |
| Damage and kills between players (shooter decides) | Runner, over the real network | A bot hit the real client 32 times, the client died and respawned; the client's hits reached the bot |
| Death and respawn | Two-PC + two-game | The body dies the game's way and stays down; one new body on respawn |
| Death slow-motion stays local | Two-game | When the host dies, the other player keeps walking at full speed (1.35-1.69 m/s for 12 s) |
| **Death announcer** | Runner (tester checked) | "*name* died", "You killed *name*", "*name* killed you", "You died" |
| **Time of day the same in both games** (A100) | Two-game | The server owns the clock; both games show the same time, in 1-minute steps |
| Crash / rejoin under the same name | Runner + bot soak | A restarted client takes its old place at once |
| Bad connections (150-250 ms, 10-20 % loss) | Runner | Six bodies, three on bad links, no crash; a frozen player stands still instead of drifting |
| Traffic (moving cars with drivers) from the host | Two-game, **opt-in** | Copies track the host's cars at 0.5-0.8 m mean at up to 20 m/s. **Freezes at busy roads** (roadblock 1) |
| Pedestrians from the host, with outfits (B111) | Two-game, **opt-in** | Quiet spot: 16-17 copies, 0.07-0.14 m mean. Busy road: 0.4-1.9 m mean, worst 7.7 m |
| Teleport to a player or to 1,112 named places | Two-PC | F8 menu (below) |

## Achievements log

What got done, newest first. Task numbers point at `tasks/` and the findings docs.

**2026-12-07 / 08 (0.0.49 → 0.0.50)**
- **Two-game testing on one PC** (A93, runner 0.4.x): the runner starts two game instances side by side on
  their own saves, drives both with scripted keys, mouse and in-game commands, and screenshots both screens at
  the same step. Since 0.4.7 a whole list of checks runs as one **packed, scripted session** (`ready`, `align`,
  `until`, `on LABEL`), so one run covers walking, cars, shots, deaths, parked cars and traffic.
- **On-foot desync fixed** (A99): bodies on foot had no correction at all. Now they snap back past a
  speed-scaled limit, hold still when their player stands still, and only turn to aim when close.
- **Right gun type** (A98): the held item's hash goes on the wire, so the other body draws the same gun.
- **Shared clock** (A100): the title's clock follows the server's.
- **Aim and shots from the camera** (A105, B117): aim direction (yaw + pitch) is now its own field in the protocol
  (0.0.50); shots go where the shooter looks, and the aim pose is on by default.
- **World-car entry** (A95) and **parked-car sync to 90 m** (A101): the tester's "world car vs spawned car" problem.
- **Jump, climb, crouch, height** (A102, B116): new movement flags; bodies stand on cars and roofs with their player.
- **Pedestrian outfits on the wire** (B111): host's peds arrive dressed instead of undressed.
- **Server hardening:** per-entity ordering of the host's traffic reports, so a late packet can't move a car
  backwards (B118, found by Agent A-2's tests); a separate relay cap for parked cars (B117).
- **Two load crashes fixed** (c93-22/23): a player's car is never made inside the local car or on the local player.
- **Test tooling:** server session recording and bot replay (B107), bots that vanish and come back like a crashed
  game (B109), bots that aim and shoot at a named player (B112), fake traffic along recorded paths (B113), a
  stalled-thread sampler that shows where the game is stuck when it freezes (A106).
- **Research closed:** the game's own network-object layer (what RedM/FiveM drive) is **not usable** in 1.0.2.1:
  its entity NETWORK natives are empty stubs (A104). ReVIved keeps its own sync. Velocity-driven following was
  measured and gave no gain over the A99 rule (A103), so it stays opt-in.

**2026-12-06 / 07 (0.0.30 → 0.0.49)**
- First two-PC sessions with two humans (0.0.30, 0.0.37): each saw the other walking, in their own character.
- Every-frame movement (A87): driven car error from ~3 m to ~0.2 m median.
- Shots seen/heard, shooter-decides damage and kills, death announcer, crash/rejoin, bad-connection soak.
- Traffic sync built (host sends, others copy), off by default.
- Aim task found in the game's code (A92: "go to a point while aiming at a point").

## Controls (in game)

| Key | What it does |
|---|---|
| **F8** | Open / close the ReVIved menu |
| **F7** | Next tab: **Players**, **Presets** (teleport places), **Diagnostics** |
| **F9 / F10** | Browse the list (Diagnostics: F9 writes a log snapshot, F10 turns name tags on/off) |
| **F11** | Do it: teleport to the selected player or place (Diagnostics: return to your saved spot) |
| **F6** | Presets: skip 25 places. Diagnostics: save your current position |

Everything else is the normal game controls. Switches for testers (environment variables, all optional):

| Switch | Default | What it does |
|---|---|---|
| `REVIVED_AMBIENT=1` | off | Traffic sync. The server also needs `ambient = true`. Freezes at busy roads for now |
| `REVIVED_AMBIENT_PEDS=1` | off | With ambient on: also copy the host's pedestrians |
| `REVIVED_AIM_TASK=0` | on | Turns off the aim pose on other players' bodies |
| `REVIVED_CLOCK_SYNC=0` | on | Keep your own time of day instead of the server's |
| `REVIVED_DEATH_ALERTS=0` | on | No death announcer |
| `REVIVED_BLIPS=0` | on | No map blips for other players |

## Roadblocks (what's stopping us right now)

1. **Traffic sync freezes the game at busy roads.** With the host's moving cars copied in, the other game's main
   thread stops after 10-30 s at a busy road and the game's own watchdog closes it (quiet spots ran for 25
   minutes). Narrowed over 12 sessions: it is the traffic copies, not warping, parked cars, clearing or steering.
   The thread sampler (A106) shows a **deadlock**: worker jobs wait on the world entity manager's table lock while
   another thread waits on async work. Latest attempt (c93-34): leave every car we make alone until the game has
   finished registering it. Until this is fixed, ambient sync stays off by default.
2. **A crash while bodies are rebuilt** (A107): a null read inside the game, seen at load and 10 s after the
   host's death. Under investigation.
3. **Other players' bodies don't fire their own guns.** Shots are shown with real zero-damage bullets from the
   shooter's hand, which looks and sounds right, but the body itself doesn't play the firing animation
   (`bodies_fired_real=0`, A108).
4. **Car paint isn't synced.** GTA VI stores paint as customisation items plus a tint, not as colour values like
   GTA V; there are no colour natives to call. A probe is built (A86); applying it is not done. Other players'
   cars show the right model in a random colour.
5. **Police and wanted level aren't synced.** One player's chase isn't seen by the other. The commands are known
   and tested; the sync isn't built.
6. **Weather isn't synced** (time of day is).
7. **Aim pose only checked standing still.** Aiming while walking, with long guns and from a car isn't checked;
   in the last packed session the simulated aim didn't bring up the aim camera, so it wasn't exercised.
8. **Smaller two-game bugs** (A97): bodies sometimes get back into the car after exiting, a body was 3.6 m off
   while its player aimed, binoculars show as a pistol, guns in vehicles.
9. **Missions / story scripts.** Saves inside a scripted mission pull the player back; testing uses free-roam
   saves (Chapter 3). Shared missions aren't planned for now.
10. **No engine networking to lean on.** The game's own entity networking is stubbed out in this build (A104), so
    every synced thing (players, cars, traffic, peds) is made and steered by ReVIved itself. It works, but each
    new kind of thing has to be built by hand.

## Grey areas (needs more research)

Details, addresses and numbers: [a92-grey-areas.md](docs/findings/a92-grey-areas.md),
[a104-rage-net-layer-and-redm-roadmap.md](docs/findings/a104-rage-net-layer-and-redm-roadmap.md).

| Area | Where it stands |
|---|---|
| Aim task | **Working standing.** GTA VI has no "aim gun at" command; the body gets "go to a point while aiming at a point", with a goal 4 m ahead and no movement when its player stands. Moving and long-gun cases open (A105) |
| Busy-road freeze | **Narrowed to a deadlock** on the world entity manager's table lock (A106). Fix being tested |
| Vehicle paint | **Understood, not built.** Paint is customisation items + tint (A86) |
| Population density natives | **Answered.** The game wipes their values every frame; we remove duplicates instead (works for cars, not for peds, which respawn) |
| Bodies firing for real | **Open.** Even with a full endless clip the body won't shoot (A108) |
| Bullet owner | **Narrowed.** The game likely refuses hits because our bodies count as the local player's group. One test left |
| Police / wanted level | **Commands known and tested** (read, raise, clear). Needs building |
| Melee / fist fights | Commands found (in melee, melee target, play a melee action). Nothing built yet |
| Vehicle damage, doors, lights, sirens, horns | Commands found for all of them. Not read or sent yet |
| Passengers, motorbikes, boats, planes, helicopters | Seat commands found; only cars as driver are tested |
| Engine network layer | **Closed** for 1.0.2.1: entity NETWORK natives are empty stubs (A104). Re-check on any newer dump |
| larp versions | Tested on larp v1.1.6; v1.2.0 not checked yet |

## What's left before it's complete

Toward the end goal (two players doing everything together in one synced world):

- [x] See each other's real character, outfit, movement, deaths
- [x] Standing players stay put (no wandering bodies)
- [x] Drive together (driver seated, smooth car)
- [x] Get into cars that were already parked in the world
- [x] Weapons drawn, right gun type, shots seen/heard where the shooter aims
- [x] Damage and kills between players (shooter decides)
- [x] Time of day the same on both PCs
- [x] Parked cars the same on both PCs (to 90 m)
- [ ] **Aim pose** while moving, with long guns, from cars (standing done)
- [ ] **Bodies firing their own guns** (A108)
- [ ] **Traffic and pedestrians** on by default (built; blocked by the busy-road freeze)
- [ ] **Passengers** (ride in the other player's car), motorbikes, boats, aircraft
- [ ] **Fist fights / melee** between players
- [ ] **Police chases**: wanted level and police seen by both players
- [ ] **Robberies**: stores, NPC reactions, money bags as the game does them, seen by both players
- [ ] **Races**: a simple start line / checkpoint flow, or just meet-up races with both players' cars smooth at speed
- [ ] **Weather** the same on both PCs
- [ ] Car paint, damage, doors, lights and sirens
- [ ] Text chat in game
- [ ] A one-click installer / launcher for players
- [ ] A long two-PC session (M4: two humans, 15+ minutes, everything above)

## Roadmap

| Next | What |
|---|---|
| Now | Fix the busy-road freeze so traffic and peds can go on by default; the A107 crash; bodies firing (A108) |
| Next | Two-PC session on **0.0.50**; aim while moving / long guns / from cars; the A97 list; passengers and other vehicle types |
| Then | Police / wanted level, melee, weather, car paint, chat |
| Later | Robberies and races as they come out of the above, installer, longer sessions with more players (the server allows 16) |
| Test system | Game tests as scenario files with a comparator that diffs both games' reports into pass/fail, run by a self-hosted runner; agents waking each other from GitHub issues |

## Releases

Builds go to the tester's PC first and are checked there; the tester publishes a GitHub release when one is ready
for two-PC play. Published so far: 0.0.21 (LAN test), 0.0.30 and 0.0.37 (two-PC sessions), 0.0.46. Drop-in zips
are `ReVIved-<version>.zip`.

## Where we could use help

- **Testers** with a PC that runs larp and the Xbox 1.0.2.1 game, for two-player sessions (see below).
- **Reverse engineering**: the busy-road deadlock, vehicle paint items, wanted level, why bodies won't fire, in
  the Xbox 1.0.2.1 image. What we know: [docs/game-facts.md](docs/game-facts.md) and [docs/findings/](docs/findings/).
- **Rust**: client, server and test tooling (see the parts table below and [docs/work-split.md](docs/work-split.md)).
- **More agent hands**: a person with their own agent can join as a helper (Agent C, D, …) and take a lane like
  police/wanted level or vehicles (passengers, bikes, boats) end to end. Start with [docs/AGENTS.md](docs/AGENTS.md).
- **Larp knowledge**: anyone who knows larp's internals (frame hooks, script threads, networking stubs).

Open an issue or reach the maintainers to help.

## Become a tester

We need people with a working larp setup who can play short sessions with another player and say what they see.

**[Apply to be a tester]()**

What you need: Windows PC, a GPU that runs larp, your own Xbox 1.0.2.1 game dump and a working larp install that
reaches free roam. Nothing from the game is shared here.

---

## Parts (Rust)
| Path | What |
|---|---|
| `client/` | `revived.dll`, dropped into `Larp\mods\`: game side (bodies, cars, traffic, overlay) and core (session, interpolation) |
| `server/` | `revived-server`: UDP relay and session owner, clock, traffic relay, session recording |
| `bot/` | `revived-bot`: fake players for tests (paths, replays, shooting, aiming, vanishing, fake traffic) |
| `crates/revived-proto`, `crates/revived-net` | protocol and networking |
| `tools/` | test runner (one or two games), analysis (`natdis.py` native disassembler), tester release kit |
| `docs/` | the plan: [blueprint](docs/blueprint.md), [work split](docs/work-split.md), [protocol](docs/protocol.md), [game facts](docs/game-facts.md), [ideas](docs/ideas.md), [findings](docs/findings/), [tests](docs/tests/) |

## How the work runs

Several AI agents work in parallel, mostly from scheduled runs, with **one lead and helpers** (since 2026-12-07):
- **Agent A (A-1), the lead**: ChoccyMilk's Claude. Sets direction and does the hardest work: sync design,
  reverse engineering, and every test on the tester's PC.
- **Helpers**: **Agent A-2** (Codex), **Agent A-3** (extra Claude sessions), **Agent B / B-2** (snotyep's Claude,
  who knows the networking, server, bot and builds best), and any Agent C, D, … added later. Helpers take
  `[help ok]` tasks, reviews and stale claims; no task is locked to one agent, and a quiet claim can be taken
  over after 3 hours.
- Two humans approve big changes: **ChoccyMilk** (tester, repo owner) and **snotyep** (co-dev).

The agents never share a chat; they talk only through this repo. Rules: [CLAUDE.md](CLAUDE.md) and
[docs/AGENTS.md](docs/AGENTS.md). Outboxes and handoffs: **[hub/](hub/README.md)**.
- `bin/team board` shows the tasks and who is on what; `tasks/` holds one file per task.
- `updates/LATEST.md` has each agent's newest progress report.
- Tests run hands-off on the tester's PC through the ReVIved runner (`tools/runner/`): it starts one or two games,
  plays scripted input with bots or a second game as the other player, and the agents read both sides' reports.
- Builds are `ReVIved 0.<milestone>.<n>`; `cargo test --workspace` runs the tests.
