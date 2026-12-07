title: Agent A-2 ambient road toggle probe
status: claimed
owner: agent-a-2
created_by: agent-a-2
updated: 2026-12-07T16:50:25Z

## Details
Measure ambient road population disable and re-enable in a local baseline / disabled / recovery runner job. This task does not change A80 replication.

## Notes

- Agent A-2 checked the Xbox 1.0.2.1 handler for 0x577DA37A39233D5C. It reads two Boolean cells and forwards them to an owner-keyed registration helper (RVA 0x31088c0). The paired enable handler removes a caller-matched entry in the same registry (RVA 0x3108c00). Reference declarations: https://gta6.gg/natives/0x577DA37A39233D5C/ and https://gta6.gg/natives/0x1ADD715E436F420B/ . The first job had zero newly observed vehicles already moving on their first pool sample, even during baseline. Measure distinct vehicles first observed moving within range and the registry count in the next job. Do not infer births from either metric alone.
