# Scrcpy Deck

A neobrutalist GUI launcher for [scrcpy](https://github.com/Genymobile/scrcpy). Every scrcpy option is a toggle or field, with a live command preview, profiles, and a built-in device manager. Built with Tauri (Rust) and a single-file HTML frontend. Works on **Linux** and **Windows**.

> Scrcpy Deck opens the normal scrcpy window; it does not embed the screen. It is a launcher and controller, not a replacement for scrcpy.
> Not affiliated with Genymobile / the scrcpy project.

**Status: early (0.1.1).** Developed against scrcpy **5.0.1**.

| Platform | Status |
|---|---|
| Linux (x86-64) | Used daily on CachyOS (Arch). Other distros not tested. |
| Windows 10/11 | Code written, **not yet tested on real hardware**. Reports welcome. |
| macOS | Not supported. |

## Screenshots

![Main window](assets/screenshots/main-window.png)

![All options](assets/screenshots/all-options.png)

## Features
- **~100 scrcpy options** in 8 tabs: Video, Audio, Control, Window, Record, Camera, Connection, Misc. The option list was verified against the scrcpy 5.0.1 man page.
- **Live command preview** with one-click copy.
- **Search** across all options.
- **Version gate**: set your scrcpy version and options that need a newer one are disabled.
- **Conflict warnings** (e.g. read-only mode combined with keyboard options).
- **Device manager**: list USB/wireless devices, `adb pair`, `adb connect`, enable TCP/IP.
- **List tools**: encoders, displays, cameras, camera sizes, installed apps (feeds the matching options).
- **Launch / Stop** with live scrcpy log output.
- **Profiles**: save, load and delete option sets.
- **Import**: paste an existing `scrcpy ...` command and the UI fills itself in (long flags and common short flags).
- Dark and light themes.
- Uses system `scrcpy`/`adb`, or bundled ones if present.
- Linux: single-file installer. Windows: single `.exe` with scrcpy embedded.

## Install

### Linux
1. Get `scrcpy-deck-installer.run` from the [Releases](../../releases) page.
2. Double-click it (or `chmod +x scrcpy-deck-installer.run && ./scrcpy-deck-installer.run`).
3. Confirm the dialogs. Missing packages (`webkit2gtk-4.1`, `scrcpy`, `adb`) can be installed for you through a password prompt (pacman, apt, dnf).
4. Find **Scrcpy Deck** in your app menu.

It installs per-user to `~/.local/share/scrcpy-deck/` with no root needed for the app itself. Uninstall: `./scrcpy-deck-installer.run --uninstall`.

If double-click does nothing, make the file executable (right-click, Properties, Permissions) or run it from a terminal.

### Linux (AppImage)
1. Get the `.AppImage` file from the [Releases](../../releases) page.
2. Make it executable and run it: `chmod +x scrcpy-deck_*.AppImage && ./scrcpy-deck_*.AppImage` (use the exact file name you downloaded).
3. AppImage needs FUSE: on Ubuntu 22.04+ install it first with `sudo apt install libfuse2`.

### Windows
1. Get `scrcpy-deck.exe` from [Releases](../../releases).
2. Run it. On first launch it extracts its bundled scrcpy to `%LOCALAPPDATA%\ScrcpyDeck\`.
3. SmartScreen may warn because the exe is unsigned: More info, then Run anyway.
4. Install your phone's USB driver if `adb` does not see the device.

Requires WebView2 (included in Windows 11 and up-to-date Windows 10).

### From source
See [docs/BUILDING.md](docs/BUILDING.md).

## Using it
1. On the phone: enable Developer options, then **USB debugging**, plug in USB, accept the prompt.
2. Open Scrcpy Deck. The header badge should say **MODE NATIVE**.
3. Press **Refresh** in *Device* and click your device (it turns purple).
4. Flip on the options you want in the tabs. Typing a value turns the option on automatically. The command at the bottom updates live.
5. Press **Launch**. scrcpy opens in its own window. **Stop** ends it. The **Log** button shows output.

**Wireless:** use *Pair wireless* (address and code from the phone's Wireless debugging screen), then *Connect*. Or use USB once, press *Enable TCP/IP*, then connect to `phone-ip:5555`.

**Profiles:** type a name, press *Save*. Pick it later in the list and press *Load*. Profiles are stored locally in the app.

**Import:** paste a command such as `scrcpy -s ABC123 --max-size=1920 --turn-screen-off -K` and press *Parse command*.

**Preview mode:** opening `src/index.html` in a normal browser shows the UI with sample devices. Launch and adb are disabled there.

## Troubleshooting
See [docs/TROUBLESHOOTING.md](docs/TROUBLESHOOTING.md).

## Project layout
    src/index.html          UI (schema-driven, no build step)
    src-tauri/src/main.rs   Rust backend: adb/scrcpy process control
    make-installer.sh       builds the Linux single-file installer
    installer-header.sh     installer logic (header of the .run file)
    .github/workflows/      CI that builds Linux and Windows release files

## License
MIT, see [LICENSE](LICENSE). Bundled scrcpy and adb are Apache-2.0, see [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
