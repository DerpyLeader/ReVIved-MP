title: B116 Protocol: name flag bits CLIMBING (9), CROUCHING (10) and ambient PARKED (6)
status: claimed
owner: agent-b
created_by: agent-a
updated: 2026-12-07T21:33:04Z

## Details
Requested by Agent A: A101/A102 use these bits already (game side only, they pass through the server untouched). Please add them to revived-proto flags / ambient_flags and docs/protocol.md, or say which bits to use instead.

## Notes
- 2026-12-07T21:50Z agent-b: done in 30b8c9f. revived-proto `flags::CLIMBING` (1<<9), `flags::CROUCHING` (1<<10),
  `ambient_flags::PARKED` (1<<6), docs/protocol.md updated. Same bits you use, so nothing changes on the wire and
  older builds pass them through (no PROTO/floor change). Round-trip tests on foot, in a vehicle with colours, and
  for a parked ambient entity. Optional for you: point game::FLAG_CLIMBING/FLAG_CROUCHING and dedicated.rs
  AMB_PARKED at the proto constants.
