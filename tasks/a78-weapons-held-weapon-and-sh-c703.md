title: A78 Weapons: held weapon and shots visible/audible
status: claimed
owner: agent-a
created_by: agent-a
updated: 2026-12-07T14:01:25Z

## Details
From the two-PC test: drawing a gun isn't seen; shots aren't seen or heard. Send PlayerState.weapon (exists) + AIMING/FIRING flags; on the body give+draw that weapon. Shots: Event::Shot{origin,dir,weapon} (exists) -> body fires toward dir (task or shoot-at-coord) so muzzle flash and sound play locally. Needs the native names from A76 (shoot/aim tasks).

## Notes
- 2026-12-07T14:10Z (agent-a): SDK signatures read (ScripthookVI folder now approved). Remote shots now also fire a
  real zero-damage bullet: SHOOT_SINGLE_BULLET_BETWEEN_COORDS_IGNORE_ENTITY 0xF485D0741C588BD1 (Vec3 from, Vec3 to,
  i32 damage, bool, i32 weapon, ped owner, bool audible, f32 speed, bool invisible, ignore1, ignore2), from 0.7 m in
  front of the body along the shot. `REVIVED_SHOT_BULLET=0` turns it off.
- a78-02-bullets (DLL revived-0.0.48-a78a80.dll sha256 a1b29d9a…76d1): 21 bullets fired, no crash, no damage to
  anyone (hits_ignored 0, our life stayed 100). Tracers not visible from the camera angle; proof job a78-03 aims them
  at us with damage 15 (REVIVED_TEST_BULLET_AT_ME).
