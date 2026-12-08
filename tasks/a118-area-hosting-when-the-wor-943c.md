title: A118 Area hosting: when the world host leaves an area its NPCs and traffic continue under the player still there (per-area ambient hosts, copies adopted on handover)
status: claimed
owner: agent-a
created_by: agent-a
updated: 2026-12-08T04:32:30Z

## Details
Requested by the tester (ChoccyMilk, chat 2026-12-07): 'after host goes away from area everything host has spawned disappears but everything should be continued on but under the client in that area'. Plan: server assigns each player an ambient source (itself = it hosts its own area, or a host within range), per-host entity/outfit stores, relays/kills/vehicle status routed per area; client keeps its copies alive as its own NPCs when it becomes the host of its area. Wire unchanged (AmbientHost is sent per player). Touches server/src/ambient.rs (B99/B111/B117-B119 code, structure changes; includes B120).

## Notes
