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

## Two real games on one PC (runner 0.4.x, chat session, 2026-12-07)
The tester's bar for "verified": another *player's game* must be shown to draw it. Bots sending scripted data don't
meet it, so the runner can now start a second game.

**How (`second` in a job, tools/runner/README.md):** game 2 starts when game 1 is in the world, on its own copy of
the saves, own logs and player name, same local server. Both windows are tiled side by side; every screenshot is
taken of both (`…​.jpg` and `…-p2.jpg`). Actions take `"to": "second"`. New actions: a key held while the mouse
moves (weapon wheel), and `aim` (right button held, left clicks). The action clock starts `settle` s (45) after
game 2 is in the world.

**What the first two runs showed (c93-02, c93-03; DLL revived-0.0.49-c931, 285bee76…ae37):**
| Point | Result |
|---|---|
| Two larp instances at once | Works: second game in the world 108-114 s after start; game 1 drops to 13-20 fps, game 2 5-17 fps |
| Both in one session | Yes: each client reported 2 bodies (the other player and the idle bot); the viewer issued 27 move tasks for the sender's body while she walked |
| Paired screenshots | Work, but only 683x410 per window (the screen reports 1366 px wide to the runner even DPI-aware) |
| Game 2 leaving the car | **No.** F sent to game 2 was logged as sent, but it stayed in the parked-car cinematic the whole run (and looked frozen at 5 fps), so its screenshots never show the sender |
| Sender's weapon wheel and aim | **No effect.** `local_weapon` stayed 0 on game 1 through Tab + drag up, aim + 2 clicks and Tab + drag down-right (in c93-01, single game, full-size window, the same Tab drags did change the held item) |
| Time of day | Game 1 was at night and game 2 at dusk in the same session: the clock is not synced (seen with two games) |
| c93-02 only | The script ran while game 2 still showed the load-in flyover, and one screenshot of game 2 stalled the runner for 24 s; 0.4.1 waits 45 s first |

So the two-game runs have **not verified any gameplay sync yet**. They proved the setup and found two things
to fix before they can: game 2 has to get out of its car (try the key with a longer hold after a mouse move, or
start game 2 from a save that is on foot), and the sender's wheel/aim inputs have to land in the tiled window
(drag distance scales with window size; try the full-size window for the sender and tile only the viewer).

**Other results from this session**
- c93-01 (viewer, single game): `engine::give_items` put 13a8dc79, 1cdd313e and 7f0243fe into the local player's
  inventory at once (`give=true`, found after 0.0 s), but `draw_item` returned false each time, so giving works and
  drawing by command does not yet. Tab + drag did change `local_weapon` (0x1df1f5308, then unarmed a2719263).
- Weapon names in this build (from the item table): 7f0243fe Pistol, a13bcf8e Assault Rifle, e33bf980 Shotgun,
  9b1c613c and a120af7b Binoculars. Bot jobs should use these.
- Tester's tips: boat save, W frees Jason from the railing; Chapter 3, F leaves the car; stealing a parked car
  needs the slim-jim drag (mouse down for about 10 s).

### First two-game verified results: c93-06 (runner 0.4.4, 2026-12-07 19:33Z)
What made it work: no tiling (the PC's desktop is 1366x768 and larp's window is bigger than it; `PrintWindow`
captures both games at full size), F for game 2 held 0.9 s after a mouse move, key sends retried, each game's
F timed from its own arrival in the world. Game 2 kept its gameplay camera; the watch step kept it near the sender.

Screenshot pairs (game 1 = "choccy", real inputs; game 2 = "viewer", a second real game):
| Thing | Game 1 shows | Game 2 shows | Two-game verdict |
|---|---|---|---|
| Name tag and distance | "viewer 4 m" over the other player | "choccy 4 m" / "5 m" over the other player | **verified, both ways** |
| Body on foot, model and outfit | (she is Lucia, yellow top, blue shorts) | Lucia in the same clothes, at the same car door | **verified** |
| Position | standing at a convertible's driver door | standing at a convertible's driver door, 4 m | **verified** (same place relative to the car) |
| Walking | walked 1.5 s | body mid-stride, 144 move tasks over the run | **verified** |
| Other player seated in a car | viewer visible in the driver's seat of a convertible | (viewer is in her own car) | **verified** (driver seated) |
| Car made for a player in a vehicle | `cars_made=1`, `cars_adopted=1` | `cars_made=2`, `cars_adopted=1` | made and seated; see the two problems below |
| **Car colour** | viewer's car drawn **silver** | her real car is **red**; choccy's car drawn **cream** | **not synced** (A86) |
| **Time of day** | night | dusk | **not synced** |
| **Both players spawn in the same car spot** | | a second convertible beside or inside the local one | duplicate car when two players load the same save (same root as A95) |
| Weapon, aim, shots | `local_weapon=0`, `shots_sent=0`: the Tab-wheel never equipped anything in this run | nothing to show | **not tested** (sender input failed) |
| Driving | F at the car didn't put choccy in her seat (she stood by the other player's car) | | **not tested** |

Cost: both games ran at about 16 fps on the tester's PC during the run.

Still to do in two-game mode: get a weapon into the sender's hands reliably (the wheel drag worked in c93-01 and
c93-05 but not c93-06; try a longer hold and a second attempt, or the game's own weapon key if there is one),
then aim, shots, damage and death; driving (enter own car before the other player's body stands at it);
world car with the slim-jim drag; A95 and paint once fixed.
