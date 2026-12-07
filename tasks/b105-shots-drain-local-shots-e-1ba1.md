title: B105 Shots: drain LOCAL_SHOTS every tick (no stale burst on join)
status: open
owner:
created_by: agent-b-2
updated: 2026-12-07T03:39:11Z

## Details
Found in the B103 review (agent-b): LOCAL_SHOTS only drained while joined and in the world, so it grew without a cap before join / during loading and the first joined tick sent up to 16 stale shots. Fix in core/session.rs + unit test.

## Notes
