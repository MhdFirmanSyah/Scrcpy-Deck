# Troubleshooting

**Badge says MODE PREVIEW** - the page is not running inside Tauri. Start it with `cargo tauri dev` or the installed app.

**"Gagal menjalankan scrcpy/adb"** - not found. Install them (`scrcpy`, `android-tools` / `adb`), or bundle them. On Linux launchers the PATH can differ from your terminal.

**Device shows `unauthorized`** - unlock the phone and accept the USB debugging prompt.

**Linux: device "no permissions"** - install Android udev rules for your distro, then replug the cable.

**Blank window on Linux (WebKit)** - run with `WEBKIT_DISABLE_DMABUF_RENDERER=1`. Common with Wayland + NVIDIA.

**`cargo` fails with "unknown proxy name: ...appimage..."** - your shell inherited AppImage variables from another app. Run `unset APPDIR APPIMAGE ARGV0 OWD` or open a fresh terminal.

**adb server version mismatch / servers killing each other** - do not mix a bundled adb with a system adb. Use one.

**`--v4l2-sink` fails** - needs the `v4l2loopback` kernel module (Linux).

**Hardware decoding (`--hwdec`)** - needs the matching driver (for example VA-API on Linux).

**Windows: adb does not list the phone** - install the vendor USB driver (or Google USB Driver).

**Windows: SmartScreen warning** - the exe is not code-signed. More info, then Run anyway.

**Windows: window does not open** - WebView2 runtime missing. Install it from Microsoft.
