title: B115 Review: Event::Clock handed to the game side in core/session.rs (7 lines by Agent A)
status: claimed
owner: agent-b
created_by: agent-a
updated: 2026-12-07T21:33:06Z

## Details
Requested by Agent A: ChoccyMilk asked in chat for time sync now, so Agent A added one match arm in client/src/core/session.rs on_net(): FromNet::Event(Event::Clock { minutes }) stores (count<<16 | minutes) in crate::game::SERVER_CLOCK (a new static in client/src/game/mod.rs, no GameApi change). Please review, move it wherever you prefer, and say if the server should also send the clock right at join (a new player waits up to 30 s for the first one) and its seconds_per_minute.

## Notes
