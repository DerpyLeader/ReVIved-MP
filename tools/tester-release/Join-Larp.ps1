$ErrorActionPreference = 'Stop'
$larp = (Read-Host 'Path to your Larp folder').Trim().Trim('"')
$launch = Join-Path $larp 'series-s.cmd'
$mods = Join-Path $larp 'mods'
$source = Join-Path $PSScriptRoot 'mods\revived-0.0.21-a2-test.dll'
$destination = Join-Path $mods (Split-Path -Leaf $source)
if (!(Test-Path -LiteralPath $launch -PathType Leaf) -or !(Test-Path -LiteralPath (Join-Path $larp 'bin\larp.exe') -PathType Leaf)) {
    throw 'Select the Larp folder that contains series-s.cmd and bin\larp.exe.'
}
if (Get-Process larp -ErrorAction SilentlyContinue) { throw 'Close larp before starting the tester client.' }
if (!(Test-Path -LiteralPath $source)) { throw 'Extract the whole tester ZIP before starting.' }
if (!(Test-Path -LiteralPath $mods)) { New-Item -ItemType Directory -Path $mods | Out-Null }
if (Get-ChildItem -LiteralPath $mods -File -Filter '*.dll' | Where-Object {
    $_.Name -match '^revived(?:\.|-)' -and $_.Name -notlike 'revived-probe-*' -and $_.FullName -ne $destination
}) { throw 'Move the other ReVIved client DLL out of the mods folder, then run this again.' }
if (!(Test-Path -LiteralPath $destination)) { Copy-Item -LiteralPath $source -Destination $destination }
if ((Get-FileHash -LiteralPath $source).Hash -ne (Get-FileHash -LiteralPath $destination).Hash) {
    throw 'The existing tester DLL differs from this ZIP. Move it aside and run this again.'
}
$hostAddress = (Read-Host 'Host VPN IPv4 (ask the host)').Trim()
$parsed = $null
if (![Net.IPAddress]::TryParse($hostAddress, [ref]$parsed) -or $parsed.AddressFamily -ne [Net.Sockets.AddressFamily]::InterNetwork -or $parsed.ToString() -ne $hostAddress -or $hostAddress -eq '0.0.0.0') { throw 'Enter the host VPN IPv4, without a port.' }
$player = (Read-Host 'Your player name').Trim()
if (!$player -or [Text.Encoding]::UTF8.GetByteCount($player) -gt 24 -or $player -match '[\p{Cc}]') { throw 'Player name must be 1 to 24 UTF-8 bytes.' }
$secret = Read-Host 'ReVIved server password (Enter when none)' -AsSecureString
$env:REVIVED_PASSWORD = [Net.NetworkCredential]::new('', $secret).Password
$env:REVIVED_SERVER = "${hostAddress}:7777"
$env:REVIVED_NAME = $player
$env:REVIVED_ENABLED = '1'
$env:REVIVED_PUPPETS = '1'
$env:REVIVED_DEDICATED = '1'
$env:REVIVED_OVERLAY = '0'
$env:REVIVED_GAME_THREAD = '0'
$env:REVIVED_LOG = Join-Path $mods 'revived-lan-client.log'
$env:REVIVED_CLIENT_STATUS = Join-Path $mods 'revived-lan-status.json'
try { & $launch } finally { Remove-Item Env:REVIVED_PASSWORD -ErrorAction SilentlyContinue }
