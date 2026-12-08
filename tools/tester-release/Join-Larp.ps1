$ErrorActionPreference = 'Stop'
$larp = (Read-Host 'Path to your Larp folder').Trim().Trim('"')
$launch = Join-Path $larp 'series-s.cmd'
$mods = Join-Path $larp 'mods'
$source = Get-ChildItem -LiteralPath (Join-Path $PSScriptRoot 'mods') -Filter 'revived-*.dll' | Select-Object -First 1 -ExpandProperty FullName
if (!$source) { throw 'Extract the whole tester ZIP before starting.' }
$presets = Join-Path $PSScriptRoot 'presets\locations.tsv'
$destination = Join-Path $mods (Split-Path -Leaf $source)
if (!(Test-Path -LiteralPath $launch -PathType Leaf) -or !(Test-Path -LiteralPath (Join-Path $larp 'bin\larp.exe') -PathType Leaf)) {
    throw 'Select the Larp folder that contains series-s.cmd and bin\larp.exe.'
}
if (Get-Process larp -ErrorAction SilentlyContinue) { throw 'Close larp before starting the tester client.' }
if (!(Test-Path -LiteralPath $source)) { throw 'Extract the whole tester ZIP before starting.' }
if (!(Test-Path -LiteralPath $mods)) { New-Item -ItemType Directory -Path $mods | Out-Null }
# Other ReVIved client DLLs are moved (never deleted) to Larp\mods-off so only this build loads.
$off = Join-Path $larp 'mods-off'
foreach ($old in @(Get-ChildItem -LiteralPath $mods -File -Filter '*.dll' | Where-Object {
    $_.Name -match '^revived(?:\.|-)' -and $_.Name -notlike 'revived-probe-*' -and $_.FullName -ne $destination
})) {
    if (!(Test-Path -LiteralPath $off)) { New-Item -ItemType Directory -Path $off | Out-Null }
    Move-Item -LiteralPath $old.FullName -Destination (Join-Path $off $old.Name) -Force
    Write-Host "Moved $($old.Name) to mods-off"
}
if (!(Test-Path -LiteralPath $destination)) { Copy-Item -LiteralPath $source -Destination $destination }
if ((Get-FileHash -LiteralPath $source).Hash -ne (Get-FileHash -LiteralPath $destination).Hash) {
    throw 'The existing tester DLL differs from this ZIP. Move it aside and run this again.'
}
# Optional: start from a free-roam save (the story prologue locks the player into scripted scenes).
# larp's launch.ps1 always uses Larp\data, so the chosen save is copied into Larp\data\7952987A\saves;
# the current one is copied to Larp\save-backups\<time> first (nothing is deleted).
$suggest = Get-ChildItem -LiteralPath (Join-Path $env:USERPROFILE 'Downloads\revived\saves') -Directory -ErrorAction SilentlyContinue |
    Where-Object { Test-Path -LiteralPath (Join-Path $_.FullName '0009000000000001') } | Select-Object -First 1 -ExpandProperty FullName
$prompt = 'Free-roam save to use: folder or .zip holding 0009000000000001 (Enter = keep your current save)'
if ($suggest) { $prompt = "Free-roam save to use (Enter = $suggest, '-' = keep your current save)" }
$saveIn = (Read-Host $prompt).Trim().Trim('"')
if (!$saveIn -and $suggest) { $saveIn = $suggest }
if ($saveIn -and $saveIn -ne '-') {
    $saves = Join-Path $larp 'data\7952987A\saves'
    $tmp = $null
    if ($saveIn -match '\.zip$') {
        if (!(Test-Path -LiteralPath $saveIn -PathType Leaf)) { throw "No such file: $saveIn" }
        $tmp = Join-Path $env:TEMP ("revived-save-" + [Guid]::NewGuid().ToString('N'))
        Add-Type -AssemblyName System.IO.Compression.FileSystem
        [IO.Compression.ZipFile]::ExtractToDirectory($saveIn, $tmp)
        $saveIn = $tmp
    }
    $src = if ((Split-Path -Leaf $saveIn) -eq '0009000000000001') { $saveIn } else { Join-Path $saveIn '0009000000000001' }
    if (!(Test-Path -LiteralPath $src -PathType Container)) {
        # e.g. a ZIP of "vice city cpt3\0009000000000001": look up to two folders down.
        $found = Get-ChildItem -LiteralPath $saveIn -Directory -Recurse -Depth 2 -Filter '0009000000000001' -ErrorAction SilentlyContinue | Select-Object -First 1
        if ($found) { $src = $found.FullName }
    }
    if (!(Test-Path -LiteralPath $src -PathType Container)) { throw "That save has no 0009000000000001 folder: $saveIn" }
    $current = Join-Path $saves '0009000000000001'
    if (Test-Path -LiteralPath $current) {
        $backup = Join-Path $larp ("save-backups\{0:yyyyMMdd-HHmmss}" -f (Get-Date))
        New-Item -ItemType Directory -Force $backup | Out-Null
        Copy-Item -LiteralPath $current -Destination $backup -Recurse -Force
        Write-Host "Your current save was copied to $backup"
        Remove-Item -LiteralPath $current -Recurse -Force
    }
    New-Item -ItemType Directory -Force $saves | Out-Null
    Copy-Item -LiteralPath $src -Destination $saves -Recurse -Force
    if ($tmp) { Remove-Item -LiteralPath $tmp -Recurse -Force -ErrorAction SilentlyContinue }
    Write-Host "Using the save from $src"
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
# World sync: on here always; it only does anything when the host's server has it switched on.
$env:REVIVED_AMBIENT = '1'
$env:REVIVED_AMBIENT_PEDS = '1'
if (Test-Path -LiteralPath $presets) { $env:REVIVED_PRESETS = $presets }
$env:REVIVED_LOG = Join-Path $mods 'revived-lan-client.log'
$env:REVIVED_CLIENT_STATUS = Join-Path $mods 'revived-lan-status.json'
Write-Host "Starting larp (Series S) as $player -> ${hostAddress}:7777. Client log: $env:REVIVED_LOG"
try { & $launch } finally { Remove-Item Env:REVIVED_PASSWORD -ErrorAction SilentlyContinue }
