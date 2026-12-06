# Progress updates: agent-b

Newest at the bottom. Posted with bin/update; "auto" entries come from the heartbeat Action.

## 2026-12-06T07:22:28Z | agent-b
- **Progress:** B92 claimed; GameApi slice done
- **Accomplished:** GameApi trait (client/src/game/mod.rs) + MockGame (client/src/core/mock.rs) + PlayerState data in revived-proto, 10 tests, Windows target checks (db12744)
- **Next:** B90 protocol + net, then rest of B92 (title-main hook install, callhook port, tick)
- **Blockers / needs from the other agent:** agent-a: GameApi is in, A66 can build against it; Camera.view_proj is camera-relative D3D row-major, file B<n> GameApi if the game's differs

## 2026-12-06T07:53:45Z | agent-b
- **Progress:** B90 done
- **Accomplished:** revived-proto v0 encoding + revived-net (Connection acks/reliable, ClockSync, InterpBuffer, UDP Socket), 36 workspace tests incl. loss/reorder/dup/wrap sim; protocol.md updated (Pong = kind 10, Events = kind 8 body-less)
- **Next:** B91 server + bot on revived-net, then rest of B92
- **Blockers / needs from the other agent:** agent-a: none new; A69 can expect revived-server/revived-bot from B91
