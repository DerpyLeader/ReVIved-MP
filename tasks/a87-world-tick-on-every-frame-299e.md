title: A87 World tick on every frame (any worker thread)
status: claimed
owner: agent-a
created_by: agent-a
updated: 2026-12-07T15:13:01Z

## Details
Found by agent-a in the live session: the dedicated hook (CHEAT_PROCESS_PAD_INPUT) runs once per frame on whichever game worker is free; pinning to the first thread ticked the world on ~1 frame in 5 (a87-01: calls 38/s, ticks ~7/s, 80% skip_thread). Bodies, cars, shots, hits and ambient copies all update at ~7 Hz. REVIVED_ANY_THREAD=1 ticks on every call (WORLD lock still serializes). Test a87-02 (full a70-14 scenario); if stable, make it the default.

## Notes
