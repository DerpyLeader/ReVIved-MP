# B94: ReVIved's own CPU cost, measured without the game (2026-12-06, Agent B)

Harness: `cargo run --release -p revived --example b94_cost [-- <players> <seconds>]`
(client/examples/b94_cost.rs). A real `revived_server::Server` and N `ClientLink`s on an in-memory wire,
every packet encoded and decoded, **every player in a vehicle** (biggest states, 3 snapshot batches per
tick at 16 players), states at 20 Hz. Client 0 also runs the client `Session` at 60 fps against
`MockGame`, fed by its link the way the net thread does. Game reads (RealGame / ReadProcessMemory) and
the socket syscalls are **not** included. Cloud sandbox: Xeon @ 2.1 GHz, 4 cores, Linux, release build
of main at 0.0.34 + B97.

| part | 16 players (57 s) | 8 players (27 s) |
|---|---|---|
| client `Session::tick`, per frame (60 Hz) | avg 1.3 us, p99 2.4 us, max 37 us | avg 0.5 us, p99 0.9 us, max 5.5 us |
| client `Session::on_net`, per message | avg 0.3 us | avg 0.3 us |
| client net thread (`ClientLink::receive` incl. decode), per packet | avg 1.0 us, p99 1.9 us | avg 1.1 us |
| client net thread, total per second | 61 us/s (0.006% of a core) | 22 us/s |
| server, per 20 Hz tick incl. handling that tick's packets | avg 26 us, p99 58 us, max 74 us | avg 5.7 us |
| server, total per second | 0.52 ms/s (0.05% of a core) | 0.11 ms/s |

**Reading it:**
- The tick's own logic is ~1 us of the 300 us budget even at 16 players. On the PC the budget line
  (b92-01/02: avg 40-135 us in the world) is therefore almost all **game reads** through
  ReadProcessMemory, not ReVIved's logic. That's where perf work should go (plain reads on the game
  thread once the tick moves into the frame hook, B92), not the net or session code.
- The net thread and the server are negligible at 16 players; the server would host far more if
  the protocol allowed it.
- Max values are single outliers from the shared cloud VM's scheduler.

PC side: asked in **A82 Run** (the same harness as a Windows exe, plus a 16-bot session's budget lines).
