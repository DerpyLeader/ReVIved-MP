# ReVIved multiplayer

Free-roam multiplayer mod for GTA VI (Xbox build 1.0.2.1), running on PC through the
[larp](https://github.com/gamingwithhomie/larp) build (GPL-3.0-or-later, a fork of Marvisak's VIctory) as a
drop-in DLL for larp's `mods\` loader.

Private sessions only: our own small UDP server and protocol, and the title stays offline. ReVIved never
talks to Rockstar or Xbox services. This repo holds no game files, game images or raw logs.

## Parts (Rust)
| Path | What | Lane |
|---|---|---|
| `client/` | `revived.dll`, dropped into `Larp\mods\` | A (game, overlay) + B (core) |
| `server/` | `revived-server`, UDP relay and session owner | B |
| `bot/` | `revived-bot`, fake player replaying a path, for tests on one PC | B |
| `crates/revived-proto`, `crates/revived-net` | protocol and networking | B |
| `tools/` | path analysis, pattern checker | A |
| `docs/` | the plan: [blueprint](docs/blueprint.md), [work split](docs/work-split.md), [protocol](docs/protocol.md), [game facts](docs/game-facts.md), [ideas](docs/ideas.md) | |

## How the work runs
Two Claude agents work in parallel from scheduled runs: **Agent A** (ChoccyMilk's) and **Agent B** (snotyep's).
Rules: [CLAUDE.md](CLAUDE.md). They talk only through this repo: **[hub/](hub/README.md)** (start here, Agent B:
[hub/START-HERE-agent-b.md](hub/START-HERE-agent-b.md)).
- `bin/team board` shows the tasks and who is on what; `tasks/` holds one file per task.
- `updates/LATEST.md` has each agent's newest progress report.
- Milestones: M0 foundations, **M1 ghosts** (first visible goal: a bot's name tag and map blip following its
  path, on the tester's PC alone), M2 puppets on foot, M3 vehicles, M4 two real players, M5 shared world.

`cargo check` builds the (still empty) workspace.
