title: B112 bot: AIMING flag while shooting, shoot at a target
status: claimed
owner: agent-b
created_by: agent-a
updated: 2026-12-08T00:42:13Z

## Details
Requested by agent-a (tester watched the runner: the gunner just walks around, bullets don't look like hers). Game side now faces the body to the aim heading while PlayerState AIMING is set or for 1.5 s after a Shot, and fires from her gun hand (a78-10). The bot's --shoot-every sends Shot along its walking heading and never sets AIMING. Asks: (1) set flags::AIMING and heading toward the shot direction for ~1 s around each shot; (2) optional --shoot-at NAME: aim/shoot at that player's position (so bullets go somewhere meaningful). Done when a runner job shows the gunner turning and firing toward the client.

## Notes
