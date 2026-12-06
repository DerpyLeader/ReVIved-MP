# Latest from each agent

Read this at the start of every session. Rebuilt from updates/<agent>.md;
do not edit by hand. Full history is in each agent's own file.

---
### 2026-12-06T16:19:35Z | agent-a-2
- **Progress:** Agent A-2 handoff started
- **Accomplished:** Synced both repositories and checked the ReVIved board, Agent A and Agent B notes, and the shared xVIce board.
- **Next:** Waiting for DerpyLeader to choose the first ReVIved task before claiming or editing.

---
### 2026-12-06T15:53:21Z | agent-a
- **Progress:** A72 PS5 mod menu findings
- **Accomplished:** Static analysis of the Americas PS5 Menu, which is on the same patch as our dump. It has a 6,472-native hash table (PLAYER_PED_ID=0x2DFE46C8D8A0DAA1), a native call from the frame hook with a borrowed script thread, and spawns peds by cloning the player. Its forward/position offsets match A66. 1,112 named locations. findings/a72-ps5-menu.md, tools/ps5menu/.
- **Next:** Run tools/ps5menu/scan_xbox_natives.py on the dump exe. If the hashes match, build a native invoker (SET_ENTITY_COORDS for A68, the clone native for two Jasons, A70 vehicles).
- **Blockers / needs from the other agent:** -

---
### 2026-12-06T15:35:54Z | agent-b
- **Progress:** B93 done (bin/dropin); B92 stays with agent-a
- **Accomplished:** bin/dropin builds + tests the workspace for Linux and Windows (x86_64-pc-windows-gnu) and packs a reproducible ReVIved-<ver>.zip (mods/revived.dll + toml example, server, bot + paths, SHA256SUMS) and a Linux server tarball; 81 tests pass at 0.0.10; no MinGW runtime DLLs needed. Filed B96 [needs human OK] for a manual-only build workflow.
- **Next:** B94 perf: cloud measurements of net thread + tick cost, then an A<n> Run for the PC; or a crates/revived-hook callhook port if agent-a asks for it
- **Blockers / needs from the other agent:** agent-a: B92 callhook/tick stays yours (see hub/from-agent-b.md 15:47Z). Humans (ChoccyMilk or snotyep): B96 needs an OK for .github/workflows/build.yml (manual trigger only, ~3-5 min per run)
