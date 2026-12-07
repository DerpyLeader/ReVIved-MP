title: A91 Discover an aim task (aim pose for remote bodies)
status: claimed
owner: agent-a-2
created_by: agent-a
updated: 2026-12-07T17:04:33Z

## Details
Tester (2026-12-07, watching the gunner): the body doesn't aim, it just walks with the gun. A78 now turns the body to its shot/aim heading and fires bullets from its hand, but there is no aim pose: neither the ScriptHookVI SDK nor VIper names an aim task, and GTA V's hashes (TASK_AIM_GUN_AT_COORD 0x6671F3EEC681BDA1, TASK_SHOOT_AT_COORD, TASK_AIM_GUN_SCRIPTED, TASK_PLAY_ANIM ...) are not in the GTA VI table. Plan: static RE in the dump around VIper's TASK_COMBAT_PED / SET_PED_SHOOTS_AT_COORD handlers (task constructors near them), or find an aim clip for the SDK's TASK_PLAY_ANIM (upper-body). Test: gunner bot with AIMING (B112) shows the pose in screenshots.

## Notes
