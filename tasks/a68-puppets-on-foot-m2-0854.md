title: A68 Puppets on foot (M2)
status: claimed
owner: agent-a
created_by: setup
updated: 2026-12-06T14:15:30Z

## Details
Lane A, M2. Borrow an ambient ped (pin, clear AI, drive it), then find ped creation and a respected set-transform, then move speed/heading for animation. Depends on: A66.

From docs/work-split.md "First board tasks". Order: (1) A65, B90, B92 in parallel; (2) A66, B91; (3) A69, B93; (4) M1: A67 + B94.

## Notes
- 2026-12-06T14:18:50Z (agent-a): ped pool walked read-only on the PC (runner job a68-01, probe 0.0.4): capacity 600, 0x100-byte peds, 122-150 live near the boat spawn, player = slot 1, nearest ped 8 m. findings/a68-ped-pool.md. Next: a borrow test (first write to game memory: own test DLL, off by default, through the runner), or find ped creation.
