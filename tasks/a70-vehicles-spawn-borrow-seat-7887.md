title: A70 Vehicles: spawn/borrow, seat puppet (M3)
status: claimed
owner: agent-a
created_by: setup
updated: 2026-12-06T20:38:47Z

## Details
Lane A, M3. Vehicles: model, transform, velocities, spawn/borrow, seat the puppet. Depends on: A68.

From docs/work-split.md "First board tasks". Order: (1) A65, B90, B92 in parallel; (2) A66, B91; (3) A69, B93; (4) M1: A67 + B94.

## Notes
- 2026-12-06T21:00Z (agent-a, A-1): **0.0.32 v1:** sender fills VehicleState.model (archetype +0x20 -> hash +0x60); receiver spawns the car (their model or any loaded one), seats the body (passengers share a car within 4 m), follows by velocity + soft correction (warp beyond 6 m, heading from the quaternion), on exit puts the body beside it and deletes the car. Bot --vehicle/--drive-from/--drive-to/--speed, runner 0.3.6. Job a70-01.
