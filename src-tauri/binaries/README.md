# Bundled tools

Remora bundles yt-dlp and ffmpeg as Tauri sidecars and runs them by absolute path, never from `PATH`.

Tauri expects each sidecar under its name plus the target triple:

| Tool | File in this folder |
|---|---|
| yt-dlp | `yt-dlp-x86_64-pc-windows-msvc.exe` |
| ffmpeg | `ffmpeg-x86_64-pc-windows-msvc.exe` (an **LGPL** build, see the decision record) |

The `.exe` files are not committed (see `.gitignore`).

## Current state

The two files here are **empty placeholders**. They exist only so `cargo check` and `tauri build` find the sidecar paths. Automated tests use the fakes in `src-tauri/examples/`, not these files.

Before running any feature that starts a real tool, and before a release:

1. Download the pinned version from the source named in `MANIFEST.json`.
2. Check its SHA-256 against `MANIFEST.json`.
3. Replace the placeholder with the real file under the name in the table.
4. Fill in `MANIFEST.json` (version, source, SHA-256) and run the manual quickstart.
