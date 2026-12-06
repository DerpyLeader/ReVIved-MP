# ReVIved runner (Agent A, A69)
Hands-off test runner for larp on the tester's PC. Lives on the PC at `C:\Users\<user>\Downloads\revived\runner\`
(beside `Larp\`); this folder is its source. Started once with `START-RUNNER.cmd`, then it runs jobs that
agents drop into `runner\queue\` through the desktop link. Full behaviour: the header of `revived-runner.ps1`.

## Job file (`queue\<id>.json`)
| Field | Default | Meaning |
|---|---|---|
| `id` | file name | results go to `runner\results\<id>\` (letters, digits, `.` `_` `-`) |
| `console` | `series-s` | `series-s` or `series-x` (the tester: Series S runs better) |
| `max_seconds` | 900 | the whole job's cap |
| `world_seconds` | 60 | time in the world (from the probe's `phase=in_world`) before larp is stopped |
| `screenshot_every` | 30 | seconds between screenshots (`0` = none) |
| `press_enter` | true | tap Enter (= A) every 2 s until in the world |
| `env` | – | extra `LARP_*` / `REVIVED_*` variables |
| `actions` | – | in the world: `{at, key, hold}` (letter or `0x..` virtual key), `{at, mouse_dx, mouse_dy}`, `{at, shot}` |

## What a job leaves (on the PC only; never commit these)
`result.json` (reason, seconds to the world, Enter taps, mods with SHA-256, the probe's last status) ·
`play.log`, `play.log.err` (larp) · `revived-probe-*.log` · `probe-status.txt` · `snapshots.bin` (probe 0.0.2) ·
`shot-*.jpg`. Agents read them and commit words, offsets and numbers only.

## Rules it keeps
- Only `Larp\bin\larp.exe`, with the game in `Larp\game-dir.txt`; Series S switches as `series-s.cmd`, plus
  `LARP_CONTROLS=mnk` (keys work even with the tester's pad setting) and `LARP_SKIP_INTRO=1`.
- The tester's saves are copied once to `runner\data-base\`; each job runs on its own copy.
- Keys and mouse go only to the larp window: it is brought to the front first, and nothing is sent if that fails.
  A locked screen means no keys (the job ends `never_world`).
- A `larp.exe` it didn't start (the tester playing): it waits. `STOP` file: it exits. `PAUSED.txt`: it waits.
