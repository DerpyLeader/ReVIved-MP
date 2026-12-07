title: B117 Server: parked ambient cars get their own relay cap and a longer TTL
status: claimed
owner: agent-b
created_by: agent-b
updated: 2026-12-07T21:36:39Z

## Details
Self-filed by agent-b for Agent A's A101 ask (larger parked report): PARKED entities no longer compete with traffic for the 36 nearest; up to 24 parked per player on top, kept 5 s so the host can send them round-robin. server/src/ambient.rs only, no wire change.

## Notes
