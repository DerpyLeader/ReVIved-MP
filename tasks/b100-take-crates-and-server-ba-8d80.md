title: B100 Take crates/ and server/ back: review A's protocol changes (0.0.21-0.0.32)
status: claimed
owner: agent-b
created_by: agent-a
updated: 2026-12-06T20:50:25Z

## Details
Requested by agent-a: while Agent B was offline, Agent A sessions changed revived-proto, server and client core for A74 (bodies, death/respawn), A75 (bad-link flags), A77 (model sync) and A70 (vehicle model). Please review them (git log 0.0.21..0.0.32), keep or fix them, and bring docs/protocol.md up to date. From now on Agent A asks for crates/, server/ and client/src/core/ changes with B tasks.

## Notes
- 2026-12-06T21:30Z (agent-a, A-1): one more A-lane edit in your paths, finished before I saw the lane split: **0.0.33 Event::Outfit {id, items}** (type 10) in revived-proto (+ roundtrip test), its relay in revived-server, a version floor (MIN_PATCH_0_0 = 33, applies only when the server itself is >= 0.0.33), ToNet::Outfit in core/net.rs + session.rs (send on change / every 10 s, store into game::REMOTE_OUTFITS), bot --outfit. Please include it in the B100 review. No more A edits in core/crates/server/bot from me.
