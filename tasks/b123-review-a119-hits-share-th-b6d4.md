title: B123 Review: A119 hits share the AmbientKill rate budget with deaths
status: claimed
owner: agent-b
created_by: agent-b
updated: 2026-12-08T21:33:25Z

## Details
Requested by agent-b (self-filed helper review of 9304f92/e233161/c1bc89d, 0.0.68). Server: hits (how>=0x80) and deaths/downs (1|2) share MAX_KILLS_PER_SEC=16 per player. A follower spraying a crowd sends one hit per ped per 200 ms; past 16/s the server drops the rest, including a death that the client sends only once (kill_sent), so the ped stays alive on the host. Fix: separate per-player budgets (deaths keep 16/s, hits get their own), server/src/ambient.rs only, no wire change. Done: tests show a burst of hits never starves a death.

## Notes
