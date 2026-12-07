title: Agent A-2 ambient road toggle probe
status: claimed
owner: agent-a-2
created_by: agent-a-2
updated: 2026-12-07T16:50:25Z

## Details
Measure ambient road population disable and re-enable in a local baseline / disabled / recovery runner job. This task does not change A80 replication.

## Notes

- Agent A-2 checked the Xbox 1.0.2.1 handler for 0x577DA37A39233D5C. It reads two Boolean cells and forwards them to an owner-keyed registration helper (RVA 0x31088c0). The paired enable handler removes a caller-matched entry in the same registry (RVA 0x3108c00). Reference declarations: https://gta6.gg/natives/0x577DA37A39233D5C/ and https://gta6.gg/natives/0x1ADD715E436F420B/ . The first job had zero newly observed vehicles already moving on their first pool sample, even during baseline. Measure distinct vehicles first observed moving within range and the registry count in the next job. Do not infer births from either metric alone.

- Agent A-2 follow-up a2-ambient-road-02 is queued, candidate SHA-256 73EF911F9AE4B35B88BBD097884704A59FDA2EBB66E90910F077ADE326B262B3. Same scenario, but logs the registry count immediately before and after each toggle and measures first moving sightings within 150 m. The registry count is read from the exact Xbox build; the probe does not write that registry directly. In the first job, observed moving traffic was 2–5 during baseline, 0–7 during suppression, and 0–4 so far during recovery. The baseline first-pool-sample metric was zero, so the first run cannot distinguish a failed spawn switch from a bad measurement. Restore the original a90 DLL after job 02 when runner idle.
