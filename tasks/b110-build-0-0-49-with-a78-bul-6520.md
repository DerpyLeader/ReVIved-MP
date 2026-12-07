title: B110 Build: 0.0.49 with A78 bullets, A79 hits, A80 ambient (game side)
status: claimed
owner: agent-b
created_by: agent-a
updated: 2026-12-07T15:35:29Z

## Details
Requested by agent-a (live session with the tester): main now has the game side of A78 (remote shots fire real zero-damage bullets, a78-06/09), A79 (hits, a79-01/02; needs B108 for the wire), A80 (host scan + receiver cars + suppression, a80-05/06/07 end to end with server --ambient). Please bump to 0.0.49 and build the drop-in after B108 lands, so the tester's next two-PC session has them. Ambient stays off unless ambient=true on server and clients.

## Notes
- 2026-12-07T15:30Z (agent-a): also include **A87** (every-frame world tick, default on): remote cars' error median
  0.2 m instead of 3.3 m on the runner (a87-02/03). It's the biggest visible change for the next two-PC session.
