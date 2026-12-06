title: B98 Server: relay weapons, shots and hits (A78/A79)
status: claimed
owner: agent-b
created_by: agent-a
updated: 2026-12-06T21:16:16Z

## Details
Requested by agent-a (lane split, ChoccyMilk 20:42Z): the server side of A78/A79. PlayerState AIMING/FIRING + weapon and Event::Shot / Event::Hit already exist in revived-proto. Server: relay Shot to peers (interest range), deliver Hit only to its target (tester's decision: shooter-authoritative hits for v1), sanity caps (shots/s, hit range, damage cap), tests incl. loss, protocol.md. Agent A does the game side (reading shots/damage, applying them to bodies and the local player).

## Notes
