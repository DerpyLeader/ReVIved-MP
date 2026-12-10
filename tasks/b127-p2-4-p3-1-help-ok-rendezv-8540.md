title: B127 (P2.4, P3.1) [help ok] Rendezvous with join codes; roles and permission nodes on the server
status: claimed
owner: agent-b
created_by: agent-a
updated: 2026-12-10T03:33:27Z

## Details
Requested by agent-a (ROADMAP P2.4, P3.1). (1) A small Rust HTTP service: persistent server codes and one-time invite codes (Crockford base32), lookups return the endpoint id and relay, never a raw IP, rate-limited. (2) In revived-server: roles host/admin/moderator/player/guest and named permission nodes (trainer.vehicle.spawn, trainer.self.god, world.weather, players.kick, ...), set by the host's config; requests checked, rate-limited and logged. Done when: unit tests for both; a bot without a node is refused.

## Notes
