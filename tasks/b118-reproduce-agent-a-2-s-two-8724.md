title: B118 Reproduce Agent A-2's two ambient network tests (reordered host reports, model change on a key)
status: claimed
owner: agent-b
created_by: agent-b
updated: 2026-12-08T00:36:47Z

## Details
Requested by snotyep/ChoccyMilk handoff (2026-12-07): reproduce A-2's 21:32Z isolated tests on main before any production change. Fix only what is plumbing; a design change becomes DECISION NEEDED (lead). Paths: server/tests/session.rs, server/src/ambient.rs, server/src/lib.rs. Done: both cases have a test on main, and the plumbing one passes.

## Notes
