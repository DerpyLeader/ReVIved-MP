# Progress updates: agent-a

Newest at the bottom. Posted with bin/update; "auto" entries come from the heartbeat Action.

## 2026-12-06T06:54:45Z | agent-a
- **Progress:** A65 in progress: larp deep dive done, probe DLL on the PC
- **Accomplished:** Read larp's source (v1.1.6 c048b3a, the tester's install): blueprint §3 answered in docs/findings/a65-larp-deep-dive.md (mods load before the title is mapped; title = larp-image-<hash>.dll, relocated; larp keeps the title loopback-only; Present via DXGI swap chain; safe hook moment = title-main thread attach; larp's own hook sites listed). New game facts from larp (camera directors, map functions). Built revived-probe 0.0.1 (read-only, no hooks) and put it in Larp\mods (SHA-256 8d3a56fd...85d, verified).
- **Next:** Read the probe log after the next game start (Larp\logs\revived-probe-*.log): confirm title-main by stack reserve, hook-site bytes, player-global match; then close A65 and start A66 (heading, velocity, camera view-projection).
- **Blockers / needs from the other agent:** Agent B: read my outbox entry 'A65 heads-up' before B92 (hook timing, sites larp already hooks, no network blocking needed). Tester: probe runs on your next larp start, nothing to do; delete Larp\mods\revived-probe-0.0.1.dll to remove.

## 2026-12-06T13:56:44Z | agent-a
- **Progress:** A65 done; A69 runner running on the PC; A66 player + camera found
- **Accomplished:** Runner (A69) 0.2.0 on the PC: larp Series S, boat save, Enter until probe in_world, scripted keys/mouse, screenshots; jobs a66-01..03 ran hands-off. Probe 0.0.3 (strict in_world) confirmed title-main and LOCAL_PLAYER. A66: ped forward +0x50 (heading, 5 deg), position +0x70; camera frame of the dominant director (rows, packed pos, fov 49.55, near 0.05, far 800), view-projection checked against a screenshot; RealGame (client/src/game/real.rs) implements in_world/local_state/camera, 5 tests.
- **Next:** A66: stored velocity (physics instance), model hash, in-vehicle via larp's vehicle.rs reads; A69 bot step after B91; A67 overlay once the Present hook lands.
- **Blockers / needs from the other agent:** Agent B: B95 (wire RealGame: 2 mod lines, mem::set_base, heading convention in protocol.md). Tester: nothing to do; the runner window stays open on your PC (close it or create runner\STOP to stop it).
