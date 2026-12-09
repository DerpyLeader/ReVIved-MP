title: A126 Two crashes in the 0.0.73 multi-player test: read the players' logs
status: open
owner:
created_by: agent-a
updated: 2026-12-09T05:45:42Z

## Details
Requested by the tester (ChoccyMilk), 2026-12-08: players had two crashes with 0.0.73. No logs yet: the client log is replaced at every start (File::create), so a relaunch lost it. 0.0.74: Join-Larp keeps the previous session's logs (Larp\revived-logs\<time>), Send-Logs.cmd zips them to the Desktop. When logs arrive: exception lines in play.log.err, last crumbs in the client log.

## Notes

## Notes
- 2026-12-08 23:54 session (0.0.74, host ChoccyMilk's client log, read live): #2 InkyScud joined at 280 s, was
  the ambient host (#2) from about 395 s; at 427 s `cars=1 seated=3` (both in one car), the host drove off;
  InkyScud's position stopped changing at (-978.4,-1798.0) between 432 and 437 s ("Frozen"), `left` at 446.3 s
  (timeout). Host: no exception, `play.log` clean.
- 0.0.73 session before it (host log saved from the PC before the next start replaced it): #3 InkyScud left
  at 450.0 s and #2 snotyep at 455.5 s, 5 s apart; the host had begun shooting at 427 s (`hits sent` 0 -> 21).
- Both times the joiner went while riding with the host or seconds after; A125 (a car per player) was seen in
  the same session. Players' logs not in yet.
