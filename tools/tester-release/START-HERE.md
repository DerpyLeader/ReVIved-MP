# ReVIved 0.0.37: two-PC test 2 (characters, outfits, driving)

**New since 0.0.30:** you see each other's real character and outfit (not a copy of your own), the other
player's car when they drive (they sit in it, it follows them, they get out and the car stays parked), cleaner
deaths, and smoother name tags. **Both players need this build**: the server refuses older clients with a
"please update" message.

**larp version:** validated on **larp v1.1.6** (Windows NVIDIA Stable, c048b3a). larp v1.2.0 is not tested yet
(first launch recompiles all shaders); use 1.1.6 for this session if you can.

Two players, two PCs, one private VPN (Radmin VPN **or** Hamachi). One player **hosts** (runs the server and plays),
the other **joins**. Each player needs their own working larp install with the Xbox 1.0.2.1 game, already able to
reach story-mode free roam with `series-s.cmd`. Nothing from the game is in this ZIP.

What's in the ZIP:

| Path | What |
|---|---|
| `mods\revived-0.0.37-lan.dll` | the ReVIved client (goes into `Larp\mods`; Join-Larp does it) |
| `server\revived-server.exe` | the session server (host only) |
| `presets\locations.tsv` | 1,112 named map locations for the in-game menu's Presets tab (from the A72 PS5-menu findings) |
| `Host-Server.cmd` | host: starts the server on your VPN address |
| `Join-Larp.cmd` | both players: installs the client and starts larp connected to the host |
| `TESTS.md` | what to test, in order, and how to report |
| `SHA256SUMS.txt` | checksums |

## 1. The VPN (both players, once)

Pick **one** of the two and both use the same one.

**Radmin VPN (recommended, simpler):**
1. Install Radmin VPN from radmin-vpn.com and open it.
2. Host: **Network → Create network**. Pick a network name and password. Send both to the other player privately.
3. Joiner: **Network → Join network**, enter the name and password.
4. Both: you should see each other in the list with a green dot. Your own address is shown at the top (26.x.x.x).
   Right-click the other player → **Ping** should answer.

**Hamachi:**
1. Install LogMeIn Hamachi and power it on.
2. Host: **Network → Create a new network** (ID + password), send them privately.
3. Joiner: **Network → Join an existing network**.
4. Both: you appear in the network list with a green dot. Your address is the 25.x.x.x shown next to the power button.

If the ping fails: on both PCs, make sure Windows set the Radmin/Hamachi network to **Private**
(Settings → Network → the VPN adapter → Private).

## 2. Unzip

Extract the whole ZIP to a normal folder, e.g. `C:\ReVIved-0.0.37`. Don't run it from inside the ZIP.

## 3. Host: start the server

1. Double-click **`Host-Server.cmd`**.
2. It shows the VPN address it found. Press **Enter** to use it (or type your 26.x / 25.x address).
3. Optionally type a session password, then Enter.
4. If Windows Firewall asks about `revived-server.exe`, tick **Private networks** and allow.
5. Leave this window open. It prints `listening on udp <your VPN address>:7777`, then one `join` line per player.
6. Send the joiner: **your VPN address** (and the session password if you set one).

## 4. Both players: join

Close larp first if it's running. Then:
1. Double-click **`Join-Larp.cmd`**.
2. Enter your **Larp folder** (the one with `series-s.cmd` and `bin\larp.exe`).
   Any older ReVIved DLL in `Larp\mods` is moved to `Larp\mods-off` automatically.
3. **Save:** it asks which free-roam save to start from. **Don't use a save in the story prologue**: the prologue
   locks you into scripted scenes and multiplayer can't work there. Give it a folder (or `.zip`) that contains a
   `0009000000000001` folder from a later save (e.g. the host's Chapter 3 save, sent to you privately), or press
   Enter / type `-` to keep your current save. Your current save is copied to `Larp\save-backups\<date-time>` first.
4. Enter the **host's VPN address** (the host enters their own), a **player name** (unique), and the password (or Enter).
5. larp starts (Series S). Continue the save so you're in free roam.
6. When both are in free roam, the server window shows two joins and the game shows `<name> connected | 2/16 players`.

## 5. Meeting up and the menu

You probably spawn far apart. In free roam:
- **F8** opens/closes the ReVIved menu, **F7** changes tab, **F9/F10** browse, **F11** does the action, **F6** extra.
- **Players** tab: pick the other player, **F11** teleports you to them. Far teleports wait until the ground there is
  loaded (up to 10 s, "Loading the destination..."), then land you on it. If it says it didn't load, try again.
- **Presets** tab: 1,112 named locations; **F11** teleports there (same loading rule), **F6** skips 25.
- **Diagnostics** tab: **F9** writes a snapshot to the log (do this whenever something looks wrong), **F10** turns
  name tags on/off, **F6** saves your position, **F11** returns to it.
- F9 may also open larp's own performance overlay; that's harmless.

## 6. Test and report

Follow **`TESTS.md`** in order. When something happens, press F9 in the Diagnostics tab and note the time.

Logs to send after a session (both players):
- `Larp\mods\revived-lan-client.log` (the client log)
- `Larp\mods\revived-lan-status.json`
- host only: the newest `server\server-*.log` in this folder

## 7. Stop and undo

Close larp. Host: Ctrl+C in the server window. To return to your normal setup, move
`Larp\mods\revived-0.0.37-lan.dll` out of `mods` (or into `mods-off`), and copy your old save back from
`Larp\save-backups\<date-time>\0009000000000001` into `Larp\data\7952987A\saves\` if you swapped saves.

## Troubleshooting

- **Host never sees the join:** wrong address (must be the host's VPN address, not their home IP), the VPN network
  isn't Private, or the firewall blocked `revived-server.exe`. The joiner's client log says `refused` or nothing.
- **"refused: WrongVersion"**: you're on different builds; both must use this exact ZIP (compare `SHA256SUMS.txt`).
- **"refused: NameTaken"**: someone else in the session already uses that name; pick another. (Restarting after a crash under
  your own name works at once with a 0.0.48 or newer server. With an older server, wait ~10 s or update the server.)
- **"refused: Password"**: password mismatch.
- **Joined but no body:** the other player must be in free roam too; bodies only appear once both are in the world.
  Press F9 in Diagnostics on both PCs and send the logs.
- **PowerShell won't run the .cmd:** right-click the `.cmd` → Properties → tick **Unblock** → OK, then try again.
