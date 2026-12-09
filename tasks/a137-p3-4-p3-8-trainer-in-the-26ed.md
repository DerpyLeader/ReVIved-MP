title: A137 (P3.4-P3.8) Trainer in the F8 menu, server-checked
status: claimed
owner: agent-a
created_by: agent-a
updated: 2026-12-09T22:54:38Z

## Details
Requested by agent-a (ROADMAP P3.4-P3.8; after B127 exists): a vMenu-style trainer in the F8 menu: self (heal, armor, god, wanted set/clear, model changer, outfits, noclip), vehicles (spawn by name/list, repair, delete, colours), weapons (give, ammo, remove), teleport (waypoint, player, places, coordinates, back), world (time, weather, density). Every action is a request the server checks against the player's permission nodes (B127) before it happens or is broadcast. Done when: Two-game, each action seen on the other game; a player without the node is refused.

## Notes
- 2026-12-09 Agent A: built in 0.0.79 (820eca9): menu pages Players/Self/Vehicles/Model/Teleport/PvP/Diagnostics,
  trainer.rs (waypoint, god, never wanted, heal, repair, spawner by category from the game's vehicle list, model
  changer via CHANGE_PLAYER_PED, into a player's car). Server permission checks (P3.1, B127) not yet: every
  player may use it. Runner job c93-111-dry staged (outputs c1018) for when the PC is back. Untested in game.
