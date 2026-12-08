#!/usr/bin/env bash
# Bikin scrcpy-deck-installer.run dari hasil build. Jalankan dari folder proyek: bash make-installer.sh
set -euo pipefail
cd "$(dirname "$0")"
BIN=src-tauri/target/release/scrcpy-deck
[ -x "$BIN" ] || { echo "Binary belum ada. Jalankan dulu: cd src-tauri && cargo tauri build --no-bundle"; exit 1; }
ICON=""
for f in src-tauri/icons/128x128@2x.png src-tauri/icons/icon.png src-tauri/icons/128x128.png; do
  [ -f "$f" ] && { ICON="$f"; break; }
done
[ -n "$ICON" ] || { echo "Ikon tidak ditemukan di src-tauri/icons/. Jalankan: cargo tauri icon <gambar.png>"; exit 1; }

STAGE=$(mktemp -d); trap 'rm -rf "$STAGE"' EXIT
mkdir -p "$STAGE/app"
cp "$BIN" "$STAGE/app/scrcpy-deck"
cp "$ICON" "$STAGE/app/icon.png"
if [ -x src-tauri/bin/linux/scrcpy ] && [ -x src-tauri/bin/linux/adb ]; then
  mkdir -p "$STAGE/app/bin"
  cp -r src-tauri/bin/linux "$STAGE/app/bin/linux"
  rm -f "$STAGE/app/bin/linux/.gitkeep"
  echo "Menyertakan scrcpy dan adb dari src-tauri/bin/linux"
else
  echo "Tanpa scrcpy/adb bawaan: mesin tujuan harus punya scrcpy dan adb di PATH"
fi
tar -C "$STAGE/app" -czf "$STAGE/payload.tgz" .
cat installer-header.sh "$STAGE/payload.tgz" > scrcpy-deck-installer.run
chmod +x scrcpy-deck-installer.run
echo "Jadi: $(pwd)/scrcpy-deck-installer.run ($(du -h scrcpy-deck-installer.run | cut -f1))"
