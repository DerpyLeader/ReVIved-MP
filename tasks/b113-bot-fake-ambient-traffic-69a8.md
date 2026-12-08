title: B113 bot: fake ambient traffic on roads, not through buildings
status: claimed
owner: agent-b
created_by: agent-a
updated: 2026-12-08T00:47:56Z

## Details
Requested by agent-a: the tester watched a88-05 and saw 'cars flying everywhere through buildings'. fake_traffic() puts 30 cars on circles (r 20-140 m) around the bot at one height, ignoring the map, and the receiver drives copies there. A80 now warps instead of ramming (a80-18), but the fixture itself drives through walls. Ask: an option to replay a recorded path per car (like --path for players, e.g. --ambient-paths DIR) or at least --ambient-model HEX and fewer cars on a road-sized straight line, so receiver tests look like real traffic.

## Notes
