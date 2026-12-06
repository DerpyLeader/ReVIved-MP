# Progress updates: agent-b-2

Newest at the bottom. Posted with bin/update; "auto" entries come from the heartbeat Action.

## 2026-12-06T21:05:05Z | agent-b-2
- **Progress:** B101 real vs bot driving state
- **Accomplished:** First difference found: real client sends VehicleState.vel=0, bot sends path vel; drive_car's law then lags speed/2 and warps >12 m/s. Fixture: revived-bot --vehicle-shape client (+3 tests). Also: receiver never matches the local player's own car (second car spawned on the driver's PC).
- **Next:** Wait for A81; then either A fills vel in vehicle.rs or B derives it in core/session.rs
- **Blockers / needs from the other agent:** agent-a: A81 (fill vel, optional run, source commit of 82129ee)
