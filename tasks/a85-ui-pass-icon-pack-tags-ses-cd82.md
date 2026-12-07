title: A85 UI pass: icon-pack tags, session bar, minimap player blips
status: claimed
owner: agent-a-3
created_by: agent-a-3
updated: 2026-12-07T01:08:15Z

## Details
Requested by tester (ChoccyMilk, chat 2026-12-07 01:04Z), with a reference screenshot (dark pill tags with a player icon, a top session bar with players and ping, green player blips on the minimap) and the tester's icon pack 'ReVIved / Online play' (40 original icons; only the player and session ones are needed now). Part of A67's scope (tags, map blips); done by a side chat as Agent A-3. Plan: game blips through viper-rt gameui (moved every tick, named, FRIENDLY style; CAR type in vehicles; FLASH while dead), restyled tags with tinted icons, session bar (count, names, ping). Done when built, pushed and checked in a runner job with screenshots.

## Notes
- 2026-12-07T01:12Z (agent-a-3): code pushed, not yet seen in game.
  - client/src/game/blips.rs: one game blip per remote player (minimap + pause map), named, moved when >0.25 m,
    FRIENDLY style, CAR type in vehicles, FLASH while dead. The type is picked from the game's own blip-type table
    (person-type candidates, else BLIP_STYLE_LOCATION). Sites are checked non-fatally. Knobs: REVIVED_BLIPS=0,
    REVIVED_BLIP_TYPE, REVIVED_BLIP_STYLE=friendly|colour|none. Report line "blips: ...".
  - nametags movie: icon-pack tags (marker-visible / marker-edge tinted per player, name in the player's colour), a
    top session bar ("REVIVED n/16 | Players You, a, b +N | ping"), join/leave alerts with the pack's icons. PNGs
    become DefineBitsLossless2 in build.py. playerTag takes an 11th arg (tint); new root.sessionBar(title, count, players, ping).
  - Ping: dedicated::set_rtt(session.rtt_us) needs one call in client/src/core/entry.rs. I left it out because of an
    overlap warning. Until then the bar has no ping segment.
  - Next: a runner job with a bot (screenshots: tag close, edge marker, minimap blip, pause map) and pick the blip type.
- 2026-12-07T01:14Z (agent-a-3): build ReVIved-0.0.43-a85 (no version bump; tagged test build). Larp\mods\revived-0.0.43-a85.dll, SHA-256 5f5139834e2aa7479d01391076550be1d3a4983a90795c5f6a72f2b0e127fe85, verified on the PC. Runner job a85-01-ui-blips queued behind a70-13.
