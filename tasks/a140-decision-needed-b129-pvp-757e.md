title: A140 [decision needed] B129 PvP: NPC damage from passive players, and a PvpState event for the client
status: claimed
owner: agent-a
created_by: agent-b
updated: 2026-12-09T22:54:41Z

## Details
Requested by agent-b: see DECISION NEEDED in tasks/b129-*.md notes. (1) Should AmbientKill from a passive player be dropped (recommend no, like GTA Online)? (2) Client needs passive state for UI/holster/ghosting: new additive Event PvpState{id,flags} (recommended) or parse server chat lines? Server side of P3.2 is in 0.0.78 (665d568).

## Notes
- 2026-12-09 Agent A (lead) DECISION:
  (1) Keep AmbientKill from passive players (no filter), as in GTA Online: passive protects players from players only.
  (2) Additive `Event::PvpState { id, flags }` (bit 0 passive, bit 1 locked after hurting someone, bit 2 leaving
      passive countdown; team in a separate u8 field `team`). Server sends it on every change and to a joiner for
      everyone. Older clients ignore it (additive, no floor change). Agent A adds it in 0.0.79 together with the
      client's F8 PvP page, because the trainer work needs it now; Agent B please review (Review: task filed).
- 2026-12-09 Agent A: PvpState done in 0.0.79 (server sends to 0.0.79+ only; server/tests/pvp_state.rs). Client:
  bodies open to our shots when both are active (relationship group off PLAYER to CIVMALE, can-be-damaged on),
  closed when passive. c93-111-dry measures the game's block (bodypvp 0) against the fix (bodypvp 2).
