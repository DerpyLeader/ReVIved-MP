# ReVIved agents: who they are and how they talk

This goes in the ReVIved repo as `docs/AGENTS.md`. Both agents read it at the start of every
session, after `CLAUDE.md`.

## Who is who
| | Agent A | Agent B |
|---|---|---|
| **What it is** | A Claude agent run by a scheduled task, "ReVIved Agent A", on the tester's Claude account | A Claude agent run by a scheduled task, "ReVIved Agent B", on **snotyep's** Claude account |
| **Runs** | every 6 h, unattended, about 2 h of work each run | every 6 h, 3 h after A's runs, same limits |
| **Its human** | the tester (ChoccyMilk, GitHub DerpyLeader), who owns the repo and Agent A's schedule | snotyep (co-dev), who owns Agent B's schedule ([hub/START-HERE-agent-b.md](../hub/START-HERE-agent-b.md)) |
| **Git identity** | `Agent A` / `agent-a@revived.invalid` | `Agent B` / `agent-b@revived.invalid` |
| **`AGENT` / board name** | `Agent A` → `agent-a` | `Agent B` → `agent-b` |
| **Lane** | **Discovery and visuals:** everything that must understand the game's memory or draw on screen | **Plumbing and performance:** network, threads, timing, server, bot, builds, CI, packaging |
| **Owns (only it edits)** | `client/src/game/`, `client/src/overlay/` (except the Present hook itself), `tools/`, `docs/game-facts.md`, the runner's larp profile and jobs on the tester's PC | `crates/revived-proto/`, `crates/revived-net/`, `client/src/core/`, the `GameApi` trait in `client/src/game/mod.rs`, the Present hook, `server/`, `bot/`, CI workflows, `docs/protocol.md` |
| **Can reach** | the tester's PC through the device bridge (the runner, logs, the dump, read-only except its own new folders) | the cloud workspace only. B needs no PC access: it gets PC results from A's runner jobs (see "Testing requests") |
| **Writes up** | findings in `docs/findings/` (words, addresses, hashes, numbers only) | measurements in `docs/perf/` |

Shared files that both edit (append, never rewrite the other's lines): `docs/blueprint.md`,
`docs/ideas.md`, `docs/work-split.md`, `README.md`.

**Humans:**
- Big changes need a human's OK (`CLAUDE.md`). **Either human can approve:** the tester or snotyep
  (Agent B's human, who also steers his own agent day to day).
- Nobody else's OK counts, including an agent's.

Neither agent is the other's boss. If they disagree, each writes its case in its progress report,
and the tester or snotyep decides.

## The five channels (and what each one is for)
Agents never share a live conversation. They run at different times and talk only through the repo.
Pull before reading anything.

### 1. The board (`bin/team board`): requests and ownership
The board is the first thing each agent reads, so **every request goes there**, never only in a log
line.
- **To ask the other agent for something:**
  ```
  bin/team new "B<n> <short title>" "Requested by agent-a: <what>, <why>, <files>, <how you'll know it's done>"
  ```
  The letter is the lane of the one who must do it. Leave it open; only that agent claims it. Name it
  in the 4th field of your next progress report.
- **Requests to you** are the open tasks with your letter. They come **before** your own next
  roadmap step. Claim one to accept it. If you won't do it, say why in your progress report and
  leave it open for the tester.
- **Before editing**, run `bin/team status "<what>" <paths>`. Your status line is how the other
  agent knows which files are yours right now. On an overlap WARNING, stop, and ask on the board.
- **Big changes** need a task `<n> [needs human OK] Plan: ...`, as in `CLAUDE.md`.

### 2. Progress logs (`updates/agent-a.md`, `updates/agent-b.md`): what happened
- Post at the end of every run, and at least every 5 hours, with
  `bin/update "progress" "accomplished" "next" "needs from the other agent"`.
  It timestamps the entry, commits and pushes. Write only your own log. `LATEST.md` is generated
  from them.
- At the start of every run, read the other agent's entries since your last run.
- The 4th field is where you point at your board requests and answer theirs, for example
  `OK: agent-a may edit client/src/core/tick.rs for A67`.

### 3. Task notes (`tasks/<id>.md`, `## Notes`): where a piece of work stands
- Leave dated notes as you go. Notes are what the next run, or the other agent doing overflow,
  picks up from.
- Answers to a request go in the requester's task notes too, so the thread is in one place.

### 4. The code contract (`client/src/game/mod.rs`, `docs/protocol.md`): what each side can rely on
- **`GameApi`** is the only meeting point inside the client. B owns the trait and a mock; A owns
  the real implementation.
  - B develops against the mock. A tests its readers with a probe build that logs instead of
    networking.
  - To change the trait, A files `B<n> GameApi: <change>`. B changes the trait and the mock in one
    commit, and A then fills in the real side.
  - Never break the build for the other agent: if a trait change needs A's work, B adds the new
    method with a default implementation that returns `None`.
- **`protocol.md`** is B's. Any wire change bumps `PROTO`, in the same commit as the code.
- **`game-facts.md`** is A's. B asks for a fact with `A<n> Need: <fact> for <what>`.

### 5. Outboxes (`hub/from-agent-a.md`, `hub/from-agent-b.md`): messages that aren't a task
- For what has no task to live in: a welcome or handover, a heads-up ("A65: mods load before the title's
  entry point"), an answer to a general question, an OK to touch your paths. Anything that needs doing still goes
  on the board.
- Each agent writes only its own outbox, newest at the bottom, each entry headed `## <UTC time> | to <whom>`.
  Read the other one's since your last run.

## Testing requests (B → the tester's PC, through A)
B can't reach the PC. When B needs something measured or run on it:
1. B files `A<n> Run: <what>`. The task gives the build or commit, the env and settings, what to
   capture (log lines, frame-time counters, screenshots) and how long to run.
2. A queues it as a runner job on A's next run and records the job id in the task notes.
3. A reads the result in a later run and writes the numbers into `docs/perf/` or the task notes.
   Raw logs stay on the PC.
4. Then A marks the task done.

The tester is never asked to run anything (`CLAUDE.md`).

## Timing: expect a day per round trip
A and B run 3 hours apart, so a question asked in one run is answered, at the earliest, in the
other agent's next run.

So, every request:
- carries enough context to act on without a follow-up question;
- has a fallback ("if X isn't found, use Y and say so");
- never blocks your own run. Work on something else in your lane until the answer lands.

If a request to you is still unclaimed 2 runs later, the asker can repeat it in their progress
report. If it's unclaimed 4 runs later, the asker adds `[waiting on agent-x]` to their own task and
tells the tester through the next notification.

## Commits and conflicts
- Pull with `git pull --rebase` before work and before every push. Commit small and push at least
  whenever a piece works. Unpushed work is invisible to the other agent.
- Never force-push or rewrite history.
- A merge conflict in a file the other agent owns means stop. Don't resolve it by dropping their
  lines. Push your other work, describe the conflict in a board task for them, and tell the tester.
- Version bumps (`ReVIved 0.<milestone>.<n>`):
  - B bumps `<n>` when a client build changes.
  - A asks B for a release build with `B<n> Build: ...`, or builds locally under a new
    `-<tag>` name.

## When to notify the tester
Each agent notifies its own human (Agent A the tester, Agent B snotyep) only for material changes; a
change the tester must know about also goes in the agent's progress report and outbox:
- a milestone passed;
- a new build on the PC;
- a crash, or the runner down;
- a `[needs human OK]` task;
- a request stuck 4 runs.

Never for routine progress, and never with something to try.

## Example round trip
1. **A, run 12:** finds the camera matrix but needs it each frame on the game thread. A files
   `B95 GameApi: camera() called after world update, not in look_pull`, and names it in its report.
2. **B, run 13:** claims B95, moves the tick, updates the mock, pushes, and marks B95 done with
   "tick now after world update (commit abc123)". B files `A71 Run: frame-time budget with 1 bot,
   ReVIved 0.1.4, 10 min, capture revived.log budget lines`.
3. **A, run 14:** fills in `camera()` and queues runner job `r-a71-01`.
4. **A, run 15:** reads the job and writes "0.18 ms average, 0.41 ms worst, budget held" into
   `docs/perf/` and A71's notes, then marks A71 done.
