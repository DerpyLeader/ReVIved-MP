# Notices

The **ReVIved Launcher** is free software under the GNU General Public License, version 3 or (at your option) any
later version, like the rest of ReVIved (root `Cargo.toml`).

It is the successor of **xVIce 1.x**, the launcher of the team-workspace GTA VI project (`gta6-victory/launcher-xvice/`,
GPL-3.0-or-later), and takes its look from it:
- the neon palm logo (`assets/palm.png`, `assets/palm.svg`, `assets/revived.ico`), drawn for xVIce;
- the colours, which xVIce took from the **Impurem** theme;
- the window layout (left rail with the logo and pages, page title, sections of cards and rows, the LAUNCH bar),
  which xVIce based on the desktop launcher of **Kelvaroq** by Stellarr Studio (GPL-3.0-or-later).

No code is taken from xVIce or Kelvaroq: the launcher is written in Rust with egui/eframe (MIT or Apache-2.0).
The save-title rule (UTF-16 title at byte 40 of an `ASAV` "Save Game Data" blob) is xVIce's `src/Saves.cs`,
re-implemented in `src/saves.rs`.

ReVIved and its launcher are an unofficial fan project, not affiliated with or endorsed by Rockstar Games,
Take-Two Interactive, Microsoft or Xbox; their names are their owners' trademarks. No game files are included.
Provided without warranty. Full notices: [LEGAL.md](../LEGAL.md).
