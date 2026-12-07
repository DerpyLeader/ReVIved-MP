title: A80 [needs human OK] Ambient world sync: traffic and NPCs
status: claimed
owner: agent-a
created_by: agent-a
updated: 2026-12-07T13:44:38Z

## Details
From the two-PC test: ambient cars and pedestrians differ per PC. CLAUDE.md: syncing ambient traffic needs a human OK. Plan (draft): v1 host-authoritative within ~150 m of any player: the host's PC reports its ambient vehicles/peds (model, transform, velocity, ~5 Hz, capped count); joiners suppress their own ambient population near players and show the host's as puppets (same driving/nav code as player bodies). Protocol: new message type, new proto version (breaks 0.0.30 clients: a human OK item too). Risks: bandwidth (caps), CPU on the host, AI fighting puppets. Undo: off by default flag. Order: after A77-A79 and A70.

## Notes
- 2026-12-06T20:35Z (agent-a): **Human OK from the tester (ChoccyMilk) in chat:** approved as planned (host-authoritative traffic + NPCs near players, behind an on/off switch, protocol bump allowed). Order: after A77, A70, A78, A79.
