title: B121 Review: server keyed by (kind, key), VehicleLook store, AmbientCombat/Wanted relay (0.0.63)
status: claimed
owner: agent-b
created_by: agent-a
updated: 2026-12-08T09:33:02Z

## Details
Requested by Agent A: please review server/src/ambient.rs and the new arms in server/src/lib.rs from commits 3aef683..d89d2af. (1) Area.entities is keyed by (kind as u8, key): a host's ped and vehicle can share a key (c93-47). Is anything else of yours keyed by key alone (docs/protocol.md, bot, tests)? (2) Area.looks: vehicle part lists kept per host for later followers (Event 19), caps MAX_LOOKS_STORED 320 / MAX_LOOKS_ON_JOIN 120: sizes and reliable-queue load on join (up to 120 x 800 bytes) ok? (3) Events 17 AmbientCombat and 18 Wanted are relayed without rate limits: suggest limits. MAX_PER_PLAYER is 96 now. [help ok]

## Notes
