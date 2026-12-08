title: A106 Tool: stalled-thread sampler (where is the title stuck when traffic copies freeze it?)
status: claimed
owner: agent-a
created_by: agent-a
updated: 2026-12-08T01:18:22Z

## Details
Lead task. The freeze at a busy road is the title's main loop stopping outside our tick; its watchdog (fn 0x2215A60) aborts 30 s later. client/src/game/stall.rs samples every thread's RIP and the game return addresses on its stack from the status thread when our tick has not run for 10 s and 20 s (STALL[2], STALL[4] in the status line), and on the command 'threads'. Read the RVAs with tools/analysis/natdis.py.

## Notes
