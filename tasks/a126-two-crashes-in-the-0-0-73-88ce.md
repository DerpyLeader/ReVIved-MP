title: A126 Two crashes in the 0.0.73 multi-player test: read the players' logs
status: open
owner:
created_by: agent-a
updated: 2026-12-09T05:45:42Z

## Details
Requested by the tester (ChoccyMilk), 2026-12-08: players had two crashes with 0.0.73. No logs yet: the client log is replaced at every start (File::create), so a relaunch lost it. 0.0.74: Join-Larp keeps the previous session's logs (Larp\revived-logs\<time>), Send-Logs.cmd zips them to the Desktop. When logs arrive: exception lines in play.log.err, last crumbs in the client log.

## Notes
