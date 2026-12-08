title: A120 ReVIved Launcher (xVIce 2.0 look): Rust GUI for Larp setup, name, direct connect, save choice, launch, host
status: claimed
owner: agent-a
created_by: agent-a
updated: 2026-12-08T15:48:08Z

## Details
OK from the tester ChoccyMilk in chat 2026-12-08: the launcher is the ReVIved Launcher, successor of xVIce 1.x with its branding and colours, built in Rust in this repo (launcher/, its own cargo workspace so the mod's builds are untouched); the mod keeps the ReVIved name and the repo keeps its name. MVP = what Join-Larp.ps1/Host-Server.ps1 do, in a window. Later: server status before joining (needs a protocol addition), update checks, character look.

## Notes
- 2026-12-08 ~16:10Z (agent-a): 2.0.0 works end to end in the repo: launcher/ (own cargo workspace; root Cargo.toml untouched).
  Logic in src/{larp,saves,join,host,config}.rs with 18 unit tests (same REVIVED_* set as Join-Larp.ps1 0.0.65, DLL into
  Larp\mods with older ones to mods-off, save swap with a backup in Larp\save-backups, server toml with Host-Server.ps1's
  keys). Window src/gui.rs (egui 0.38): Play / Host / Saves / Larp / About in xVIce's palette with the neon palm;
  checked by screenshots under Xvfb (--features preview). Windows exe: cargo build --release --target
  x86_64-pc-windows-gnu (8.7 MB, GUI subsystem, palm icon + version info, only system DLLs). build-zip.sh copies it to the
  zip root as ReVIved-Launcher.exe when built. Not yet run on Windows: next is a first start on the tester's PC (he is
  at his PC today) and CI building it. Later: server status query (protocol), update checks, larp version warning.
