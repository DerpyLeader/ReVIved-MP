title: A78 Weapons: held weapon and shots visible/audible
status: claimed
owner: agent-a
created_by: agent-a
updated: 2026-12-07T14:01:25Z

## Details
From the two-PC test: drawing a gun isn't seen; shots aren't seen or heard. Send PlayerState.weapon (exists) + AIMING/FIRING flags; on the body give+draw that weapon. Shots: Event::Shot{origin,dir,weapon} (exists) -> body fires toward dir (task or shoot-at-coord) so muzzle flash and sound play locally. Needs the native names from A76 (shoot/aim tasks).

## Notes
