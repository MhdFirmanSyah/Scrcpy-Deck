# Third-party notices

Scrcpy Deck is an independent GUI launcher. It is **not affiliated with or endorsed by Genymobile or the scrcpy project**.

| Component | License | Notes |
|---|---|---|
| [scrcpy](https://github.com/Genymobile/scrcpy) | Apache-2.0 | Executed as a separate process. Release builds of Scrcpy Deck may bundle unmodified scrcpy binaries. License text: `licenses/scrcpy-APACHE-2.0.txt` |
| adb (Android platform-tools) | Apache-2.0 | Shipped inside the official scrcpy release archives. |
| [Tauri](https://tauri.app) | MIT / Apache-2.0 | Application framework. |
| [zip](https://crates.io/crates/zip) (Windows only) | MIT | Extracts the embedded scrcpy archive. |

When you redistribute a build that bundles scrcpy, keep `licenses/scrcpy-APACHE-2.0.txt` and this file with it.
