title: A75 Two-player test plan (0.0.21+)
status: claimed
owner: agent-a
created_by: agent-a
updated: 2026-12-06T18:33:59Z

## Details
Requested by the tester (ChoccyMilk). Priority order; each row lists what must pass.

1. Two real players join: host makes a private session and shares the address; second PC joins; each sees the other's name and body; count 2/16. Late join, disconnect, reconnect with the same name -> exactly one body, one tag, one blip. Wrong password, mismatched build, unreachable host -> clear errors.
2. Falls, ragdolls, death, respawn: observer sees the fall, ragdoll, recovery and walking resume. Death tested separately: dead player respawns in their own game; observer keeps health, position and control and sees one new body at the respawn point.
3. Driving together: one driver plus one observer, then both in one car. Entry, exit, seat swaps, reverse, driver disconnect. Watch for duplicate cars, two players in one seat, floating passengers after exit.
4. Fighting: melee first, then ranged. Capture both screens; one hit = one reaction + one damage event. Decide which machine confirms a hit before PvP damage is on by default.
5. Flying: takeoff, banked turn, landing; add a passenger once solo flight syncs. Check pitch, roll, altitude and seat position from the other PC.
6. Bad connection / crowds: reuse the 16-client server test, then several rendered bots with latency and packet loss. Check choppy walking, repeated join alerts, bodies left after a timeout. Compare frame time and snapshot age with 1 peer vs a crowd.

Hands-off split: rows 2-6 run first on the runner with revived-bot on loopback (a bot with a scripted path stands in for the second player); row 1 and the final pass of each row need the two-PC session (M4) with both humans at their PCs.

## Notes
