# Research: Media Inspection and Download

Decisions behind [plan.md](plan.md). Each entry: decision, why, what was rejected.

Items marked **VERIFY** rest on tool behaviour I could only check by `--help`. The yt-dlp used for this check was 2026.10.26 and the ffmpeg build was 2026-10-11. They must be confirmed by the manual smoke run in [quickstart.md](quickstart.md) before the plan's assumptions are trusted. Per the constitution, no automated test detects changes in real yt-dlp behaviour.

## R1. How the external tools ship and are found

- **Decision**: yt-dlp and ffmpeg ship as Tauri sidecars (`bundle.externalBin`, Windows x64 only). At runtime Rust builds the absolute path from the app's own folder and never searches `PATH`.
- **Why**: Constitution (bundled, project decision Q12). An absolute path means a same-named file elsewhere on the machine can never be run.
- **Rejected**: user-installed tools on `PATH` (unknown versions, hijackable). Downloading tools at first run (the most security-sensitive code to write).
- **Pinning**: `src-tauri/binaries/MANIFEST.json` records each tool's version, source URL and SHA-256. Updating a tool is a deliberate change with a decision record.
- **VERIFY**: yt-dlp's single `.exe` unpacks itself on every start, which can cost 1 to 3 seconds. SC-001 (preview in 5 seconds) may need the folder-style Windows build instead. This is a packaging change only, behind the same path lookup.

## R2. How Rust starts and talks to processes

- **Decision**: `tokio::process::Command` directly in the adapter. `tauri-plugin-shell` is not used.
- **Why**: The constitution forbids exposing shell execution to the frontend. The shell plugin exists to let the frontend run programs, so adding it would widen the capability surface for no gain. Tauri already runs on tokio, so the runtime adds no new weight.
- **Rejected**: the shell plugin. `std::process` with threads (more code for the same result).

## R3. Cancelling: ending the whole process tree

- **Decision**: cancel = run `taskkill /PID <pid> /T /F` (fixed arguments, absolute path to the system folder), then wait for the child to exit.
- **Why**: yt-dlp starts ffmpeg as a child. Killing only yt-dlp can leave ffmpeg running and holding files. A Windows Job Object is the "proper" tool, but it needs `unsafe` calls or a crate that wraps them, and the constitution forbids `unsafe` in project code.
- **Known limit**: if Remora itself crashes, children can survive. Mitigation: at startup, Remora deletes every leftover job folder (R4). Locked files from an orphan are retried then reported.
- **Rejected**: killing only the direct child (leaves ffmpeg). Job Object via crate (new dependency plus hidden `unsafe`).

## R4. Temporary and partial files

- **Decision**: each download runs in its own job folder under Remora's app-data `temp/` directory. yt-dlp is told that folder is its output folder. When an item finishes, Rust moves it to the destination with a unique name (R6). Cancel or failure deletes the job folder.
- **Why**: FR-017 and SC-009 need zero leftovers. The destination folder never sees a partial file, so there is nothing to mark. Remora owns the temp folder, so deleting it is not an "arbitrary delete".
- **Rejected**: letting yt-dlp write straight into the destination and cleaning up afterwards (misses files on a crash). Marking partial files (replaced by the spec's clarification).
- **Detail**: moving between drives is copy then delete. The delete only touches paths inside the job folder, checked after resolving the real path.
- **Constitution impact**: see "Constitution Check" in the plan: §4 must be amended.

## R5. Never overwrite (FR-016)

- **Decision**: Remora, not yt-dlp, chooses the final name: `Name.ext`, then `Name (1).ext`, `Name (2).ext`, and so on. The name is reserved by creating it exclusively before the move, so two moves cannot pick the same name.
- **Why**: yt-dlp's own skip or overwrite behaviour is not the invariant we promise. The rule must live in tested core code.

## R6. Progress

- **Decision**: yt-dlp is asked for tagged progress lines through `--progress-template` and a tagged "item finished" line through `--print after_move:...`. The adapter parses these lines. Core only sees typed events.
- **Why**: Lines with a unique prefix cannot be confused with ordinary output. Core stays free of any yt-dlp text format.
- **VERIFY**: template field names and the `after_move` timing against the pinned version.
- **Post-processing** (merging, embedding) has no percent. The UI shows an indeterminate "Finishing" state.

## R7. Looking up a link (inspect)

- **Decision**: one yt-dlp run per inspection with `--dump-single-json --flat-playlist --no-warnings`, a 30 s limit, and no download. A new inspection cancels the previous one. A cheap syntax check runs first without starting any process.
- **Why**: FR-003 asks for an error under the input within 1 s (SC-002). Only the syntax check can promise that. The preview (SC-001) needs the real run.
- **Not a "download"**: inspection runs are allowed while a download runs (a Remora link may arrive mid-download). Only downloads are limited to one (FR-015).

## R8. How user-edited metadata is applied

- **Decision**: yt-dlp downloads with its own embedding of metadata, thumbnail and subtitles. If the user edited metadata, an ffmpeg step then rewrites the file's tags with stream copy into a new file. The same step serves "edit an earlier download" (FR-011, FR-027). Reading current tags uses ffmpeg's metadata dump.
- **Why**: user text must never be placed inside yt-dlp's template language (`--parse-metadata`), where `%(` sequences have meaning. With ffmpeg each value is a separate argument, so there is nothing to escape. It is also one code path for both features.
- **Rejected**: yt-dlp `--parse-metadata` with user text (injection-prone). Editing in place (violates never-overwrite).
- **VERIFY**: that stream copy keeps cover art and subtitles for each output container.
- **Editable fields (v1)**: title, artist, album, album artist, genre, year, comment. Limits: 500 characters each, no control characters.

## R9. Output formats and conversion

- **Decision**: format catalog is data in core. v1 audio: mp3, m4a, opus, flac, wav (yt-dlp's own extraction, which runs ffmpeg). v1 video: the source's native container. Conversion to formats yt-dlp cannot produce (WMV from the draft) is a separate ffmpeg step on the same port.
- **Why**: FR-010. Adding a format later means adding one catalog row.
- **Decided (2026-12-23)**: WMV stays in v1, as one catalog row plus the ffmpeg conversion step.

## R10. Opening Remora from a browser link

- **Decision**: official `tauri-plugin-deep-link` (scheme `remora`) with `tauri-plugin-single-instance`. A second launch hands its link to the running window. The link only ever fills the input and starts an inspection, never a download (FR-025).
- **Why**: Registering a URL scheme on Windows and forwarding it to the running instance is OS-specific and security-sensitive: it is on the constitution's "complex or security-sensitive" list.
- **Rejected**: hand-written registry code (needs `unsafe` or more crates). Browser extension (out of scope, Q2).
- **VERIFY**: in `tauri dev` the scheme is registered at runtime, in the installer at install time. Both must be checked.

## R11. Typed contract between Rust and the UI

- **Decision**: DTOs written by hand on both sides ([contracts/ipc.md](contracts/ipc.md)). A Rust test writes one JSON sample per DTO to `contracts/fixtures/`. A frontend test type-checks the same files against the TypeScript types.
- **Why**: Drift is the main risk of hand-written types; the fixtures catch it cheaply. Avoids code-generation crates (dependency rule).
- **Rejected**: `specta` or `ts-rs` (new dependencies, build-step complexity).

## R12. Frontend state

- **Decision**: `useReducer` plus React context. The backend owns download state. The UI mirrors it from events, and after a reload it asks `get_active_job` to resync.
- **Why**: One screen, a handful of states. Rejected: Redux, Zustand (dependency rule). The scaffold's Clean-Architecture layers with use-case classes and a DI container are removed: with one backend there is nothing to swap, and the constitution asks only for backend layering.

## R13. Styling and the glass look

- **Decision**: Tailwind CSS v4 (Vite plugin) with daisyUI 5. A custom daisyUI theme holds the colour tokens. Glass is a small set of shared classes: translucent surface, `backdrop-blur`, 1 px light border, soft shadow, over a gradient background.
- **Accessibility**: text must keep 4.5:1 contrast on the blurred surface. A `prefers-reduced-transparency` / reduced-motion fallback uses opaque surfaces.
- **Not in v1**: native Windows 11 Mica or Acrylic window effect. It needs a transparent window and adds platform risk. Can be added later as a single window setting.
- **VERIFY**: `backdrop-filter` performance in WebView2 with an animated progress bar (SC-008).

## R14. Local storage

- **Decision**: two JSON files in the app-data folder: `records.json` (earlier downloads) and `settings.json` (destination folder, last choices). Each has a `schema_version`. Writes go to a temporary file then rename, so a crash cannot leave a half-written file. A file that cannot be read is renamed to `.bak`, the app starts empty, and the user is told once.
- **Why**: Dozens to hundreds of records. A database adds a dependency and migrations for no benefit at this scale.

## R15. Errors and what the user sees

- **Decision**: three enums, one per layer, as the constitution requires (see plan). Technical details pass through a redactor before reaching the UI: URL query strings, cookie-like values, and the user's home folder path are masked.
- **Why**: FR-023: the details panel must be safe to paste into a chat.

## R16. Closing the window during a download

- **Decision**: Rust intercepts the close request and, if a download runs, tells the UI. The UI shows the confirmation. On confirm it calls `quit_app`, which cancels the job, waits for cleanup, then exits.
- **Why**: The close decision must hold even if the UI reloads, so the interception lives in Rust.

## R17. Webview security settings

- **Decision**: replace the scaffold's `csp: null` with a strict policy: own scripts and styles only, images from `self`, `data:` and `https:` (thumbnails come from any site), IPC allowed. No inline scripts. Capabilities: a single `main` window, only the permissions the app calls (events, dialog-open, the app's own commands). The unused opener plugin is removed.
- **Consequence**: video titles and descriptions are rendered as text only.
- **VERIFY**: that Tailwind output and React need no `unsafe-inline` for styles.

## R18. Folder picker

- **Decision**: `tauri-plugin-dialog`, only the "open directory" permission. The chosen path goes to `set_destination`, which validates it (absolute, exists, is a directory, writable).
- **Why**: A native picker is OS-specific; the path is untrusted input and is validated again in Rust.

## R19. Lints that enforce the constitution

- **Decision**: in `Cargo.toml`: `unsafe_code = forbid`, `missing_docs` on public items, and Clippy `unwrap_used` and `expect_used` denied. A `clippy.toml` setting allows both inside tests. Any other exception needs a written reason beside it.
- **Gates before every commit**: `cargo check`, `cargo clippy -D warnings`, `cargo fmt --check`, `cargo test`, then frontend typecheck, lint, tests.

## R20. Test doubles for the tools

- **Decision**: two small helper programs, `fake_ytdlp` and `fake_ffmpeg`, live in `src-tauri/examples/`. Each follows a scenario named in an environment variable: success, playlist with one failure, private video, network loss, hang, slow output, a grandchild process that must also die.
- **Why**: Tests need real processes to cover cancel, kill-the-tree, timeouts and exit codes. `cargo test` builds examples, so no extra build step.
- **Known gap** (constitution): the fakes only mimic what we believe the tools do.

## R21. Dependencies, one by one (rule: write it yourself unless complex or security-sensitive)

| Dependency | Where | Why it passes |
|---|---|---|
| `tauri`, `tauri-build` | Rust | The framework (given) |
| `tokio` (process, io-util, sync, time, rt) | Rust | Async runtime: "complex" example. Already inside Tauri. |
| `serde`, `serde_json` | Rust | Serialization: "complex" example (already present) |
| `thiserror` | Rust | Already in scaffold; derives `Display`/`From` for the three enums. Hand-writing is mechanical. **Decided (2026-12-23): keep.** |
| `url` | Rust | URL parsing and normalising is security-sensitive. Already inside Tauri. |
| `uuid` | Rust | Random ids for jobs and records (already present) |
| `tauri-plugin-deep-link`, `tauri-plugin-single-instance`, `tauri-plugin-dialog` | Rust and JS | R10, R18: OS integration |
| `tempfile` | Rust, dev only | Safe temporary folders in tests |
| `react`, `react-dom` | JS | Given |
| `@tauri-apps/api`, `@tauri-apps/plugin-deep-link`, `@tauri-apps/plugin-dialog` | JS | Typed bridge to Rust |
| `tailwindcss`, `@tailwindcss/vite`, `daisyui` | JS (build) | Given |
| `vitest`, `@testing-library/react`, `jsdom`, `eslint`, `typescript-eslint` | JS, dev only | Gates require frontend tests and lint. Test runner and linter are not worth rewriting. |

Not added: `anyhow`, logging crates, state libraries, UI component libraries, code generators, `tauri-plugin-shell`, `tauri-plugin-opener` (removed).

## R23. "Delete file" when removing a record (FR-029)

- **Decision**: permanent deletion with the standard library, after a warning that it cannot be undone and a second confirmation. "Keep file" is preselected. No `trash` crate.
- **History**: the Recycle Bin was chosen first (clarify, 2026-12-23), then dropped on the author's decision because it needs a new dependency (Windows shell calls would need `unsafe` otherwise).
- **Safeguards that replace the undo**: only the file stored in that record; only a regular file; two separate user steps; "keep file" is the default; no command takes a path.
- **Failure**: file in use or access denied: nothing changes, the user is told.
- **Constitution**: §3 bans arbitrary file deletion from the frontend. This is not arbitrary (one recorded file, user-confirmed), but the amendment that fixes §4 should also say so explicitly (see plan, Complexity Tracking).
- **Testing**: automated with temp files, since nothing leaves the temp folder.
- **Rejected**: Recycle Bin via the `trash` crate (extra dependency), via PowerShell (shell-out), removing the delete option altogether (the author wants it).

## R24. Stalled downloads and the lookup limit (FR-014a)

- **Decision**: a watchdog per job restarts a 60-second timer on every progress line. At expiry Rust sends `stalled`; the UI asks "keep waiting or stop"; if the answer is wait, Rust asks again after another 60 seconds without progress. "Stop" calls `stop_stalled`, which ends the job as failed with the cancel cleanup. A lookup is killed at 30 seconds and reported as the connection error.
- **Why**: Meets the clarified spec without ending slow but working downloads. The question never blocks cancel or close.
- **Note**: post-processing (merging, embedding) prints no progress lines. The watchdog is paused while the state is Finishing, otherwise a long conversion would look stalled. **VERIFY** this against the real tools.
- **Testing**: the fakes can stay silent on demand; the limit is a settable value in tests.

## R25. Commit point when finishing an item (FR-017)

- **Decision**: the start of the move to the destination is the commit point. Before it, a cancel kills any running tag rewrite or conversion and discards the item. After it, the cancel waits for the move and the record save, so the user gets a whole file and its record, or neither.
- **Why**: A move cannot be undone halfway, so it must not be interruptible. Everything before it can be killed safely.
- **Order inside the commit**: reserve unique name, move, write record, emit event. If the record write fails after the move, the file is moved back to the job folder and the item is reported failed.
- **Rejected**: killing during the move (partial files). Refusing cancel during finishing (spec says cancel works at any moment).

## R26. Accessibility within the glass style (FR-030 to FR-033)

- **Decision**: native `<dialog>` for every dialog (focus trap and focus return for free); daisyUI controls with one shared focus-ring style; theme tokens chosen so that text on glass meets 4.5:1 against the worst background, checked by a small test helper; `prefers-reduced-motion` and `prefers-reduced-transparency` switch to opaque surfaces and no non-essential motion; status uses icon plus text.
- **Why**: Costs little if built in from the start; hard to retrofit into blurred surfaces.
- **VERIFY**: whether WebView2 maps the Windows "Transparency effects" and "Animation effects" settings to those two media queries. Reduced motion is expected to work. Reduced transparency may not. If it does not, a small fallback reads the Windows setting at startup. Preferred fallback: a fixed `reg.exe query` call (no `unsafe`, no new crate), exposed to the UI as one setting flag. **Decided (2026-12-23)**: try the media queries first; choose the fallback only if the check fails.
- **Out of scope**: screen-reader announcements (spec assumption).

## R22. Open items that need your decision

1. ~~ffmpeg build and licence~~ **Decided 2026-12-23: LGPL build.** Verify the chosen build's feature list against R9 (mp3, m4a, opus, flac, wav, wmv, stream copy, thumbnail and subtitle embedding), keep the licence text and a source link with the installer, and record the build in `MANIFEST.json`. The local GPL build is for development only.
2. ~~WMV in v1 (R9)~~ Decided: keep.
3. ~~`thiserror` (R21)~~ Decided: keep.
4. **Constitution amendment** for partial files (plan, Constitution Check).
5. ~~Recycle Bin and `trash`~~ Decided: permanent delete with warning (R23).
6. ~~Reduced-transparency fallback~~ Decided: media queries first; fallback only if the check fails (R26).
