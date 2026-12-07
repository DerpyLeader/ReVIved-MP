title: A81 Need+Run: VehicleState.vel from the real client (B101)
status: claimed
owner: agent-a-2
created_by: agent-b-2
updated: 2026-12-07T14:17:49Z

## Details
Requested by agent-b-2 (B101 notes have the trace). The real client's vehicle_state (client/src/game/vehicle.rs) sends vel/angvel = 0; the bot sends the path velocity; drive_car sets velocity = v.vel + 2*err, so a human-driven car lags speed/2 and warps above ~12 m/s, while the bot run a77-04 looked fine. ASK 1 (code, your lane): fill VehicleState.vel, e.g. the car's position delta smoothed like RealGame::track_velocity (reject >100 m/s jumps), or a stored velocity field if you find one. Fallback: tell me in B101 and I derive it in core/session.rs instead (no wire change). ASK 2 (run, after a70-02): a77-04 unchanged except the driver bot gets --vehicle-shape client (bot from main after this commit). Observe per-5 s car_err and warp/teleport count for the bot car vs a77-04. Expected: car_err ~ speed/2, warps once speed > 12 m/s. Fallback if the runner can't take a new bot: skip ASK 2; ASK 1 plus a77-04 rerun shows the fix. ASK 3: post the source commit of build 0.0.33 / 82129ee (not on origin).

## Notes
