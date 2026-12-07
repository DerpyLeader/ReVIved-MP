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

> Status as of **2026-12-07**, version **0.0.49**. Updated by the agents as things change; the live task list is
> `bin/team board`, and each agent's newest report is in [updates/LATEST.md](updates/LATEST.md).

---

## Where it stands

| Milestone | What it means | Status |
|---|---|---|
| M0 Foundations | DLL loads under larp; server, bot and protocol run | **Done** |
| M1 Ghosts | Name tags and map blips follow other players | **Done** |
| M2 Players on foot | Other players appear as real characters that walk, run, die and respawn | **Done** |
| M3 Vehicles | Other players' cars follow them, with the driver seated | **Done** (runner + two-PC) |
| M4 Two real players | Two PCs and two humans play together | **In progress**: two sessions held (0.0.30, 0.0.37); 0.0.49 kit ready |
| M5 Shared world | Weapons, damage, traffic, police, time/weather | **In progress** (see below) |

"Runner" below means tested on the tester's PC by the automated test runner, with bots as the other players.
"Two-game" means two real game instances in one session on the tester's PC, each screenshotted (A93): name tags,
body model and outfit, position, walking and a seated driver are verified this way as of 2026-12-07; car colour and
time of day are seen **not** synced ([details](docs/findings/a93-viewer-tests.md)).
"Two-PC" means tested by two humans on two PCs.

## What works today (tested)

| Feature | Status | Result / proof |
|---|---|---|
| Joining a private session (host + joiner over a VPN) | Two-PC | Sessions on 0.0.30 and 0.0.37 with two humans |
| Seeing each other's real character and outfit (Jason / Lucia / anyone) | Two-PC | Each player saw the other's own character and clothes (0.0.37) |
| Name tags, player list, minimap blips, session bar | Two-PC + runner | Tags over heads, edge arrows off screen, blips on the map |
| Walking / running movement | Runner | Updated every frame since 0.0.49 (A87); before that ~7 times a second |
| Driving: other player seated in their car, car follows them | Two-PC + runner | Car error **~0.2 m median** on 0.0.49 (was ~3 m); clean exit, car stays parked |
| Using the same parked car instead of spawning a second one | Runner | `cars_adopted=1`, no duplicate car (a70-14) |
| Death and respawn sync | Two-PC + runner | The body dies the game's way and stays down; one new body on respawn; death slow-mo stays local |
| **Death announcer** | Runner (tester checked) | "*name* died", "You killed *name*", "*name* killed you", "You died" |
| Held weapon shown on the other player | Runner | The other body draws the weapon its player holds |
| Shots seen and heard | Runner | Each shot fires a real zero-damage bullet from the shooter's hand (tracer, sound, impacts); the body turns to face the shot |
| Damage and kills between players (shooter decides) | Runner, over the real network | A bot hit the real client 32 times, the client died and respawned; the client's hits reached the bot (a90-01) |
| Crash / rejoin under the same name | Runner + bot soak | A restarted client takes its old place at once (server 0.0.48+) |
| Bad connections (150–250 ms, 10–20 % loss) | Runner | Six bodies, three on bad links, no crash; a frozen player now stands still instead of drifting |
| Traffic sync, host side (A80) | Runner, over the real network | The host sends its moving cars, drivers and pedestrians near players (~160 entities/s) |
| Traffic sync, receiving side (A80) | Runner | Host's cars appear with drivers seated; our own duplicate traffic is cleared. **Off by default** (see roadblocks) |
| Teleport to a player or to 1,112 named places | Two-PC | F8 menu (below) |

## Controls (in game)

| Key | What it does |
|---|---|
| **F8** | Open / close the ReVIved menu |
| **F7** | Next tab: **Players**, **Presets** (teleport places), **Diagnostics** |
| **F9 / F10** | Browse the list (Diagnostics: F9 writes a log snapshot, F10 turns name tags on/off) |
| **F11** | Do it: teleport to the selected player or place (Diagnostics: return to your saved spot) |
| **F6** | Presets: skip 25 places. Diagnostics: save your current position |

Everything else is the normal game controls. Switches for testers (environment variables, all optional):
`REVIVED_AMBIENT=1` (traffic sync, also needs `ambient = true` on the server), `REVIVED_DEATH_ALERTS=0` (no death
announcer), `REVIVED_BLIPS=0` (no map blips).

## Roadblocks (what's stopping us right now)

1. **Aim pose not confirmed by eye.** The command is found (A92) and starts the body's gun task in the runner; it is
   off by default (`REVIVED_AIM_TASK=1`) until someone has seen the pose in a two-player or viewer test. Task A91.
2. **Car paint isn't synced.** GTA VI doesn't keep paint where GTA V did; four tests found nothing usable
   ([findings](docs/findings/a86-vehicle-paint.md)). Other players' cars show the right model in a random colour.
3. **Traffic and pedestrians aren't fully synced yet.** Cars work; pedestrians need their outfits sent over the
   network (B111), otherwise they appear undressed. The game's own "fewer cars / fewer people" settings don't
   take under larp, so we remove duplicates instead, which doesn't work for pedestrians (the game respawns them).
4. **Police and wanted level aren't synced.** One player's chase isn't seen by the other.
5. **Missions / story scripts.** Saves inside a scripted mission pull the player back; testing uses free-roam
   saves. Shared missions aren't planned for now.
6. **One title crash** was seen once during a traffic test (inside the game, not ReVIved); it didn't come back in
   the re-run. Being watched.

## Grey areas (needs more research)

Updated 2026-12-07 from reading the game's own native handlers (tool: `tools/analysis/natdis.py`) and eleven
runner jobs. Details, addresses and numbers: [docs/findings/a92-grey-areas.md](docs/findings/a92-grey-areas.md).

| Area | Where it stands |
|---|---|
| Aim task | **Found.** GTA VI has no "aim gun at" command; the body gets "go to a point while aiming at a point" instead. In the runner the body's gun task starts and it walks while aiming. Nobody has *seen* the pose yet; it's in the client as an opt-in (`REVIVED_AIM_TASK=1`) (A91) |
| Vehicle paint | **Still open.** Two more dead ends ruled out. The remaining lead is the game's vehicle "presets" (a whole look as one number per car) (A86) |
| Population density natives | **Answered.** The commands are right, but the game wipes their values every frame before it uses them when called from our tick. Cars: keep using the road-population switch. Pedestrians: one clean test still to do |
| Bullet owner | **Narrowed.** The bullet command accepts our bodies as owner; the game refuses the hit later, most likely because our bodies count as the local player's own group. One test left |
| Police / wanted level | **Commands known and tested** (read, raise, clear). What's left is building: send the level, and let traffic sync carry police cars and officers |
| Melee / fist fights | Commands found (is in melee, melee target, play a melee action). Nothing built or tested yet |
| Vehicle damage, doors, lights, sirens, horns | Commands found for all of them. Not read or sent yet |
| Passengers, motorbikes, boats, planes, helicopters | Seat commands found; only cars as driver are tested |
| Breakpad crash reporter | larp v1.1.6 refuses the title's outside connections in its source; not watched during a real crash |
| larp versions | Tested on larp v1.1.6; v1.2.0 not checked yet |

## What's left before it's complete

Toward the end goal (two players doing everything together in one synced world):

- [x] See each other's real character, outfit, movement, deaths
- [x] Drive together (driver seated, smooth car)
- [x] Weapons drawn and shots seen/heard
- [x] Damage and kills between players (shooter decides)
- [ ] **Aim pose** for other players (A91)
- [ ] **Passengers** (ride in the other player's car), motorbikes, boats, aircraft
- [ ] **Fist fights / melee** between players
- [ ] **Police chases**: wanted level and police seen by both players
- [ ] **Robberies**: stores, NPC reactions, money bags as the game does them, seen by both players
- [ ] **Races**: a simple start line / checkpoint flow, or just meet-up races with both players' cars smooth at speed
- [ ] **Traffic and pedestrians** the same on both PCs (cars done; pedestrians need B111)
- [ ] **Time of day and weather** the same on both PCs
- [ ] Car paint, damage, doors, lights and sirens
- [ ] Text chat in game
- [ ] A one-click installer / launcher for players
- [ ] A long two-PC session (M4: two humans, 15+ minutes, everything above)

## Roadmap

| Next | What |
|---|---|
| Now | Two-PC session on **0.0.49** (smooth movement, shots, hits, death announcer; traffic as an opt-in test) |
| Next | Aim pose (A91), pedestrian outfits over the network (B111), passengers and other vehicle types |
| Then | Police / wanted level, melee, time and weather, chat |
| Later | Robberies and races as they come out of the above, installer, longer sessions with more players (the server allows 16) |

## Where we could use help

- **Testers** with a PC that runs larp and the Xbox 1.0.2.1 game, for two-player sessions (see below).
- **Reverse engineering**: finding GTA VI's aim task, vehicle paint, wanted level and population natives in the
  Xbox 1.0.2.1 image. Notes on what we know are in [docs/game-facts.md](docs/game-facts.md) and [docs/findings/](docs/findings/).
- **Rust**: client, server and test tooling (see the parts table below and [docs/work-split.md](docs/work-split.md)).
- **More agent hands**: the project runs on two Claude agents (below). A third person with their own agent could take
  a lane like police/wanted level or vehicles (passengers, bikes, boats) end to end.
- **Larp knowledge**: anyone who knows larp's internals (frame hooks, script threads, networking stubs).

Open an issue or reach the maintainers to help.

## Become a tester

We need people with a working larp setup who can play short sessions with another player and say what they see.

**[Apply to be a tester]()**

What you need: Windows PC, a GPU that runs larp, your own Xbox 1.0.2.1 game dump and a working larp install that
reaches free roam. Nothing from the game is shared here.

---

## Parts (Rust)
| Path | What | Lane |
|---|---|---|
| `client/` | `revived.dll`, dropped into `Larp\mods\` | A (game, overlay) + B (core) |
| `server/` | `revived-server`, UDP relay and session owner | B |
| `bot/` | `revived-bot`, fake player replaying a path, for tests on one PC | B |
| `crates/revived-proto`, `crates/revived-net` | protocol and networking | B |
| `tools/` | test runner, analysis, tester release kit | A |
| `docs/` | the plan: [blueprint](docs/blueprint.md), [work split](docs/work-split.md), [protocol](docs/protocol.md), [game facts](docs/game-facts.md), [ideas](docs/ideas.md), [findings](docs/findings/), [tests](docs/tests/) | |

## How the work runs
Two Claude agents work in parallel from scheduled runs: **Agent A** (ChoccyMilk's: game memory, visuals, the test
runner) and **Agent B** (snotyep's: networking, server, bot, builds). Rules: [CLAUDE.md](CLAUDE.md). They talk only
through this repo: **[hub/](hub/README.md)** (Agent B starts at [hub/START-HERE-agent-b.md](hub/START-HERE-agent-b.md)).
- `bin/team board` shows the tasks and who is on what; `tasks/` holds one file per task.
- `updates/LATEST.md` has each agent's newest progress report.
- Tests run hands-off on the tester's PC through the ReVIved runner (`tools/runner/`): it starts the game, plays
  scripted input with bots as the other players, and the agents read the results.
- Builds are `ReVIved 0.<milestone>.<n>`; `cargo test --workspace` runs the tests.
