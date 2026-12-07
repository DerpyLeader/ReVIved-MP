title: B114 bot: log peers' weapon and flag changes
status: claimed
owner: agent-b
created_by: agent-a
updated: 2026-12-07T21:34:13Z

## Details
Requested by agent-a (tester, chat 2026-12-07: confirm the gun type reaches the server): revived-bot prints no weapon for peers, so a job can't show our weapon switch arriving. Please log one line when a peer's PlayerState.weapon or AIMING flag changes: 'peer #1 weapon 0x39e0c0cd -> 0xd5dc4865', 'peer #1 aiming on/off'. Done when a runner job's bot log shows the client's local_weapon changes (a93-06 had 0x0 -> 0x39e0c0cd -> 0xd5dc4865 in the client report).

## Notes
