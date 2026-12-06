# What we know of build 1.0.2.1 for ReVIved (owner Agent A)

Addresses are virtual addresses at the preferred base 0x140000000; RVA = address − 0x140000000.
Most of this was found for xVIce and is used there:
- `victory-nvidia/crates/victory-hle/src/mousehook.rs`;
- `victory-nvidia/crates/victory-loader/src/teleport.rs`, which credits the ProjectLeonida/mandy mod
  menu (GPL-3.0).

Before using any hook target, ReVIved compares its prologue bytes; mousehook.rs has the expected
bytes for every one listed there.

## Known
### Player
- **Player ped global.** Found by the pattern
  `48 83 EC 38 48 8B 05 ?? ?? ?? ?? 48 89 CA 48 85 C0 74 1B C5 F8 28 40 70` (the title's "player
  position" function, which calls 0x144dc3790). The rel32 at +7 (from +11) gives the global.
  mousehook.rs also names `LOCAL_PLAYER` RVA 0x0ab56e38.
- **Ped transform.** A 4×4 matrix at ped+0x40. The position row is at ped+0x70: x, y, z f32 plus two
  i16 sector numbers in the 4th dword (low = sx, high = sy). World position =
  (x + 32·sx, y + 32·sy, z).
- **Writing the position alone doesn't move the player.** The title puts it back within a frame.
  teleport.rs moves every copy that moves with the player, written every 2 ms, and finds the copies
  by searching memory (1 minute after spawn). Scripted scenes also put the player back.

### Entity pools and components
- Pools: peds `CPed::ms_pPool` RVA 0x0abb6918; entity pools array RVA 0x0abbe7c0 (+type×8), where
  vehicles are type 2 (0x0abbe7d0, handle bits 0x40000) and peds type 3 (0x0abbe7d8, handle bits
  0x60000). Invalid handle index 0x1ffff.
- Ped component table: stride RVA 0x0abbeecc, map RVA 0x0abbeed8 (u16, 0xffff = absent), pools RVA
  0x0abbeee8 (+comp×16 = base, +8 = elem size).
- Ped vehicle state: component 0x47 (+0x10 & 0x20 = in vehicle, +0x898). Fallback component 0x46
  (+0xdb2 & 1, +0xda0).
- Vehicle model: `[veh+0x20]` = `CVehicleModelInfo`. `(u8 [mi+0x99] & 7) == 5` means a vehicle.
  `eVehicleType` u32 at veh+0x1dc: 0 car, 1 plane, 2 quad, 5 heli, 6 blimp, 7 bike, 8 bicycle,
  9–11 boat, 12–13 train.
- Seats: global component registry RVA 0x0abbf3b0 (stride 0x238). Vehicle `+0x77` = `CSeatComponent`
  slot (0xff = none). seat_comp+0x40 = `CSeatManager`.

### Frame, camera, UI and map
- **Per-frame candidate.** `look_pull` 0x140e4e3d0 (prologue `41 57 41 56 56 57 55 53`) feeds both
  cameras each frame: `camOrbitAimRigNode::Update` 0x14420a0e0 and `camFirstPersonOrFreeCam::Update`
  0x143220c70. Follow-cam auto-centre call site 0x1407c5ee1 → 0x140b69900.
- **Engine time.** Milliseconds u32 at RVA 0x0abbef40.
- **Pause and UI flags.** Frontend active RVA 0x09848c01; user pause 0x0abbe2e0; menu pause
  0x0abbe2e1; system pause 0x07446278; extra 0x07453ed0; modal manager 0x09e24df8; HUD manager
  0x0999abd8.
- **HUD components by joaat.** `hud_quick_select` 0x2c790e9c, `pause_menu` 0x01c46ad2, `shop_menu`
  0x4ce02008. The title uses RAGE `joaat` hashes.
- **Pause map.** Manager RVA 0x074fc260; update 0x142322ea0; screen-normalized→world 0x1422da8c0;
  get-camera call site 0x142322ec3 → 0x142324020; interior mode 0x1422da980. Used for blips.
- **Archives.** The title loads `script.rpf`, among others (scripts, for the natives research track).

## Unknown (to find, with the board task that finds it)
| What | Why | Task |
|---|---|---|
| Ped heading, velocity, move mode (walk/run/sprint), jump/ragdoll flags | PlayerState | A66 |
| The active camera's view-projection (memory or constant buffer) | name tags | A66 |
| A once-per-frame world update function on the game thread | safe reads and writes | A66 |
| The local ped's model hash (Lucia/Jason) | puppet model | A66 |
| Ped pool slot layout + how to pin a ped and clear its AI | borrowed puppet | A68 |
| The ped-creation function (via pool allocation callers) | real puppets | A68 |
| A set-transform function the title respects (not put back) | moving puppets | A68 |
| Desired heading / move speed in the motion or task system | natural animation | A68 |
| Vehicle creation, transform/velocity setters, put-ped-in-seat | M3 | A70 |
| Time of day and weather globals and setters | M5 | later |
| Native table and dispatcher in the script VM | research track | later |
