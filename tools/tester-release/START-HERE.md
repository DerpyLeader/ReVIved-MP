# ReVIved 0.0.21 private LAN test

Both players need their own working Xbox 1.0.2.1 game installation and larp for Windows. Validation used larp v1.1.6 Windows NVIDIA Stable, commit c048b3a, launched with Series S. This ZIP includes the ReVIved DLL, the server and launch instructions. The game, loader, VPN, saves and extracted preset data are supplied separately by each tester.

## Host

1. In Radmin VPN choose **Create network** and set a private network name and password. Send the tester the network details and your VPN IPv4 privately. In Hamachi, use the equivalent private network and its host IPv4. Both PCs must use the same VPN network.
2. Extract the ZIP. Open the server folder in PowerShell. Copy `revived-server.example.toml` to `revived-server.toml`. Set `bind` to your own VPN IPv4, keep `port = 7777`, and optionally set a separate `password` for the ReVIved session.
3. Start the server with `.\revived-server.exe --config .\revived-server.toml` and leave the window open. Check that it reports your VPN IPv4 and port 7777. The Windows Firewall inbound rule, if needed, should allow UDP 7777 for this executable on the VPN adapter, scoped to the tester's VPN IP. Router port forwarding is unnecessary.
4. Follow the player instructions below on the host PC too, using your own VPN IPv4.

## Guest and host player

1. Join the private VPN network and check that the host appears. Configure your own larp install and confirm that `series-s.cmd` reaches story-mode free roam.
2. Close larp. If you already use ReVIved, move its old client DLL out of `Larp\mods` first. Leave the rest of your setup in place.
3. Run `Join-Larp.cmd` from the extracted folder. Enter your larp folder, the host's VPN IPv4, a unique player name and the ReVIved server password if set. The launcher copies the client to `Larp\mods`, verifies the copy and starts Series S. If PowerShell execution policy prevents the launcher, use the manual instructions below.
4. Load a free-roam save near the same location as the other player. The server should print two joins and the game should show a connection count. In free roam, **F8** opens the ReVIved menu and **F7** changes tabs. Walking, player names, join alerts and nearby teleport are the initial tests.

## Manual launch and diagnosis

Copy the DLL from the package's `mods` folder into your `Larp\mods` directory. From a PowerShell window, set the following variables and run your own larp launcher from that same window.

```powershell
$env:REVIVED_SERVER = 'HOST_VPN_IPV4:7777'
$env:REVIVED_NAME = 'YourUniqueName'
$env:REVIVED_PASSWORD = ''
$env:REVIVED_ENABLED = '1'
$env:REVIVED_PUPPETS = '1'
$env:REVIVED_DEDICATED = '1'
$env:REVIVED_OVERLAY = '0'
$env:REVIVED_GAME_THREAD = '0'
& 'C:\Path\To\Larp\series-s.cmd'
```

With the supplied launcher, the client log is `Larp\mods\revived-lan-client.log`. A manual launch writes `revived.log` beside the DLL by default. If the host never sees the guest join, verify the VPN IPv4, the host's bind address, and the UDP firewall rule. A missing remote body after a successful join is a separate gameplay issue. Compare in-world state, model spawn lines and positions on both PCs.

The menu's preset browser needs a local tab-separated `name, x, y, z` list set via `REVIVED_PRESETS`. Cross-map teleport, combat, vehicles, and synced respawn are still under development. F9 can also open larp's performance overlay. Stop hosting with Ctrl+C, and move the tester DLL out of `mods` to return to your normal setup.

[Radmin VPN setup](https://www.radmin-vpn.com/help/index.html)
