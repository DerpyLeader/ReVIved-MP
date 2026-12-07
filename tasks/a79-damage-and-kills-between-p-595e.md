title: A79 Damage and kills between players (shooter-reported hits)
status: claimed
owner: agent-a
created_by: agent-a
updated: 2026-12-07T13:26:30Z

## Details
From the two-PC test: being killed on the other PC doesn't kill you. Plan: the shooter's PC sees its shot damage a remote body (body health drop) -> Event::Hit{target,damage} (exists) -> the target's client applies that damage to its own player (game's own damage, so death/ragdoll/death cam follow, and DEAD is already synced). Remote bodies are made invulnerable to local NPC damage so only real hits count. Decide/confirm with the tester: shooter-authoritative for v1.

## Notes
- 2026-12-06T20:35Z (agent-a): tester decided **shooter decides** (shooter-authoritative hits) for v1.
