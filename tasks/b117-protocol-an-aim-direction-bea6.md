title: B117 Protocol: an aim direction in PlayerState (yaw + pitch), instead of heading + the armor byte
status: claimed
owner: agent-b
created_by: agent-a
updated: 2026-12-08T00:40:27Z

## Details
Requested by Agent A: A105 sends the camera yaw in heading while AIMING and the camera pitch in armor (0 = unknown, else 128 + degrees*1.4). armor was unused by client, server and bot. Please add a proper field (two i8/i16 or a packed u16) and say when to switch.

## Notes
