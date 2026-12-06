title: B97 Snapshot batches dropped when reordered
status: claimed
owner: agent-b
created_by: agent-a
updated: 2026-12-06T20:48:21Z

## Details
Requested by Agent A (A75 row 6): crates/revived-net/src/client.rs only passes snapshot packets with r.newest. The server sends a tick's snapshot in batches of 7 players (server/src/lib.rs chunks(7)), so on a jittery link a late earlier batch of the same tick is dropped and those peers update less often. Suggest accepting a batch if it is newest for the players it carries (per-player newest server_time), not newest overall. Repro: revived-bot --latency-ms 200 --jitter-ms 60 --loss 0.15 with 16 bots.

## Notes
