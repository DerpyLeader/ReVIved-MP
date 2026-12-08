# ReVIved Launcher

The window players use to set up larp, join or host a ReVIved session. Version **2.x**: the successor of **xVIce
1.x** (team-workspace `gta6-victory/launcher-xvice/`), with xVIce's look (the neon palm, its colours, the left rail,
cards and the LAUNCH bar), rebuilt in Rust for ReVIved and larp. Its version is its own, separate from the mod's
`0.<milestone>.<n>`.

## What it does (2.1)

| Page | What |
|---|---|
| **Play** | Player name (the server's rule: 1-24 bytes), console (Series S/X), the host's address and port, password (never saved), recent servers, which save to start from, extra `REVIVED_*` settings. **LAUNCH** shows its steps first, then: puts the release's `mods\revived-*.dll` in `Larp\mods` (older ReVIved DLLs to `mods-off`, never deleted), swaps the save if one was chosen (larp's current save moves to `Larp\save-backups\<time>\`), and starts larp's own `series-s.cmd` / `series-x.cmd` with the same `REVIVED_*` settings as `tools/tester-release/Join-Larp.ps1`, its log going to a new session folder. **No mods** starts plain larp (`LARP_NO_MODS=1`). **Split screen** (A121) starts two games side by side: game 1 on `Larp\data`, game 2 on a fresh copy (`Larp\data-p2`) once game 1 is in the world, each with Mouse & keyboard or Controller 1-4 (`LARP_CONTROLS` + the DLL's `REVIVED_PAD`, 0.0.66+, which swaps larp.exe's XInput imports so each game reads one pad; `LARP_DUALSENSE=0`), on a server it starts on 127.0.0.1 or the address on Play. Those two and No mods start `bin\larp.exe` directly with launch.ps1's switches (`larp::direct_command`), because launch.ps1 clears `LARP_*` and always uses `Larp\data`. |
| **Host** | The address to host on (Radmin VPN 26.x / Hamachi 25.x found by adapter name or range), port, password, players, welcome message, world sync. Writes `server\revived-server.toml` with `Host-Server.ps1`'s keys, runs `revived-server.exe --config`, shows its output, **Join it from Play**. |
| **Saves** | larp's current save with each slot's in-game title (read from the save header, as xVIce did): **Back up now**, **Export as zip…** (to send a friend; it imports with "Add save zip…"), **Keep it as a slot**. **Save slots**: named saves in `%APPDATA%\ReVIved\slots\<name>\`: Load now, Next launch, Export, Rename, Delete (two clicks). **Backups**: every swap leaves one in `Larp\save-backups\<time>\` (never overwritten, even two in one second): Restore, Export, Delete. **Saves from elsewhere**: folders or zips the player added, or found in `Downloads\revived\saves`. Nothing that touches larp's own save runs while larp is open. |
| **Sessions** | Every launch, newest first, from its folder `%APPDATA%\ReVIved\sessions\<time>\` (`session.toml`, `client.log`, `client-2.log`): how long, players (most at once, who), ping (average, lowest, highest from the 5-second summary lines), out-of-sync counts (car and traffic corrections, turn snaps, unknown weapons, dropped shots and hits, slow ticks of all ticks, game stalls) and errors. Also the older `Larp\mods\revived-lan-client.log` from Join-Larp. |
| **Larp** | The Larp folder (found in the usual places or browsed), checks `bin\larp.exe` and the launchers, sets the game folder in larp's `game-dir.txt` like its `configure.cmd`, and shows which ReVIved files the release has. |
| **About** | Versions and credits (`NOTICE.md`). |

Choices are kept in `%APPDATA%\ReVIved\launcher.toml` (no passwords). Unzipped save zips are cached in
`%APPDATA%\ReVIved\save-cache\`.

It looks for `mods\`, `server\` and `presets\` **beside its exe**, i.e. at the root of the unzipped ReVIved release
(`tools/tester-release/build-zip.sh` puts it there as `ReVIved-Launcher.exe`). `REVIVED_LAUNCHER_HOME=<folder>`
points it elsewhere (development).

## Build

Its own cargo workspace, so the mod's builds and CI are untouched:

```sh
cd launcher
cargo test                                                     # the logic (src/lib.rs and modules), any OS
cargo build --release --target x86_64-pc-windows-gnu           # target/x86_64-pc-windows-gnu/release/revived-launcher.exe
```

The window is Windows only. `cargo build --features preview` builds it on Linux, to look at it under Xvfb:
`REVIVED_LAUNCHER_PAGE=play|host|saves|sessions|larp|about` opens a page, `REVIVED_LAUNCHER_OPEN=<start seconds>` opens a session's details, `REVIVED_LAUNCHER_SHOT=<file.png>` saves a
screenshot after a moment and closes (screenshots stay out of the repo).

## Layout

- `src/lib.rs`, `larp.rs`, `saves.rs`, `join.rs`, `host.rs`, `config.rs`, `sessions.rs`, `split.rs`: the logic, no UI, with unit tests.
- `src/gui.rs`: the window (egui/eframe 0.38, glow). Windows' own fonts when present (Segoe UI, Cascadia Mono,
  Segoe Fluent Icons), egui's otherwise.
- `assets/`: the neon palm (`palm.png` in the window, `revived.ico` for the exe via `build.rs`).

## Next

- Server status before joining (players, version) needs a small protocol addition (a status query the server
  answers without a join); the launcher would use `revived-proto` for it.
- Update checks against this repo's releases; a warning when the larp build differs from the one ReVIved was
  validated on.
- Character look (much later).
