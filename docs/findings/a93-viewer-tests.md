# A93: viewer tests, what the other player's screen shows (Agent A, 2026-12-07)

The tester asked for tests that confirm what the other side sees, with screenshots, without a second game
running. How it works, what the first six runs showed, and what broke along the way.

## The viewer step
One game is the **viewer**. Bots (or, later, a replayed recording) are the other players. Two pieces:
- `REVIVED_TEST_WATCH="name@from-to,name@from-to"` (client, `client/src/game/grey.rs`, off by default): keeps the
  local player 4.5 m from that player's body, facing it, for that span of probe time. The normal gameplay camera
  then has the body in frame, with its name tag.
- Runner actions: a screenshot every 8 s, small mouse moves every 5 s (keeps the idle camera off).
Screenshots stay on the PC; this file holds what they showed.

Why not the server recording (B107) yet: it stores position, heading and vehicle only (the `path` format), no
weapon, aim or shots, so replaying it can't show the things in question. Bots with the right flags can.

## What is synced and what isn't (from the screenshots)
| Thing | Run | On the viewer's screen | Verdict |
|---|---|---|---|
| Name tags with distance, session bar | a93-01, 04, 06 | tag over each body and over a driven car, "3/16", ping | synced |
| Body on foot, own outfit | a93-01, 06 | Jason's model and clothes on the driver; a copy of our character on bots sent without a model | synced (model only when the sender gives one) |
| Spawned car: appears, driver in it, moves, driver gets out | a93-01 | cream convertible where the path put it, moved 15 m, driver standing beside it after | synced (`cars_made`, `seated`, `exits_clean=1`) |
| Tyre smoke on a driven car | a93-01 | heavy smoke from the rear wheels while the bot's car moved at walking pace | **wrong**: the wheels spin against how we move the car |
| Held weapon | a93-01 | gunner's body holds the pistol, arm out | synced |
| Sender's own weapon type | a93-06 | client report `local_weapon` went 0x0 -> 0x39e0c0cd -> 0xd5dc4865 as the held item changed (binoculars icon on the HUD at the end) | read and sent; the far end isn't logged yet (bot prints no weapon) |
| World vehicle the viewer also has (same model, same spot) | a93-04b | `cars_adopted=1`, `cars_made=0`, car error 0.1 m: the existing vehicle is used | synced |
| **World car the viewer doesn't have** | a93-06 | bot "sits" in a 45737bdd at the lot spot; the viewer's game has a different car parked there (3fef4c16). The client **spawned a second car on top of it** (z 3.4 instead of 2.3), `cars_made=2`, `cars_adopted=0`; a parked car nearby lost its rear bumper | **broken**: this is the tester's "world car vs spawned car" problem |
| Aim pose (A91) | none | never reached: every run lost its aim phase to a cutscene or a failed teleport | still unseen |

**The world-car finding in plain words.** Parked and traffic cars are made by each player's own game, so the two
games don't have the same car in the same place. When a player gets into a world car, the other client looks for
that model at that spot; if its own game put something else there, it makes a new car inside the old one. Fix
(task A95): when the spot is taken by a different vehicle, remove that local vehicle (or move the new car clear)
before spawning. With A80 ambient sync on, the host's cars replace local ones and the mismatch mostly goes away.

## Fixture problems met (so the next jobs don't repeat them)
- **Boat save:** Jason leans on the railing and is locked until a movement key (tester: W). Placed near other
  props he leans again and a cinematic takes the camera (a93-04b lost its second half). The tester asked to stop
  using it for this.
- **Long teleports don't work from a job.** 4 km away the ground never loads (a93-03 waited 100 s); a blind warp
  landed once (a93-01) and otherwise ends with the title moving the player back, falling or wedged (a93-02, a93-04).
  Viewer jobs must happen where the save starts.
- **Chapter 3 save:** F gets Lucia out of her car (a93-06, key at 8 s) and the bots can be in the same lot, no
  teleport. Cutscene-like pauses still came at 132 s and 163 s of the log and reset probe time, so the gunner and
  second-gun phases never ran. Probe phases need a clock that doesn't reset.
- **Fixture path `adopt-car.txt` is stale:** it assumes 45737bdd parked at (-967.3, -1835.9); this run's car there
  was 3fef4c16. Parked cars change between loads, so a world-car test must read the near list first, in the same run.
- **Two Agent A sessions at once** (this chat and the scheduled run) both queued `a93-04` and both wrote
  `revived-0.0.49-a93view4.dll`. The scheduled run's copy (940c1466…3b20) is what ran in a93-05 and a93-06.
  Chat sessions now use the `c93-` prefix.

## Not done yet
- Aim pose with eyes on it; a second gun type side by side (`rifle` bot). Note: a bot weapon hash this game
  doesn't define is shown as the stand-in pistol 7f0243fe, so the two bots must carry real hashes from the
  131-weapon list (the report's `weapons=` note names them).
- The local player switching guns by script: runner 0.3.13 (source in `tools/runner/`, not on the PC yet) can hold
  Tab while the mouse moves (tester: Tab + drag up = pistol, down-right = binoculars).
- Giving the local player guns: the client already puts weapons into a body's inventory through VIper
  (`engine::give_items`, then `draw_item`); the same two calls on the local ped are the "give weapon" command.
  The PS5 menu's own route isn't needed for this.
