# Quickstart: validating Media Inspection and Download

How to prove the feature works. Scenarios map to [spec.md](spec.md). No code is written yet; this is the checklist the implementation is judged by.

## Prerequisites

- Windows 11, Rust toolchain, Node.js.
- Bundled tools in `src-tauri/binaries/` as listed in `MANIFEST.json` (version and SHA-256 recorded).
- `npm install`.

## Automated gates (before every commit, constitution §11)

```text
cargo check  --manifest-path src-tauri/Cargo.toml
cargo clippy --manifest-path src-tauri/Cargo.toml -- -D warnings
cargo fmt    --manifest-path src-tauri/Cargo.toml --check
cargo test   --manifest-path src-tauri/Cargo.toml
npm run typecheck
npm run lint
npm run test
```

Expected: all pass. These use the fake tools (`fake_ytdlp`, `fake_ffmpeg`), never the network.

## Run the app

```text
npm run tauri dev
```

## Manual scenarios (real tools; these are not automated)

Run these after the first working build, after every yt-dlp or ffmpeg update, and before handing a build to friends. Use any short public video, and one public playlist of 3 or more items.

| # | Do | Expect | Spec |
|---|---|---|---|
| 1 | Paste a YouTube link | Preview in under 5 s. Destination folder has no new files. | US1, SC-001, FR-004 |
| 2 | Type "hello" and press Enter | Error under the input within 1 s | US1, SC-002 |
| 3 | Click the paste button with a link on the clipboard | Input filled and inspected | US1 |
| 4 | Pick a quality, download a video with subtitles | Progress shown; file has title, cover, chosen subtitles in a media player | US2, SC-003 |
| 5 | Download the same link again | A second file named `... (1)`; the first is untouched | FR-016 |
| 6 | Start a download and cancel | Info message "cancelled by user" within 2 s; no files left in the destination or in app-data `temp/` | FR-014, SC-004, SC-009 |
| 7 | Start a download and close the window | Confirmation; on yes the download stops, cleanup done, app exits | FR-017a |
| 8 | Download audio as FLAC | File plays with cover art, artist, title | US3 |
| 9 | Edit title and artist in the metadata panel, then download | Saved file shows the edited values | US4 |
| 10 | Open an earlier download, edit its title | A new file with the new title; original untouched | FR-027 |
| 11 | Delete or move an earlier file, then open it | "File not found" message | FR-028 |
| 12 | Remove an entry, choose "keep file", then another, choose "delete file" | First: file stays. Second: a warning that it is permanent and a second confirmation; after confirming, only that file is gone. | FR-029 |
| 13 | Paste a playlist link | Warning with "only this video" and "all" options; nothing starts yet | US5, SC-006 |
| 14 | Choose "all", cancel midway | Stops; earlier items kept; current item's temp files gone | US5 |
| 15 | Use a playlist containing a private video | It is skipped, the rest finish, a summary lists the failure | FR-018a |
| 16 | Try to start a second download | Not possible; reason shown | FR-015 |
| 17 | Paste a private or deleted video | Toast "unavailable" | FR-021 |
| 18 | Disconnect the network, inspect | Error in the preview area with a try again button; details expander with copy | FR-022, FR-023 |
| 19 | Open `remora://open?url=<encoded link>` from a browser or `Win+R` with Remora closed, then open | Remora starts or comes forward with the link inspected; no download starts | US6, FR-024, FR-025 |
| 20 | Open `remora://open?url=ftp://x` | Invalid-link message | US6 |
| 21 | Remove an entry with "delete file" while the file is open in a media player | The file and the entry stay; the message says why | US4, FR-029 |
| 22 | Start a download, then cut the network and wait 60 s | Question "keep waiting or stop"; stop ends as failed, no leftovers; waiting asks again after 60 s; cancel and close still work | FR-014a |
| 23 | Inspect with the network cut | After 30 s the connection error with "try again" | FR-014a, FR-022 |
| 24 | Change the destination, restart Remora; then rename that folder and restart | First restart: choice remembered. Second: error and a request to pick another folder. | FR-015a |
| 25 | Do scenario 4 (download a video) with the keyboard only | Possible; focus always visible; order logical | FR-030, FR-031, SC-010 |
| 26 | Turn off Windows "Transparency effects" and "Animation effects", reopen Remora | Solid surfaces, no non-essential motion | FR-033 |

## Security spot checks

- Window DevTools console shows no CSP violations in a normal session.
- `capabilities/` lists no shell, filesystem, HTTP or opener permissions.
- Processes: after cancel or close, Task Manager shows no `yt-dlp` or `ffmpeg` left.
- Error details copied from the panel contain no cookies, no query strings, no home folder name.

## Visual checks (glass design)

- Text on glass panels is readable on light and dark backgrounds (4.5:1); the contrast test passes.
- With Windows "Transparency effects" and animations off, panels fall back to solid surfaces (scenario 26; research R26 says this may need a fallback).
- Progress bar animation does not drop the window below smooth scrolling (SC-008).
