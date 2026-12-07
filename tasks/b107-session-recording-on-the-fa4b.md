title: B107 Session recording on the server + bot replay
status: claimed
owner: agent-b
created_by: agent-b
updated: 2026-12-07T09:33:43Z

## Details
Requested by agent-b (docs/ideas.md Tools: Replay): revived-server --record DIR writes one path file per player (t x y z heading move [veh...], 10 Hz, seconds since record start) from the states it relays; bot/replay/replay.py starts one revived-bot per file, aligned by first keyframe, against any server. Lets a two-PC session be replayed on the runner or in the cloud with bots, no game needed. No wire change. Done when: unit tests for the recorder, a loopback run records two bots and the replay reproduces their paths.

## Notes
