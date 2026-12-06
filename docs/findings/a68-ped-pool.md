# A68: the ped pool, for puppets (Agent A, 2026-12-06)

Runner job a68-01-ped-pool: boat save, probe 0.0.4, 70 s in the world, no input. The pool was walked read-only
every 5 s. Numbers only.

## The pool (`[0x0abb6918]`; larp's fallback is `[0x0abbe7d8]`)
| Header field | Value seen | Meaning |
|---|---|---|
| +0x00 u64 | 0x100030000 | storage: peds are `storage + slot × elem` (fixed low addresses this run) |
| +0x08 u32 | 0x100 | element size |
| +0x0c u32 | 0x258 (600) | capacity (the probe read 4096 flags because the flag array runs on; 600 is the real size) |
| +0x10 u32 | 1 → 0x34 → 0x92 | count of live peds (rises as the world streams in) |
| +0x28 u64 | flags array | u32 per slot, occupied when `flag & mask == mask` (larp) |
| +0x30 u32 | 0x0001ffff | the occupied mask / index mask |

## What's in it
- The pool goes from 4 occupied slots at the first dump (43.6 s) to 56 at 48.6 s and 150 at 64.6 s, then 122–133.
- **The player is slot 1:** the ped at 0x100030100 is the same as `[LOCAL_PLAYER]`, type byte 3.
- The nearest other ped is 8.0 m from the player. 12 peds are within 37 m, some on the water (z ≈ −1) and some on
  higher decks (z ≈ 19–25).
- **Model info `[ped+0x20]` is shared by peds of the same model:** slots 41/42 and slots 5/6 have the same
  pointer. Its first 0x20 bytes hold 2 pointers and a constant, but no hash. The model hash is further in
  (to find, for `PlayerState.model`).

## For puppets (A68 plan)
1. Pick the nearest ambient ped that isn't the player, isn't in a vehicle, and is within ~50 m.
2. "Borrow" it: pin it so it isn't removed, stop its AI, drive its transform. **This is the first time
   ReVIved would write to game memory**, so it starts behind an off-by-default switch, in its own probe/test
   DLL, through the runner.
3. Alternative: find ped creation (the blueprint's second step) and make our own.
