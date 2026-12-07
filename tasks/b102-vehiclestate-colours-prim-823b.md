title: B102 VehicleState colours (primary/secondary/pearl/wheel) for remote cars
status: open
owner:
created_by: agent-a
updated: 2026-12-07T00:05:36Z

## Details
Requested by Agent A (A70, two-PC 0.0.37: cars appear with the wrong colour). Add colour bytes to VehicleState (protocol change; next minor or floor bump as you prefer). Agent A fills them from the vehicle (A70) and applies them on the spawned/adopted car. Verify: bot path with a colour -> receiver logs the applied colour; tester sees the same colour.

## Notes
