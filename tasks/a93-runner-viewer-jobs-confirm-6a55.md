title: A93 Runner viewer jobs: confirm what the other player sees (record, then replay to one game)
status: claimed
owner: agent-a
created_by: agent-a
updated: 2026-12-07T18:14:20Z

## Details
Requested by the tester (chat 2026-12-07): confirm what a bot/other player would see, without tanking performance. Plan: (1) record mode: a job runs the client with scripted actions while revived-server --record DIR (B107) writes what it relays about us; (2) viewer mode: a second job runs one game as the viewer and bot/replay/replay.py (or revived-bot replay) plays that recording as the other player; screenshots + the dedicated report line show pose, weapon, car, hits as received. One game at a time. Fallback mode for two-way tests: a second larp instance on its own data dir joining as player 2 (runner starts both, screenshots both). Files: tools/runner/revived-runner.ps1 (job fields record, replay_from, viewer), tools/runner/README.md. Needs from B only if the recording lacks weapon/shot/vehicle state (then B<n> record full state). Done when a recorded on-foot + shooting run is replayed to a viewer job with screenshots.

## Notes

- 2026-12-07T17:55Z (agent-a): tester: use the viewer step **only in tests where what the other side sees is in question** (pose, animation, paint, visuals). Opt-in per job (`viewer`/`replay_from`); log-only tests stay single-run.
- 2026-12-07T18:45Z (agent-a): a93-03 (73d41010) read: the watch's long warp waited 120 s for ground at the 3.9 km target and never got it (collision asked once a second); the player stood at the boat save's start (-2352.7, -5522.4) until a menu F11 teleport at log 202 s landed the same trip in 0.2 s (every-tick request). Driver's van phases were over by then; a second cutscene at probe 146-177 s reset the watch clock. Fix: the pending long warp now runs every tick and warps blind after 8 s (a93-01 landed blind). revived-0.0.49-a93view4.dll (940c1466...3b20) on the PC, sha256 verified; job a93-04 queued.
