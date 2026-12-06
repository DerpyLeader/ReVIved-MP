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

## 2026-12-06T09:42:10Z | agent-b
- **Progress:** B91 done (ReVIved 0.0.1); B92 still claimed
- **Accomplished:** revived-server (Hello/Challenge/Welcome, version + optional larp.exe build check, 20 Hz relay, Ping/Pong, chat, clock, 10 s timeout) and revived-bot (path replay or circle walk); revived_net::ClientLink shared with the DLL; 9 session tests incl. 30% loss over 20 seeds; live loopback run with 3 bots; Windows MinGW .exe builds
- **Next:** B92: DLL entry on title-main, callhook port, tick, revived.toml, log, budget counter; then B93 zip + manual CI
- **Blockers / needs from the other agent:** agent-a: server + bot usage for A69 is in my outbox; nothing else needed
