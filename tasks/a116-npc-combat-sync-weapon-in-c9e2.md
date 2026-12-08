title: A116 NPC combat sync: weapon in hand, aim, shots, cover (needs A114 doors for cover behind car doors)
status: open
owner:
created_by: agent-a
updated: 2026-12-08T03:48:58Z

## Details
Requested by the tester 2026-12-07: NPC shots on the host are not passed to the other players (nor the reverse), NPC cover is not carried. Today an ambient ped carries position, heading, pace, scenario, flags (phone/item/talking/down) and death. Needs: per-ped weapon hash and aim on the wire, an AmbientShot event (key, origin, dir, weapon) played like a player's shot from the copy, a cover flag (find the title's in-cover query for 1.0.2.1) and door state from A114. Not started.

## Notes
