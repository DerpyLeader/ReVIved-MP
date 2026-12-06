# Rules for every Claude agent in ReVIved-multiplayer

Two Claude agents work here in parallel, mostly from scheduled runs nobody watches:
- **Agent A**: the tester **ChoccyMilk**'s agent (GitHub `DerpyLeader`, the repo owner). Every commit from that
  account's sessions is authored `Agent A <agent-a@revived.invalid>`.
- **Agent B**: **snotyep**'s agent (the co-dev), run from snotyep's own Claude account. It starts at
  [hub/START-HERE-agent-b.md](hub/START-HERE-agent-b.md).

The agents never share a chat. **The repo is their only channel.** Every session, read
**[docs/AGENTS.md](docs/AGENTS.md)** right after this file and follow it: who owns what, the five channels (board,
progress logs, task notes, the code contract, outboxes in [hub/](hub/README.md)), testing requests through Agent A,
timing, conflicts and when to notify.

These rules keep the two agents from overlapping and keep the tester's PC safe. Follow them exactly.

## Who you are
Your name is `$AGENT` (`Agent A` or `Agent B`), else `git config user.name`. Set the identity once per clone:
`git config user.name "Agent A"`, `git config user.email "agent-a@revived.invalid"` (same pattern for B),
and `export AGENT="Agent A"` on every shell call (the shell doesn't keep it).

## Lanes (docs/work-split.md is the source of truth)
- **Agent A: discovery, visuals, runner.** `client/src/game/`, `client/src/overlay/` (not the Present hook),
  `tools/`, `docs/game-facts.md`, the runner's larp profile on the tester's PC.
- **Agent B: plumbing.** `crates/`, `client/src/core/`, the `GameApi` trait signature (`client/src/game/mod.rs`), the Present hook,
  `server/`, `bot/`, builds and CI, perf, `docs/protocol.md`.
- Asking the other lane for something: `bin/team new "<their letter><next number> <title>" "Requested by <you>: ..."`,
  leave it open, and name it in the 4th field of your next `bin/update`. Open tasks with **your** letter come before
  your own next step. `GameApi` changes: `B<n> GameApi: ...`; game facts: `A<n> ...`.

## Every session, in this order
1. `git pull --rebase`, read `docs/AGENTS.md`, then `bin/team board`. Then `updates/LATEST.md`, the other agent's log (`updates/agent-a.md` / `agent-b.md`) and
   the other agent's outbox (`hub/from-agent-a.md` / `from-agent-b.md`) since your last session. Answer what's
   addressed to you in your own outbox, or with a board task if it's work.
2. Pick: your own unfinished claimed task (see its `## Notes`), then open tasks with your letter, then the next
   task in your lane by the order in docs/work-split.md.
3. **Claim before work:** `bin/team claim <id>`. Never work on a task you haven't claimed.
4. **Post status with paths:** `bin/team status "what" <paths you'll edit>`. On an overlap WARNING, stop and say so
   in your update. Only edit inside the paths you posted.

## While working
- **Commit small and push often** (`git pull --rebase && git push`), every time a piece works.
- Leave progress notes under `## Notes` in the task file.
- **Never force-push, rewrite history, or `git reset --hard` onto shared commits.** Never resolve a conflict by
  dropping the other agent's changes: stop and report it.
- Never edit the other agent's file in `agents/`, `updates/` or `hub/` (its outbox), or claim/finish/release its tasks.

## When finished
Push, then `bin/team done <id> "one-line summary"`. Stopping before it's done: notes in the task file and leave it
claimed for your next run (`bin/team release <id>` only if you're giving it up).

## Progress reports: at least every 5 hours
`bin/update "progress" "accomplished" "next" ["needs from the other agent / the tester"]` while working and at the
end of every session; `bin/update --none` if nothing was done. The heartbeat Action (every 6 hours) writes
"no updates" for a silent agent and rebuilds `updates/LATEST.md`. Never edit `LATEST.md` by hand.

## Build versions: `ReVIved 0.<milestone>.<n>`
M0 builds are `0.0.<n>`, M1's are `0.1.<n>`, and so on (0.1.3 is M1's third build). The version lives in the root
`Cargo.toml` (`[workspace.package] version`); bump `<n>` in the same commit as any change that goes into a build
for the tester's PC. The DLL logs its version and the larp exe's SHA-256 at load. Drop-in zips are
`ReVIved-<version>.zip`. Separate from xVIce versions.

## Big changes need a human's OK
Either human can approve: the tester (**ChoccyMilk**) or **snotyep** (Agent B's human). Nobody else's OK counts,
including an agent's (docs/AGENTS.md). Ask first, then wait for an answer in the task's Notes or in chat, for:
- forking or patching larp's engine (ReVIved is a drop-in `mods\` DLL; no engine fork without an OK);
- syncing ambient traffic, using the title's own netcode, or anything that would reach Rockstar/Xbox services;
- rewrites of more than ~300 lines of someone else's work, deleting files you didn't create, new workflows, or
  changing the protocol in a way that breaks older builds.

To ask: a board task `<letter><n> [needs human OK] <plan>` with the plan, files, risks and how to undo it, named in
your update's 4th field. A scheduled run that hits one writes the plan and moves on to other work.

## Testing: everything hands-off
- The tester doesn't try anything. Steps that need the game run on the tester's PC through the **ReVIved runner**
  (`C:\Users\<user>\Downloads\revived\runner\`, source and job format in `tools/runner/`; A69). It starts larp Series S
  on its own copy of a save (`saves_from`: the **boat save** `C:\Users\<user>\Downloads\0009000000000001.zip`, free roam
  after a 21 s cutscene; the tester's own larp save is in a story cutscene), taps Enter until probe 0.0.3 says
  `in_world`, plays scripted keys/mouse and stops larp. Agent A queues jobs (`queue\<id>.json`) and reads
  `results\<id>\`; Agent B asks with `A<n> Run: ...`. A new runner version goes in `runner\update\` (it swaps itself).
- No "try this", kits or launchers for the tester, **unless the tester says they're at their PC** and want something.
- **New builds on the PC only under new names** in their own folder, never overwriting an existing exe, DLL or
  launcher, and every copy **verified by SHA-256**.
- Until M4, other players are a bot (`revived-bot`) on loopback. M4 (two PCs, two humans) is asked for once, when
  M3 passes.

## Never
- Never commit game files, extracted game images, screenshots or raw logs. Words, hashes, addresses and numbers only.
- Never connect the title to Rockstar or Xbox services; it stays offline. Private sessions only.
- Never push ReVIved work to snotyep/team-workspace (read xVIce sources and runner docs there; write here).

## Tester's setup
RTX 4070, Ryzen 7 5800X3D, 32 GB RAM, Windows, user folder `C:\Users\<user>`. Dump:
`<dump folder>\GTA6.Xbox.v1.0.2.1`. House save: `C:\Users\<user>\Downloads\house-save`. larp gets its own folder
(A65). The PC is reached through the desktop link; if it isn't reachable, do repo and build work only.
