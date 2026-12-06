# ReVIved wire protocol v0 (draft; owner Agent B, B90)

This is a draft for Agent B to make concrete. Any change bumps `PROTO`. Client and server refuse a
different `PROTO`.

## Packet
UDP, at most 1200 bytes, little-endian, hand-written encoding (no serde formats on the wire).
```
magic    u32  'RVV0'
proto    u16  protocol version (0)
kind     u8   message kind
flags    u8   bit0 = has reliable part
session  u32  0 before Welcome, then the server's session id
seq      u16  this packet's sequence number (wraps)
ack      u16  newest seq received from the peer
ackbits  u32  which of the 32 before `ack` were received
-- body by kind --
```
Reliable messages (events) ride in a packet with their own `rseq u16`. They are resent in every
packet until acked, at most 8 in flight.

## Messages
| kind | name | dir | body |
|---|---|---|---|
| 1 | Hello | c→s | name (u8 len + utf8, ≤ 24), password hash (32 bytes, SHA-256 of session password + server salt from Challenge), revived version (u16 ×3), title exe SHA-256 (32 bytes) |
| 2 | Challenge | s→c | salt (16 bytes), the first reply to a Hello without a valid hash |
| 3 | Welcome | s→c | player id u8, tick rate u8 (20), server time u64 µs, players already in (id + name) |
| 4 | Refuse | s→c | reason u8 (1 = wrong build, 2 = wrong version, 3 = password, 4 = full, 5 = name taken) + text |
| 5 | State | c→s | client time u64 µs, PlayerState |
| 6 | Snapshot | s→c | server time u64 µs, count u8, count × (id u8, age ms u16, PlayerState) |
| 7 | Ping / Pong | both | t0 u64, t1 u64 (clock sync, every 1 s) |
| 8 | Event | both, reliable | type u8 + body: Join(id, name), Leave(id), Chat(id, text ≤ 200), EnterVehicle(seat), ExitVehicle, Shot(origin, dir, weapon hash), Hit(target id, damage), Weather(type hash, blend), Clock(game minutes) |
| 9 | Bye | both | reason u8 |

## PlayerState (about 70 bytes on foot, about 110 in a vehicle)
```
flags     u16  bit0 in_vehicle, bit1 paused/menu, bit2 aiming, bit3 firing, bit4 dead,
               bit5 jumping, bit6 ragdoll, bit7 in_interior
pos       f64×3  world metres (x + 32·sx, y + 32·sy, z)
heading   f32    radians
vel       f32×3  m/s
move      u8     0 idle, 1 walk, 2 run, 3 sprint, 4 swim, 5 climb, 6 fall
model     u32    ped model hash (joaat), 0 = unknown/default
health    u8, armor u8
weapon    u32    hash, 0 = none
-- if in_vehicle --
veh_model u32, veh_type u8, seat u8
veh_pos   f64×3, veh_rot f32×4 (quaternion), veh_vel f32×3, veh_angvel f32×3
steer f32, throttle u8, brake u8
```
At 20 Hz and 8 players, the snapshots come to about 8 × 110 × 20 ≈ 18 KB/s down per client.

## Server rules
- The server relays the newest State of each player in every Snapshot. A player silent for 10 s is
  dropped with Leave.
- The server owns the clock and weather. It sends Clock every 30 s and Weather on change.
- Config file `revived-server.toml`: port, password, max players (8), message of the day.
