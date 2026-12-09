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

## Where ReVIved comes from: xVIce

ReVIved takes heavy inspiration from **xVIce**, an earlier project of ours in
[snotyep/team-workspace](https://github.com/snotyep/team-workspace) that has since been cancelled. xVIce was the
single-player effort to run this same game build on PC; ReVIved is what grew out of it. What came over:

- **What we know about the game.** Most of [docs/game-facts.md](docs/game-facts.md) (build 1.0.2.1) was found
  for xVIce and is used here as it was.
- **How the mod gets into the game.** The per-frame hook ReVIved first ran on is one xVIce already hooked, and
  the call-hook code is a port of xVIce's loader (GPL-3.0, the same license).
- **Design habits.** Plain threads and no async runtime, and a title that is kept offline, both as in xVIce.
- **The launcher.** ReVIved's launcher is the successor of xVIce's launcher 1.x and keeps its look (the neon
  palm, its colours, the left rail) and its way of reading saves. See [launcher/README.md](launcher/README.md).
- **Hands-off testing.** The runner in [tools/runner/](tools/runner/README.md) follows the test runner first
  built for xVIce.
- **How the work is organised.** The task board, progress logs and the rules for several agents working in one
  repository were copied from team-workspace.

> Status as of **2026-12-08**, version **0.0.65**. Updated by the agents as things change; the live task list is
> `bin/team board`, and each agent's newest report is in [updates/LATEST.md](updates/LATEST.md).
> The test record, run by run, is [docs/findings/a93-viewer-tests.md](docs/findings/a93-viewer-tests.md).

---

## At a glance

- **One shared world, not just shared players.** Since 0.0.52 one player's game supplies the traffic and
  pedestrians for everyone nearby ("world sync"), so all players see the same cars and people, in the same
  clothes, doing the same things. Kill or knock down a pedestrian on one screen and it happens on every screen.
- **Police work across players.** The player with a wanted level supplies their area's world while it lasts, so
  the police chase that player whoever it is, and the officers' shots reach everyone.
- **Cars look the same everywhere:** model, variant, paint and parts (52 of 52 copies identical), plus doors,
  tyres, windows and damage.
- **The busy-road freeze is fixed** (0.0.51). It was a bug in how the game tracks newly made vehicles, found in
  the game's own code. Sessions have since run 5+ minutes at the busiest road with ~300 cars made.
- **Same time of day and weather** for everyone.
- **Tester build:** 0.0.65 (passed a full two-game run). Everyone in a session needs this exact build: the
  server refuses clients older than 0.0.64. Not yet published as a GitHub release.

## Where it stands

| Milestone | What it means | Status |
|---|---|---|
| M0 Foundations | DLL loads under larp; server, bot and protocol run | **Done** |
| M1 Ghosts | Name tags and map blips follow other players | **Done** |
| M2 Players on foot | Other players appear as real characters that walk, run, die and respawn | **Done** |
| M3 Vehicles | Other players' cars follow them, with the driver seated | **Done** (runner + two-game + two-PC) |
| M4 Two real players | Two PCs and two humans play together | **In progress**: sessions held on 0.0.30 and 0.0.37; the 0.0.65 kit supports 2-16 players |
| M5 Shared world | Weapons, damage, traffic, pedestrians, police, time/weather | **Mostly built** (see below) |

### How things are tested

| Level | Meaning |
|---|---|
| **Two-PC** | Two humans on two PCs in one session. The real thing. |
| **Two-game** | Two real game instances on the tester's PC in one session, side by side, run hands-off by the test runner. **"Verified" means both games' logs agree**, backed by screenshots of both screens. This is the project's standard: what one player sees, the other is shown to see. |
| **Runner** | One real game on the tester's PC with bots (`revived-bot`) as the other players. |
| **Unit** | `cargo test --workspace`: 159 tests on the protocol, server, bot and client core, all passing. |

Since 0.0.50 the runner packs a whole list of checks into one scripted two-game session (players walk, drive,
shoot, die, get wanted, change areas), so each build is checked end to end before it reaches the tester.

## What works today

### Players

| Feature | Tested | Result / proof |
|---|---|---|
| Joining a private session over a VPN (Radmin or Hamachi), 2-16 players | Two-PC | Sessions on 0.0.30 and 0.0.37 with two humans; one-click `Host-Server` / `Join-Larp` scripts |
| Seeing each other's real character and outfit (Jason / Lucia / anyone) | Two-PC + two-game | Each player sees the other's own character and clothes |
| Name tags, player list, minimap blips, top bar | Two-PC + two-game | Tags with distance; the top bar shows players, ping and (0.0.65) whose area you are in |
| Standing still: the other body stays put | Two-game | 0.1 m off (was wandering 3.6-14 m before 0.0.50) |
| Walking / running | Two-game | 0.4-1.0 m behind at walking pace |
| Jumping, climbing, standing on things | Two-game | Standing on a car roof: same height in both games |
| Driving: other player seated in their car | Two-PC + two-game | ~0.2 m at rest, under 1 m after a drive; clean exit |
| Getting into a car already parked in the world | Two-game | The other game uses its own copy of that car: one car, 0.1 m off |
| Held weapon, right gun type | Two-game | Pistol, shotgun, rifle each correct on the other body |
| Aim direction and shots follow the shooter's camera | Two-game | Aim within 1°; a shot's end point identical in both games; standing aim pose shown |
| Shots seen and heard | Two-game | Every shot plays on the other screen (144 sent = 144 played) |
| Damage and kills between players (shooter decides) | Runner, over the real network | Hits land both ways; the victim dies and respawns |
| Death, respawn, death announcer; death slow-motion stays local | Two-PC + two-game | The other player keeps full speed while you're in slow-motion |
| Crash / rejoin under the same name | Runner + bot soak | A restarted client takes its old place at once |
| Bad connections (150-250 ms, 10-20 % loss) | Runner | No crash; a frozen player stands still instead of drifting |
| Teleport to a player or to 1,112 named places | Two-PC | F8 menu; far teleports wait for the ground to load |

### The world (world sync)

| Feature | Tested | Result / proof |
|---|---|---|
| Traffic: the host's moving cars, with drivers | Two-game | Copies 0.5-0.8 m from the host's at up to 20 m/s; 5 min at the busiest road, no freeze |
| Pedestrians: same people, same place, same pace | Two-game | 0.15-1.0 m from the original on average; up to 60 walker copies per player (49-55 of the host's 59 within 100 m) |
| Pedestrians' activities | Two-game | Scenarios taken in place (standing, leaning), walking pace matched |
| **Pedestrians' clothes** (0.0.64) | Two-game | Dressed from the game's own outfit asset: 36/36, 43/43, 57/58 identical (0.0.63: 4 of 52). A copy isn't drawn until dressed |
| Killed or knocked down on any screen → same on every screen | Two-game | Both ways, host and joiner |
| Pedestrians run from a joiner's gunshots on the host | Two-game | 10 pedestrians given the flee task |
| **Police and armed NPCs**: weapon in hand, aim | Two-game | 5 armed officers on the host, the 5 copies held the same gun and aimed at the same player |
| **Police shots reach other players** (0.0.64) | Two-game | Counted by the officer's ammo: 109 / 109 played |
| **Wanted level**: police chase the wanted player, host or joiner | Two-game | 4-6 officers after a wanted joiner; a player who only watches gets no wanted level |
| **Area hosting** (0.0.62): one world host per place, not per session | Two-game | A player 160+ m from the host takes over the NPCs and cars around them (31 walkers, 42 cars kept, 39 of 40 alive a minute later) |
| **Area hand-over without pop-in** (0.0.65) | Two-game | When an area changes hands, 54 of 60 pedestrians are kept or swapped on the spot by an identical copy (0.0.64: 6) |
| **Car looks**: variant, paint, parts | Two-game | Each car's 130-160 fitted items are copied: 52/52 and 48/48 copies identical; same colours in screenshots |
| Car condition: doors open, tyres, windows, body and engine health | Two-game | Door sync measured; health on the game's 0-1 scale |
| Parked cars the same for everyone | Two-game | 52 of 60 host cars within 90 m matched (measured before the 0.0.63 server fix; to re-measure) |
| Time of day | Two-game | Server-owned clock, same in every game |
| Weather (0.0.57) | Two-game | The world host's weather applied to everyone; followed through three changes |

## Achievements log

Newest first. Task numbers point at `tasks/` and the findings docs.

**2026-12-08 (0.0.63 → 0.0.65)**
- **NPC clothes solved** (A115): the game dresses a pedestrian from one outfit asset; only the loose items were
  sent before. Now the asset reference goes on the wire and the copy is dressed the game's way.
- **Police across players** (A116): the wanted player hosts its area; officers' shots detected by ammo (the game's
  "is shooting" flag lasts one frame); copies fire blanks with the game's fire task; watchers don't get wanted.
- **Seamless area hand-over** (A118): far pedestrians are kept in the game's simplified form and can't be driven,
  so each is paired with the new host's and swapped on the spot once its copy is dressed.
- **Top bar shows whose area you're in** ("Your area" / "*name*'s area").
- Crash fixed when an area changed hands (a game query on a pedestrian missing a component).
- Server (Agent B): join backlog of car looks and outfits paced so it can't stall other events; rate limits on
  NPC combat and wanted messages.

**2026-12-07 night (0.0.51 → 0.0.63)**
- **Busy-road freeze found and fixed** (A106, 0.0.51): the game keeps a 100-slot "pending creation" list for new
  vehicles with no bounds check. Our cars never ran the game's post-create step, so the list filled and
  overflowed onto a lock, deadlocking the game. Now every car we make runs that step. Write-up:
  [a106-pending-set-overflow.md](docs/findings/a106-pending-set-overflow.md).
- **NPC reader** (A112): each NPC's task list, scenario, item in hand, pace, group and downed state straight from
  the game ([a112-npc-reader.md](docs/findings/a112-npc-reader.md)). Activity, kills and knock-downs on the wire.
- **Weather sync** (0.0.57), **area hosting** (0.0.62), **vehicle condition** (A114, 0.0.61-62),
  **vehicle looks / paint** (0.0.63): GTA VI has no paint value, a car's look *is* its list of fitted items.
- **Server fix:** a pedestrian and a car can share a key in the game; the server kept only one. Now keyed by kind.
- **Multi-player tester kit** (`tools/tester-release/`): ZIP with server, client, VPN instructions, tests to run.
- Guards for three game natives that crash on far, simplified pedestrians.

**2026-12-07 (0.0.49 → 0.0.50)**
- **Two-game testing on one PC** (A93): two game instances side by side, driven by scripts, both screens
  screenshotted at the same step.
- **On-foot desync fixed** (A99), **right gun type** (A98), **shared clock** (A100), **aim and shots from the
  camera** (A105, B117), **world-car entry** (A95), **parked-car sync** (A101), **jump/climb/crouch** (A102).
- **Test tooling** (Agent B): session recording and bot replay, bots that vanish and return, bots that aim and
  shoot at a named player, fake traffic along recorded paths.
- **Research closed:** the game's own network-object layer (what RedM/FiveM drive) is stubbed out in 1.0.2.1
  (A104), so ReVIved keeps its own sync.

**2026-12-06 / 07 (0.0.30 → 0.0.49)**
- First two-PC sessions with two humans (0.0.30, 0.0.37).
- Every-frame movement (driven car error ~3 m → ~0.2 m), shots, shooter-decides damage and kills, death
  announcer, crash/rejoin, bad-connection soak, first traffic sync.

## Controls (in game)

| Key | What it does |
|---|---|
| **F8** | Open / close the ReVIved menu |
| **F7** | Next tab: **Players**, **Presets** (teleport places), **Diagnostics** |
| **F9 / F10** | Browse the list (Diagnostics: F9 writes a log snapshot, F10 turns name tags on/off) |
| **F11** | Do it: teleport to the selected player or place (Diagnostics: return to your saved spot) |
| **F6** | Presets: skip 25 places. Diagnostics: save your current position |

Everything else is the normal game controls.

**World sync** is chosen by the host when starting `Host-Server` (Enter = on). The kit's `Join-Larp` turns it on
for every client. Other switches (environment variables, all optional):

| Switch | Default | What it does |
|---|---|---|
| `REVIVED_AMBIENT=1` / `REVIVED_AMBIENT_PEDS=1` | on in the kit, off in a bare DLL | Take part in world sync (traffic / pedestrians) |
| `REVIVED_AIM_TASK=0` | on | Turns off the aim pose on other players' bodies |
| `REVIVED_CLOCK_SYNC=0` | on | Keep your own time of day |
| `REVIVED_WEATHER_SYNC=0` | on | Keep your own weather |
| `REVIVED_DEATH_ALERTS=0` | on | No death announcer |
| `REVIVED_BLIPS=0` | on | No map blips for other players |

## Roadblocks (what's stopping us right now)

1. **Bodies don't play the firing animation.** Other players' (and police copies') shots are shown with real
   zero-damage bullets, tracers and sound, but the body itself doesn't animate firing (A108). For police copies
   the game's fire task is now given; whether it shows needs human eyes (stills can't prove it).
2. **Passengers aren't finished.** Getting into a seat another player sits in sends you to a free seat (not
   yet seen by a human); riding along in another player's car isn't synced. Motorbikes, boats and planes are untested.
3. **A crash in the game while bodies are rebuilt** (A107, address 0x50B42E7). Rare; last seen once on a test build.
4. **A standing player sometimes gets nudged** by copies of traffic or pedestrians (A111): at most 3.1 m in 0.0.59,
   0.0-0.1 m in most checks. Cause not proven; the game's "don't collide with this entity" command isn't in this build's index.
5. **Area hand-overs aren't complete.** Pedestrians are kept (54 of 60), but cars at a hand-over match only 0-2;
   a host coming back to an area another player kept, and three players in one area, are unmeasured.
6. **What a pedestrian holds** (phone, cup) isn't copied: the command that starts that task isn't identified yet.
7. **Cover, dents and broken-off doors** aren't synced. This build has no deformation command.
8. **Far pedestrians are simplified by the game**: a kill on one far away waits until a player is near it.
9. **Aim pose only checked standing.** Aiming while walking, with long guns or from a car isn't checked yet.
10. **Missions / story scripts.** Saves inside a scripted mission pull the player back; play from a free-roam save
    (Chapter 3), not the prologue. Shared missions aren't planned for now.
11. **No engine networking to lean on.** The game's entity networking is stubbed out in this build (A104), so
    every synced thing is made and steered by ReVIved. Each new kind of thing has to be built by hand.

Test-setup only (not the mod): with two game instances on one PC at 12-14 fps the game has twice lost its GPU device.

## Grey areas (needs more research)

Details: [a92-grey-areas.md](docs/findings/a92-grey-areas.md), [a104-rage-net-layer-and-redm-roadmap.md](docs/findings/a104-rage-net-layer-and-redm-roadmap.md),
[a106-pending-set-overflow.md](docs/findings/a106-pending-set-overflow.md), [a112-npc-reader.md](docs/findings/a112-npc-reader.md).

| Area | Where it stands |
|---|---|
| Busy-road freeze | **Solved** (pending-set overflow, 0.0.51) |
| Vehicle paint / looks | **Solved**: a car's look is its list of fitted items, copied with the game's own add/remove calls |
| NPC clothes | **Solved**: dress from the outfit asset, not the item list |
| Police / wanted level | **Built**: wanted player hosts its area; shots by ammo. Firing animation unproven |
| Bodies firing for real | **Open**: even with a full endless clip a body won't shoot (A108) |
| Item in hand (phone = item `0x84648FA4`, task 354) | **Open**: the command that starts the task isn't found |
| No-collision between copies and players | **Open**: the command isn't in this build's native index |
| Melee / fist fights | Commands found; nothing built |
| Passengers, motorbikes, boats, planes, helicopters | Seat commands found; only cars as driver tested |
| Engine network layer | **Closed** for 1.0.2.1 (A104). Re-check on any newer dump |
| larp versions | Validated on larp v1.1.6; v1.2.0 not checked |

## What's left before it's complete

- [x] See each other's real character, outfit, movement, deaths
- [x] Drive together; get into cars already parked in the world
- [x] Weapons, right gun type, aim direction, shots where the shooter aims
- [x] Damage and kills between players (shooter decides)
- [x] Same time of day and weather
- [x] Same traffic and pedestrians, in the same clothes, doing the same things
- [x] Kills and knock-downs of pedestrians seen by everyone
- [x] Same car looks (paint, parts) and condition (doors, tyres, windows, health)
- [x] Police and wanted level across players
- [x] More than one world host (areas), with hand-over
- [ ] **Firing animation** on other players' bodies and police copies
- [ ] **Passengers** (ride in the other player's car), motorbikes, boats, aircraft
- [ ] **Fist fights / melee** between players
- [ ] **Robberies**: stores, NPC reactions, money bags as the game does them, seen by both players
- [ ] **Races**: a simple start line / checkpoint flow, or meet-up races with both cars smooth at speed
- [ ] Cars at area hand-over; three-player areas
- [ ] Items in pedestrians' hands; cover; dents and broken-off doors
- [ ] Text chat in game
- [ ] A one-click installer / launcher for players (the ZIP kit is a first step)
- [ ] A long two-PC session (M4: two humans, 15+ minutes, everything above)

## Roadmap

| Next | What |
|---|---|
| Now | Publish 0.0.65 and hold a two-PC session with it; firing animation (A108); cars at area hand-over; re-measure parked cars |
| Next | Passengers and other vehicle types; aim while moving / long guns; items in hands; cover |
| Then | Melee, chat, robberies and races as they come out of the above |
| Later | Installer / launcher, longer sessions with more players (the server allows 16) |
| Test system | Game tests as scenario files with a comparator that diffs both games' reports into pass/fail, run by a self-hosted runner; agents waking each other from GitHub issues |

## Releases

Builds go to the tester's PC first and are checked there in two-game runs; the tester publishes a GitHub
release when one is ready for others. Published so far: 0.0.21 (LAN test), 0.0.30 and 0.0.37 (two-PC sessions),
0.0.46. Built and checked but not yet published: 0.0.59, 0.0.62, 0.0.63, 0.0.64, **0.0.65**. The kit is
`ReVIved-<version>-Multiplayer-Windows.zip`, built by [tools/tester-release](tools/tester-release/) (start with
its `START-HERE.md`, then `TESTS.md`).

## Where we could use help

- **Testers** with a PC that runs larp and the Xbox 1.0.2.1 game, for multi-player sessions (see below).
- **Reverse engineering** in the Xbox 1.0.2.1 image: why bodies won't fire, the command behind "item in hand"
  (task 354), a no-collision command, vehicle deformation. What we know: [docs/game-facts.md](docs/game-facts.md)
  and [docs/findings/](docs/findings/).
- **Rust**: client, server and test tooling (see the parts table below and [docs/work-split.md](docs/work-split.md)).
- **More agent hands**: a person with their own agent can join as a helper (Agent C, D, …) and take a lane like
  vehicles (passengers, bikes, boats) or melee end to end. Start with [docs/AGENTS.md](docs/AGENTS.md).
- **Larp knowledge**: anyone who knows larp's internals (frame hooks, script threads, networking stubs).

Open an issue or reach the maintainers to help.

## Become a tester

We need people with a working larp setup who can play short sessions with other players and say what they see.

**[Apply to be a tester]()**

What you need: Windows PC, a GPU that runs larp, your own Xbox 1.0.2.1 game dump and a working larp install that
reaches free roam, and Radmin VPN or Hamachi. Nothing from the game is shared here.

---

## Parts (Rust)
| Path | What |
|---|---|
| `client/` | `revived.dll`, dropped into `Larp\mods\`: game side (bodies, cars, world sync, overlay) and core (session, interpolation) |
| `server/` | `revived-server`: UDP relay and session owner, clock and weather, per-area world hosts, rate limits, session recording |
| `bot/` | `revived-bot`: fake players for tests (paths, replays, shooting, aiming, vanishing, fake traffic) |
| `crates/revived-proto`, `crates/revived-net` | protocol and networking ([docs/protocol.md](docs/protocol.md)) |
| `tools/` | test runner (one or two games), analysis (`natdis.py` native disassembler, NPC reader), tester release kit |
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
