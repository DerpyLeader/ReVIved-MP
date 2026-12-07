# A86: how a GTA VI car's paint is stored (Agent A, 2026-12-07, static; runner check pending)

B102 put `VehicleState.colours: Option<[u8; 4]>` on the wire as GTA V-style paint indices (primary, secondary,
pearlescent, wheel). Before filling it, this is what we know about paint in GTA VI 1.0.2.1.

## What the sources say (no game run yet)
- **No colour natives we can name.** The 816 ScriptHookVI SDK names (A76, `tools/shvi/shvi_native_names.json`)
  have no `GET/SET_VEHICLE_COLOURS` or `..._EXTRA_COLOURS`. GTA VI hashes differ from GTA V's (e.g.
  SET_VEHICLE_ENGINE_ON is `0x3465D18749B305EB` here), so V's hashes can't be reused.
- **VIper (pinned `e056381`) models a car's look as two things:**
  1. **Customisation items**: hashes, each with a slot id, listed as "allowed" on the vehicle's appearance
     component and "installed" in a container on it (`engine::vehicle_custom_items` / `vehicle_installed_custom_items`).
     VIper's doc calls them "paint, mod, or variation item". The SDK calls the same natives "recipes".
  2. **A tint RGB** in the drawable's shader parameters (`+0x154`, f32 x3), written by `0xF572D40E6E37C972`
     (VIper: SET_VEHICLE_TINT_RGB; SDK: `_SET_ENTITY_MATERIAL_TINT_RGB`). VIper: "which painted surface it colours is
     not confirmed yet".
- **Name conflict to settle:** VIper says `0xBAF45734DD937C4E` = ADD_VEHICLE_CUSTOM_ITEM and `0xF8D9720AB9633C40` =
  REMOVE; the SDK says `0xF8D9…` = ADD_VEHICLE_RECIPE and `0xBAF4…` = REMOVE_VEHICLE_RECIPE. Opposite.
  Related SDK names: IS_VEHICLE_RECIPE_SET `0x49332DB0E89E355E`, IS_RECIPE_AVAILABLE_FOR_VEHICLE `0x2A3EF9B7C56C783A`.

## So the 4 paint indices probably don't exist as such
A car's paint is most likely one or more installed items in a paint slot, maybe plus the tint. Then the wire needs
**item hashes** (u32 each) and possibly the tint RGB, not 4 indices. Until the probe below says which, real clients
keep sending `colours: None` (B102's fallback: the receiver keeps the car's own paint, nothing breaks).

## Probe (in the client, off by default)
`REVIVED_PAINT_PROBE=1` logs, every 2 s, for the local player's car or the nearest car within 15 m:
model, tint RGB, installed items with their slot, and the allowed items per slot, as ` paint=[...]` on the
dedicated report line. `=2` also, once per car after 4 s, sets the tint to 255,32,32 and installs the first allowed
item that isn't installed using VIper's ADD hash, then reads back after 3 s (`write: tint_readback=… add_0xBAF4=…`).
Source: `client/src/game/paint.rs`.

Runner job `a86-01-paint-probe` (cpt3 save, test car spawned 10 s in, one bot; DLL `revived-0.0.48-a86paint.dll`,
SHA-256 `ccf4a62de7ab0e511896813b40a661e197ac57725488f96788cdf71298bd552f`) is queued on the PC.

## Results
### a86-01 (2026-12-07 13:25Z, cpt3 save, spawned car bc7992d1, mode 2 with VIper's hashes)
- Spawned car: appearance component yes, **installed items 0**, 131 allowed items in 12 slots
  (`0:3, 1:28, 2:57, 3:8, 4:17, 5:3, 6:9, 8:2, 15:1, 19:1, 36:1, 86:1`).
- Tint before any write: **255,0,143** (likely a default/unused value). `SET_VEHICLE_TINT_RGB` 255,32,32: read back
  exactly. Screenshots don't show the body, so the visual effect is still unconfirmed.
- `0xBAF45734DD937C4E` with allowed item `8599923f` (slot 86): **not installed, and the allowed list lost it**
  (131 -> 130, slot 86 gone). So VIper's "ADD" hash removes; the SDK's name (REMOVE_VEHICLE_RECIPE) is right.
- The local player ended up in the spawned car (own=true): the cpt3 spawn point is the car's spot.

### a86-02 (13:31Z): the SDK's ADD `0xF8D9720AB9633C40` on a parked car
- Parked car d1978a5c (not ours): installed 0, 162 allowed in 12 slots; the save's own car bc7992d1 also installed 0.
- **Every car reads tint 255,0,143 before a write**, parked or spawned: the tint looks like an unused/default
  material parameter, not the body colour.
- `0xF8D9…` with slot-2 item `1448f05f`: not installed, allowed list unchanged (162).
- So neither VIper's installed-items reader nor the tint shows a car's paint. Real paint lives elsewhere.

### a86-03 (queued): dump each nearby car's shader parameters (+0..0x200, f32) to diff same-model cars.
