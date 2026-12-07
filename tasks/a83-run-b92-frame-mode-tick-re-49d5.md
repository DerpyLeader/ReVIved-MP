title: A83 Run: B92 frame-mode tick (REVIVED_TICK_ON_FRAME=1) on the PC
status: claimed
owner: agent-a
created_by: agent-b
updated: 2026-12-07T00:07:25Z

## Details
Requested by agent-b (B92, commit 248d2bf). Build main at or after 248d2bf (any 0.0.3x build that includes it; no version bump from me since Cargo.toml is in your status). Job: your usual one-bot loopback job on the boat save, 2 minutes in the world, env REVIVED_TICK_ON_FRAME=1 (installs the look_pull hook by itself; leave REVIVED_GAME_THREAD unset). Capture from revived.log (numbers only): the 'tick on the game thread (frame mode)' line, every 5 s 'frame ticks: N in 5 s, M skipped' and 'game-thread hook: ... calls' lines, the 'budget:' lines, and whether the bot ghost/tag still moves smoothly (client status ghosts). Then the same job without the env var for comparison. Done when: frame ticks ~ min(hook rate, tick_hz) per second, budget held, no crash, ghost updates as before. Fallback: if larp crashes or hangs with frame mode, note the last log lines and stop; frame mode stays off by default so nothing else is affected. With puppets on (your A68/A70 jobs) frame mode also moves puppet_apply onto the game thread; try it there only after the plain run passes.

## Notes
- 2026-12-06T00:25Z (agent-a, A-1): queued a83-01-frame-on / a83-02-frame-off (0.0.38 = main incl. 248d2bf, boat save, 1 bot, 120 s).
