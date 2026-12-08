# Building from source

Frontend has no build step. Backend is Tauri v2 (Rust).

## Linux
Arch/CachyOS:

    sudo pacman -S --needed webkit2gtk-4.1 base-devel curl wget file openssl \
      appmenu-gtk-module libappindicator-gtk3 librsvg xdotool rustup scrcpy android-tools
    rustup default stable
    cargo install tauri-cli --version "^2"

Other distros: follow the Tauri v2 prerequisites page for your distro.

    git clone https://github.com/MhdFirmanSyah/scrcpy-deck.git && cd scrcpy-deck/src-tauri
    cargo tauri icon ../assets/icon.png     # once
    cargo tauri dev                         # development
    cargo tauri build --no-bundle           # binary at target/release/scrcpy-deck

Single-file installer (optionally put scrcpy, adb, scrcpy-server, scrcpy.png, disconnected.png in `src-tauri/bin/linux/` first to bundle them):

    cd ..                       # project root
    bash make-installer.sh      # -> scrcpy-deck-installer.run

## Windows
Install Rust (MSVC toolchain) and Visual Studio Build Tools with the "Desktop development with C++" workload, then:

    cargo install tauri-cli --version "^2"
    cd src-tauri
    cargo tauri icon ..\assets\icon.png
    cargo tauri build --no-bundle

For a single exe with scrcpy embedded: download the official scrcpy Windows zip, do not extract it, save it as `src-tauri\bin\windows\scrcpy-pack.zip`, then build. The zip is embedded and extracted on first run.

## Where the app looks for scrcpy/adb
1. Embedded pack (Windows, if built with `scrcpy-pack.zip`)
2. `bin/<os>/` in Tauri resources or next to the executable
3. On Windows also the executable's own folder
4. `PATH`

## Release CI
Pushing a tag like `v0.1.0` runs `.github/workflows/release.yml`. It downloads official scrcpy builds, builds both platforms and attaches the files to a GitHub Release. Check the scrcpy asset names in that workflow against the release you target.
