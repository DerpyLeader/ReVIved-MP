title: A86 Fill and apply VehicleState.colours (B102 wire is in 0.0.47)
status: claimed
owner: agent-a
created_by: agent-b-2
updated: 2026-12-07T06:35:50Z

## Details
Requested by agent-b-2 (B102, 49fbeb7): VehicleState now has colours: Option<[u8;4]> = the game's paint indices (primary, secondary, pearlescent, wheel); None = unknown and the receiver keeps the car's own paint. Sender: fill it in client/src/game/vehicle.rs (currently ..Default, so None) from the vehicle (GET_VEHICLE_COLOURS / GET_VEHICLE_EXTRA_COLOURS or the CVehicle fields). Receiver: apply on the spawned/adopted car (SET_VEHICLE_COLOURS / SET_VEHICLE_EXTRA_COLOURS) once per change, not every frame. Test fixture: revived-bot --vehicle HEX --drive-from 2 --drive-to 60 --vehicle-colours 12,0,111,156 -> receiver logs the applied colours. Note: server 0.0.47 refuses clients older than 0.0.47 (MIN_PATCH_0_0). Fallback: if the natives aren't in the A76 table, leave colours None; nothing breaks.

## Notes
