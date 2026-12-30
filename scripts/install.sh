#!/usr/bin/env bash
set -euo pipefail

steam="$HOME/.local/share/Steam"
[[ -d $steam ]] || steam="$HOME/.var/app/com.valvesoftware.Steam/.local/share/Steam"
while IFS= read -r library; do
    game="$library/steamapps/common/P3R/P3R/Binaries/Win64"
    [[ -f $game/P3R.exe ]] && break
done < <(awk -F '"' '$2 == "path" {print $4}' "$steam/steamapps/libraryfolders.vdf")
[[ -f ${game:-}/P3R.exe ]] || { echo "P3R not found in Steam."; exit 1; }

zip=$(mktemp)
curl -fSL https://github.com/IndyNaessens/p3r-guide-overlay/releases/latest/download/P3RGuide.zip -o "$zip"
unzip -o "$zip" -d "$game"
rm "$zip"
echo "P3R Guide installed."
