#!/usr/bin/env bash
set -euo pipefail

steam_path="$HOME/.local/share/Steam"
[[ -d $steam_path ]] || steam_path="$HOME/.var/app/com.valvesoftware.Steam/.local/share/Steam"

while IFS= read -r library_path; do
    game_path="$library_path/steamapps/common/P3R/P3R/Binaries/Win64"
    [[ -f $game_path/P3R.exe ]] && break
done < <(awk -F '"' '$2 == "path" {print $4}' "$steam_path/steamapps/libraryfolders.vdf")
[[ -f ${game_path:-}/P3R.exe ]] || { echo "P3R not found in Steam."; exit 1; }

download_path=$(mktemp)
curl -fSL https://github.com/IndyNaessens/p3r-guide-overlay/releases/latest/download/P3RGuide.zip -o "$download_path"
unzip -o "$download_path" -d "$game_path"
rm "$download_path"
echo "P3R Guide installed."
