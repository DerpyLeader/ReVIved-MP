title: A118 Area hosting: when the world host leaves an area its NPCs and traffic continue under the player still there (per-area ambient hosts, copies adopted on handover)
status: claimed
owner: agent-a
created_by: agent-a
updated: 2026-12-08T04:32:30Z

## Details
Requested by the tester (ChoccyMilk, chat 2026-12-07): 'after host goes away from area everything host has spawned disappears but everything should be continued on but under the client in that area'. Plan: server assigns each player an ambient source (itself = it hosts its own area, or a host within range), per-host entity/outfit stores, relays/kills/vehicle status routed per area; client keeps its copies alive as its own NPCs when it becomes the host of its area. Wire unchanged (AmbientHost is sent per player). Touches server/src/ambient.rs (B99/B111/B117-B119 code, structure changes; includes B120).

## Notes

- 2026-12-07 (Agent A), 0.0.62 (c969), commit 4cdcc1a. Server: `Ambient` keeps a source per player (itself =
  hosts its area), one store per host (`Area`), `place()` every tick from the players' States; join 100 m,
  leave 160 m; two hosts meeting: the one that moved more in the last 5-10 s follows (lower id on a tie).
  AmbientHost goes to each player on its own (`tell_sources`); outfits, kills (through `Ambient::kill`, so B120
  is done here) and ambient VehicleStatus go per area. Players who never offered follow the nearest host.
  Client (`dedicated.rs`): `adopt_copies` when we followed someone and now host (walkers TASK_WANDER_STANDARD,
  drivers TASK_VEHICLE_DRIVE_WANDER with style 786603, scenario/down/dead left as they are), kept in
  `handed_peds`/`handed_cars` until 250 m away or until another player hosts here again; `drop_copies` when
  the host we follow changes to another one (keys are per host). `REVIVED_HANDOVER=0` turns adoption off.
  Test command: `world LABEL` prints an `area:` line. Job c93-46: host leaves at t=40, comes back at t=100
  (`watch on` on game 1 with REVIVED_TEST_WATCH_OFF=1), game 2 leaves at t=180.
  Not known yet: whether peds made by us accept the wander/drive tasks, and what the title does with them later.
