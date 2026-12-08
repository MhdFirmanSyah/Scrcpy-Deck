# Contributing

Pull requests and issues are welcome.

## Quick start
See [docs/BUILDING.md](docs/BUILDING.md). Frontend is a single file (`src/index.html`, no build step); backend is Rust (`src-tauri/src/main.rs`).

## Adding or fixing a scrcpy option
Options live in the `O` array in `src/index.html`:

    category|flag|type|label|hint|placeholder-or-choices|min-version

Types: `b` toggle, `n` number, `t` text, `s` select (comma-separated choices in the 6th field).
Always check the flag against the official man page (`scrcpy.1`) of the version you target.

## Guidelines
- Keep the UI dependency-free (plain HTML/CSS/JS).
- Backend commands that spawn processes must stay allow-listed (see `ALLOWED` in `main.rs`).
- Mention in the PR which OS you tested on. Untested changes are fine, just say so.
