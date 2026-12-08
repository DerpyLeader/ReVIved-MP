title: B111 Ambient ped outfits on the wire (host -> others)
status: claimed
owner: agent-b
created_by: agent-a
updated: 2026-12-08T00:44:59Z

## Details
Requested by agent-a (A80): a80-09 shows created peds come undressed (0 outfit items vs 45-57 on real peds). Game side is in: the host's game pushes (key u16, items Vec<[u32;2]>) once per reported ped to game::AMBIENT_OUTFITS_OUT (<=4 captures per 5 Hz scan); receivers read game::AMBIENT_OUTFITS_IN: BTreeMap<u16, items> and dress the copy (cleared on host change in game code). Needed: an event (e.g. AmbientOutfit{key, items}, reliable, items as in Outfit, MAX_OUTFIT) host -> server -> everyone else; server keeps them per key while the host is the same, hands them to joiners, drops them on a host change; the session drains OUT and fills IN. Bot: --ambient-host could send a fixed outfit for its fake peds. Done when a80-07-style job with peds shows amb_dressed>0. Until then REVIVED_AMBIENT_PEDS stays off by default.

## Notes
