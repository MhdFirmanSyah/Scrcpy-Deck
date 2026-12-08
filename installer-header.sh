#!/usr/bin/env bash
# Scrcpy Deck - installer satu file. Klik dua kali, atau: ./scrcpy-deck-installer.run  (hapus: --uninstall)
set -eE
APP=scrcpy-deck
DATA="${XDG_DATA_HOME:-$HOME/.local/share}"
DEST="$DATA/$APP"
BINLINK="$HOME/.local/bin/$APP"
DESK="$DATA/applications/$APP.desktop"
ICON="$DATA/icons/hicolor/256x256/apps/$APP.png"
LOG="$DATA/$APP-install.log"
if [ -t 1 ]; then TTY=1; else TTY=0; fi

# ---- UI: terminal kalau ada, kalau tidak dialog GUI ----
say() {  # info
  if [ "$TTY" = 1 ]; then echo "$1"
  elif command -v kdialog >/dev/null 2>&1; then kdialog --msgbox "$1" || true
  elif command -v zenity >/dev/null 2>&1; then zenity --info --width=380 --text="$1" || true
  elif command -v notify-send >/dev/null 2>&1; then notify-send "Scrcpy Deck" "$1" || true; fi
}
fail() {  # error
  if [ "$TTY" = 1 ]; then echo "ERROR: $1" >&2
  elif command -v kdialog >/dev/null 2>&1; then kdialog --error "$1" || true
  elif command -v zenity >/dev/null 2>&1; then zenity --error --width=380 --text="$1" || true
  elif command -v notify-send >/dev/null 2>&1; then notify-send "Scrcpy Deck" "$1" || true; fi
}
ask() {  # return 0 = ya
  if [ "$TTY" = 1 ]; then read -r -p "$1 [Y/n] " a; case "$a" in n|N) return 1;; *) return 0;; esac
  elif command -v kdialog >/dev/null 2>&1; then kdialog --yesno "$1"
  elif command -v zenity >/dev/null 2>&1; then zenity --question --width=380 --text="$1"
  else return "${ASK_DEFAULT:-1}"; fi
}

refresh() {
  update-desktop-database "$DATA/applications" 2>/dev/null || true
  gtk-update-icon-cache -f "$DATA/icons/hicolor" 2>/dev/null || true
}

if [ "${1:-}" = "--uninstall" ]; then
  rm -rf "$DEST" "$BINLINK" "$DESK" "$ICON" "$LOG"
  refresh
  say "Scrcpy Deck sudah dihapus."
  exit 0
fi

mkdir -p "$DATA"
if [ "$TTY" = 0 ]; then exec >>"$LOG" 2>&1; fi
trap 'fail "Pemasangan gagal. Detail ada di: $LOG"' ERR

if ! ASK_DEFAULT=0 ask "Pasang Scrcpy Deck untuk akun ini?"; then exit 0; fi

echo "Memasang ke $DEST ..."
LINE=$(grep -a -n '^__PAYLOAD__$' "$0" | head -1 | cut -d: -f1)
rm -rf "$DEST"
mkdir -p "$DEST" "$HOME/.local/bin" "$DATA/applications" "$(dirname "$ICON")"
tail -n +$((LINE + 1)) "$0" | tar -xz -C "$DEST"
chmod +x "$DEST/$APP"
[ -d "$DEST/bin/linux" ] && chmod +x "$DEST"/bin/linux/scrcpy "$DEST"/bin/linux/adb 2>/dev/null || true
ln -sf "$DEST/$APP" "$BINLINK"
cp "$DEST/icon.png" "$ICON"

cat > "$DESK" <<DESKTOP
[Desktop Entry]
Type=Application
Name=Scrcpy Deck
GenericName=Android Screen Mirror
Comment=GUI untuk scrcpy
Exec=env -u APPDIR -u APPIMAGE -u ARGV0 -u OWD $DEST/$APP
Icon=$APP
Terminal=false
Categories=Utility;
Keywords=scrcpy;android;adb;mirror;
DESKTOP
refresh

# ---- Dependency: pasang otomatis (minta password lewat dialog polkit) ----
need=()
ldconfig -p 2>/dev/null | grep -q 'libwebkit2gtk-4.1' || need+=(webkit)
if [ ! -x "$DEST/bin/linux/scrcpy" ]; then
  command -v scrcpy >/dev/null 2>&1 || need+=(scrcpy)
  command -v adb >/dev/null 2>&1 || need+=(adb)
fi
if [ ${#need[@]} -gt 0 ]; then
  pkgs=(); PM=()
  if command -v pacman >/dev/null 2>&1; then
    PM=(pacman -S --needed --noconfirm)
    for n in "${need[@]}"; do case $n in webkit) pkgs+=(webkit2gtk-4.1);; scrcpy) pkgs+=(scrcpy);; adb) pkgs+=(android-tools);; esac; done
  elif command -v apt-get >/dev/null 2>&1; then
    PM=(apt-get install -y)
    for n in "${need[@]}"; do case $n in webkit) pkgs+=(libwebkit2gtk-4.1-0);; scrcpy) pkgs+=(scrcpy);; adb) pkgs+=(adb);; esac; done
  elif command -v dnf >/dev/null 2>&1; then
    PM=(dnf install -y)
    for n in "${need[@]}"; do case $n in webkit) pkgs+=(webkit2gtk4.1);; scrcpy) pkgs+=(scrcpy);; adb) pkgs+=(android-tools);; esac; done
  fi
  if [ ${#pkgs[@]} -gt 0 ]; then
    if command -v pkexec >/dev/null 2>&1 && ask "Perlu memasang paket: ${pkgs[*]}. Lanjutkan? (akan diminta password)"; then
      pkexec "${PM[@]}" "${pkgs[@]}" || fail "Paket gagal dipasang. Pasang manual: ${pkgs[*]}"
    else
      fail "Paket belum terpasang: ${pkgs[*]}. Pasang manual agar app bisa jalan."
    fi
  else
    fail "Dependency kurang (${need[*]}) dan package manager tidak dikenali. Pasang webkit2gtk-4.1, scrcpy, dan adb secara manual."
  fi
fi

if ask "Scrcpy Deck berhasil dipasang. Buka sekarang?"; then
  nohup env -u APPDIR -u APPIMAGE -u ARGV0 -u OWD "$DEST/$APP" >/dev/null 2>&1 &
fi
exit 0
__PAYLOAD__
