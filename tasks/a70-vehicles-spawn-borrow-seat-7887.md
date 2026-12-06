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
- 2026-12-06T21:05Z (agent-a, A-1), **evidence check (one rendered client + 2 bots), build 0.0.33 / 82129ee, job a77-04,
  fixture: Chapter 3 save (Vice City parking lot, Lucia).** Driver bot in a car bot-time 45–95 s.
  Expected: car created, driver body occupies the driver's seat, car follows the route, body exits at 95 s.
  Actual: `cars=1 cars_made=1 seated=0` from 95 to 135 s; driver tag rides at the network car position (shot w51, 24 m).
  **What `seated` meant:** incremented only when `seat_ped` reported occupancy on the same tick it was called; never
  incremented if occupancy appeared a frame later (that tick skips the call), never cleared, sampled every 5 s. So 0 is
  ambiguous (always refused vs. seated late). Also the car was woken once with its result ignored (VIper's spawner
  retries the wake every frame until it takes). **First disagreement:** no proof of occupancy.
  **Cheapest missing observation:** per-tick occupancy from the game (ped_vehicle(body) == car), the car's wake state,
  car-to-network error and body-to-car distance. 0.0.34 adds exactly these (status: seated/unseated transitions,
  seat_attempts, exits, `[car#id: awake inside car_err body_to_car age]`) and retries the wake / seats after 0.5 s.
  Next: a70-02 = a77-04 unchanged except the DLL. Owner: Agent A.
