title: A96 Fix: a standing player's weapon/state changes reach the other game late (suspect: sending stops when in_world is false in the idle camera)
status: claimed
owner: agent-a
created_by: agent-a
updated: 2026-12-07T20:09:19Z

## Details
Found in two-game live session c93-09 (docs/findings/a93-viewer-tests.md, problem 1): pistol drawn at 72291.47, other game still net_weapon=0 at 72296.64, arrived with the aim at 72301.18; same in a car in c93-07. Check client/src/core/session.rs (states are not sent when !in_world) against what makes in_world false (idle cinematic camera for a standing player). Confirm by logging in_world in cmd.rs report; then keep sending while the player ped is valid, or narrow the 'not in world' test to loading and real cutscenes. core is B's file: if the fix is there, file it as B<n> with this evidence.

## Notes
