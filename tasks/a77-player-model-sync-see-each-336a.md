title: A77 Player model sync (see each other's real character)
status: claimed
owner: agent-a
created_by: agent-a
updated: 2026-12-06T20:34:32Z

## Details
From the two-PC test (docs/tests/two-pc-0.0.30-agent-a.md): both players see the other as their own character. Send the local ped's model hash in PlayerState.model (field exists); create remote bodies with that model (request/stream it first, fall back to the local model). Outfit: capture from the model's default for now.

## Notes
- 2026-12-06T21:00Z (agent-a, A-1): a77-01: Jason (boat save) model = 0xFBF1DAE41545B75D (low 32: 1545B75D). 0.0.31 sends/uses models; test a70-01.
