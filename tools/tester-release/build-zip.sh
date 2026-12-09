#!/usr/bin/env bash
# Builds ReVIved-<version>-Multiplayer-Windows.zip from tools/tester-release and the release build.
# Usage: tools/tester-release/build-zip.sh [out-dir]   (run from the repo root, after
#   cargo build --release --target x86_64-pc-windows-gnu -p revived -p revived-server)
set -euo pipefail
ver=$(grep -m1 '^version' Cargo.toml | cut -d'"' -f2)
out=${1:-target/tester}
rel=target/x86_64-pc-windows-gnu/release
dir="$out/ReVIved-$ver"
rm -rf "$dir" && mkdir -p "$dir/mods" "$dir/server" "$dir/presets"
cp "$rel/revived.dll" "$dir/mods/revived-$ver-lan.dll"
cp "$rel/revived-server.exe" "$dir/server/"
cp tools/tester-release/locations.tsv "$dir/presets/"
for f in Host-Server.cmd Host-Server.ps1 Join-Larp.cmd Join-Larp.ps1 Send-Logs.cmd Send-Logs.ps1 START-HERE.md TESTS.md; do
  sed "s/0\.0\.55/$ver/g" "tools/tester-release/$f" > "$dir/$f"
done
# The ReVIved Launcher (A120), when built: cargo build --release --target x86_64-pc-windows-gnu --manifest-path launcher/Cargo.toml
launcher=launcher/target/x86_64-pc-windows-gnu/release/revived-launcher.exe
if [ -f "$launcher" ]; then cp "$launcher" "$dir/ReVIved-Launcher.exe"; else echo "note: no launcher build, zip without it" >&2; fi
(cd "$dir" && sha256sum mods/*.dll server/*.exe presets/* *.cmd *.ps1 *.md $(ls *.exe 2>/dev/null) > SHA256SUMS.txt)
(cd "$out" && rm -f "ReVIved-$ver-Multiplayer-Windows.zip" && zip -qr "ReVIved-$ver-Multiplayer-Windows.zip" "ReVIved-$ver")
sha256sum "$out/ReVIved-$ver-Multiplayer-Windows.zip"
