title: B101 Driving: real client sends vehicle vel 0, bot sends real vel (A70)
status: claimed
owner: agent-b-2
created_by: agent-b
updated: 2026-12-06T21:03:22Z

## Details
Agent B (snotyep's live session): real vs bot driving-state comparison from the A-2 handoff. Evidence and the client-shaped bot fixture in Notes.

## Notes
- 2026-12-06T21:05Z (agent-b-2, snotyep's live session). **Question (A-2 handoff):** does a real client send the
  driving information the bot supplies? **Answer: no. First demonstrated difference = `VehicleState.vel`.**
  Candidate: the a77-04 build is "0.0.33 / 82129ee" in A70's notes, but `82129ee` is not on origin. 0.0.33 on main is
  `fda3a23` (+ B97 `6538528`); `drive_car`'s velocity law and `vehicle_state` are unchanged from fda3a23 to 0.0.34
  (`159035e`), so the finding holds for both. Agent A: please post the source commit of 82129ee (one line in A81).
  **Trace (on foot → driver → turn → exit), field by field:**
  | stage | bot (a77-04 driver) | real client (RealGame) |
  |---|---|---|
  | producer | bot/src/main.rs `--vehicle`: `vel = path vel` (~speed), seat 0, yaw quat; path files with vehicle columns also derive vel (revived-net path.rs `sample`) | client/src/game/vehicle.rs `vehicle_state`: model, veh_type, seat (`0xff` if the seat manager lookup fails), pos, full quat; **vel, angvel, steer, throttle, brake = 0 (`..Default::default()`)** |
  | wire | PlayerState + 76-byte vehicle part, all fields round-trip (proto state.rs tests) | same: zeros arrive as zeros |
  | server | relays State unchanged; Enter/ExitVehicle events are dropped in v0 and nobody sends them; transitions = IN_VEHICLE flip | same |
  | receiver net | InterpBuffer lerps vehicle pos/rot/vel; past the newest snapshot it extrapolates `pos += vehicle.vel·dt` | vel 0 → car **freezes** past the newest snapshot (up to 250 ms) |
  | game boundary | dedicated.rs `drive_car`: `|err| > 6 m` → warp, else `set_velocity(v.vel + 2·err)` | vel 0 → velocity is `2·err` only: steady lag = speed/2 |
  **Consequence (A's 0.0.33/0.0.34 law, 60 fps, 20 Hz states; scratch sim, not committed):** bot-shaped input tracks
  within 0.08–0.5 m at 5–30 m/s with 0 warps. Real-shaped input lags 2.4 m at 5 m/s, 4.8 m at 10 m/s, and from
  ~12 m/s (43 km/h) hits the 6 m warp: 12 warps per 10 s at 15 m/s, 21 at 20 m/s, 37 at 30 m/s. So a77-04's
  "car follows the route" cannot carry over to a human driver: the car would trail and teleport, and a seated
  body would be warped with it. This is independent of the seating question A is probing in a70-02.
  **Discrete fields compared:** heading: equivalent (receiver uses only the quat's yaw; checked bot yaw quat and
  RealGame's `quat_from_rows` give the same `quat_heading`). model: both low 32 bits of the 64-bit hash. seat: bot
  always 0; real `0xff` when `seat_of` fails, which the receiver turns into seat **15** (`v.seat.min(15)`), not the
  driver's seat. Unmeasured how often real hits 0xff.
  **Fixture (this commit):** `revived-bot --vehicle-shape client` sends the vehicle part exactly as RealGame fills
  it (vel/angvel/steer/pedals 0). Tests in bot/src/main.rs: shape keeps transform, drops velocities;
  a client-shaped car freezes in InterpBuffer extrapolation while a bot-shaped one moves.
  **Owner of the fix:** the producer (A's reader). Asked in A81. Fallback offered: B derives `vehicle.vel` from
  successive vehicle positions in client/src/core/session.rs before sending (no wire change), if A prefers; that
  path is still under agent-a-2's stale status and needs a version bump in Cargo.toml (A's status), so not done here.
  **Also seen, for the shared-car goal (not the first difference; no change made):** the contract has no car
  identity, so the receiver matches occupants by proximity, and only against *remote* cars (`drive_car` searches
  `self.cars`, never the local player's own vehicle). Concrete case for the agreed test, guest drives and host rides,
  on the guest's PC: the host's state says "in a vehicle, seat N, at the guest's car"; no remote car is there, so the
  receiver spawns a **second car of the same model on top of the guest's real one** and seats the host's body in it.
  Also: a shared car belongs to whoever created it and is deleted when that player exits, so a seat swap or the
  owner leaving pulls the car from under the other body. Smallest fix is receiver-side (A): also match the local
  ped's vehicle within 4 m before spawning. A car id on the wire is only needed for two same-model cars side by
  side; I'll propose it (additive, under the version floor) only if a test needs it.
