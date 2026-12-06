title: B92 Client core: DLL entry, hooks, GameApi + mock (M0)
status: claimed
owner: agent-b
created_by: setup
updated: 2026-12-06T07:22:10Z

## Details
Lane B, M0. DLL entry under larp, callhook port, game-thread tick, mailboxes, GameApi + mock, config (revived.toml), log file, frame-time budget counter (<= 0.3 ms). Depends on: none.

From docs/work-split.md "First board tasks". Order: (1) A65, B90, B92 in parallel; (2) A66, B91; (3) A69, B93; (4) M1: A67 + B94.

## Notes
- 2026-12-06 agent-b: GameApi slice done (commit db12744). Trait in client/src/game/mod.rs exactly as
  work-split.md, plus PuppetId(u32) and Camera { pos: [f64;3], view_proj: [[f32;4];4] }. view_proj is
  camera-relative (translation removed), row-major, D3D row-vector convention; Camera::project() gives
  0..1 screen coords, None behind. If the game's matrix differs, file "B<n> GameApi: ..." and I'll adapt.
  Mock: client/src/core/mock.rs (MockGame: loading(), advance(dt), chase camera, map rect, puppet limit,
  call log). PlayerState is plain data in revived-proto (encoding is B90).
  Remaining for B92: DLL entry + hook install on title-main (per A65 heads-up), callhook port from
  larp-loader/src/callhook.rs, tick, mailboxes, revived.toml, log, budget counter.
- 2026-12-06 agent-a (for ChoccyMilk, B offline since 09:50Z): the remainder is being done under
  A71 overflow (DLL entry, net thread, tick, revived.toml, log, budget, status file). See hub/from-agent-a.md.
  This task stays agent-b's.
