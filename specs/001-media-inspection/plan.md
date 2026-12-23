# Implementation Plan: Media Inspection and Download

**Branch**: `001-media-inspection` | **Date**: 2026-12-22 | **Spec**: [spec.md](./spec.md)

Supporting files: [research.md](research.md) · [data-model.md](data-model.md) · [contracts/ipc.md](contracts/ipc.md) · [contracts/ytdlp-invocation.md](contracts/ytdlp-invocation.md) · [quickstart.md](quickstart.md)

## Summary

Remora lets a user paste a link, preview the media, and download it as video or audio with metadata, thumbnail and subtitles. It also handles playlists, metadata editing, earlier downloads, and a `remora://` link from the browser.

The design is a Tauri 2 app with a **thin React UI** and a **Rust backend in three layers**:

```text
 React UI  --typed IPC-->  ipc (Tauri commands)  -->  core (rules, state, storage)
                                                          |  one port: Downloader
                                                          v
                                               adapters/ytdlp (yt-dlp + ffmpeg processes)
```

- **core** holds every rule: link checks, the one-download-at-a-time state machine, never-overwrite naming, records, settings. It imports neither Tauri nor yt-dlp.
- **adapters/ytdlp** is the only code that knows tool options, output formats and how to start or kill processes.
- **ipc** translates between Tauri and core. No rules live here.
- The UI renders state and sends intentions. It holds no privileged logic.

## Technical Context

**Language/Version**: Rust (edition 2024, as the scaffold), TypeScript (strict)

**Primary Dependencies**: Tauri 2, tokio, serde, thiserror, url, uuid, three official Tauri plugins (deep-link, single-instance, dialog). React 19, Vite, Tailwind CSS 4, daisyUI 5. Full justification: [research R21](research.md#r21-dependencies-one-by-one-rule-write-it-yourself-unless-complex-or-security-sensitive).

**Storage**: two JSON files in the app-data folder (`records.json`, `settings.json`), atomic writes, schema versioned. Downloads go to a per-job temp folder, then to the user's folder.

**Testing**: `cargo test` (unit tests in core, integration tests against fake tools), Vitest for the UI

**Target Platform**: Windows 11, x64 only

**Project Type**: desktop app (Tauri)

**Performance Goals**: preview in 5 s (SC-001), invalid-link error in 1 s (SC-002), cancel in 2 s (SC-004), UI never freezes (SC-008)

**Constraints**: one download at a time; no shell or filesystem access from the webview; strict CSP; bundled tools only; no `unsafe`; keyboard-only operation, 4.5:1 contrast, solid fallbacks when Windows transparency or animation is off (FR-030 to FR-033)

**Scale/Scope**: one user per machine, hundreds of records at most, 6 user stories, 13 commands

No unresolved NEEDS CLARIFICATION. Open decisions that need the user are listed in [Decisions needed](#decisions-needed-from-you).

## Constitution Check

*GATE before research and again after design.*

| Constitution rule | Plan | Result |
|---|---|---|
| §1 precedence | Security rules and capability limits first; deletion and overwrite rules before convenience | Pass |
| §2 ports and adapters, single crate; core imports neither Tauri nor yt-dlp; downloader is the only port | Single crate; `core/` has no Tauri or tool imports; one trait `Downloader` | Pass. The trait also covers reading and rewriting tags and converting, because one adapter owns both bundled tools. Splitting it later is an amendment, not now. |
| §2 progress leaves core as plain channels or return values | Core emits a typed event stream; `ipc/` forwards it to the UI channel | Pass |
| §3 least privilege capabilities | One window, app commands listed in the manifest, no shell, fs, http or opener | Pass |
| §3 path and input validation | Links parsed with `url`; destination checked; deletion limited to the stored record path; file names from yt-dlp checked inside the job folder | Pass |
| §3 secrets | None exist; no keys shipped | Pass |
| §3 strict CSP, untrusted content as text | Scaffold has `csp: null`: **replaced by a strict policy as the first task** | Pass after fix |
| §3 bundled tools, fixed arguments, allow-list | [ytdlp-invocation.md](contracts/ytdlp-invocation.md) | Pass |
| §3 no raw shell or arbitrary file deletion to the frontend | No such command; `remove_record` takes an id, never a path, and deletes only the recorded file after a warning and a second confirmation (FR-029) | Pass under v1.1.0 (explicit exception for the recorded file) |
| §3 check `capabilities/` against commands | Listed as a quickstart check and a task | Pass |
| §4 never overwrite; **partial downloads clearly marked** | Never overwrite: pass. Partial files are **deleted**, not marked (spec clarification, FR-017) | **Resolved by constitution v1.1.0** (2026-12-23) |
| §5 per-layer error enums, details with copy, no secrets in details, no log file | [Error handling](#error-handling-strategy) | Pass |
| §6 write it yourself unless complex or security-sensitive | Table in research R21; every dependency has a reason. File deletion uses the standard library | Pass |
| §7 TDD for core; fake executable for adapter; adapters and UI after | [Testing](#testing-strategy) | Pass |
| §8 clippy as errors, no unwrap or unsafe, `missing_docs` | Cargo lints and `clippy.toml` | Pass |
| §9 decision records | Seeded from research.md | Pass |
| §10 no UI freeze, progress and cancel, capped concurrency | All process I/O async; cap is one; stalls are detected, not waited on forever (FR-014a) | Pass |
| §11 workflow, gates | Quickstart gate list | Pass |

**Gate result**: passes. The earlier §4 and §3 conflicts were resolved by constitution v1.1.0 on 2026-12-23. Re-check after design: unchanged.

## Complexity Tracking

| Violation | Why needed | Simpler alternative rejected because |
|---|---|---|
| Constitution §4 says partial downloads are "clearly marked"; this plan deletes them | You decided in `/speckit-clarify` (Q5) that temporary and partial files must be removed on cancel and failure (FR-017, SC-009) | Marking leaves files in the destination, contradicting the spec. **Required before implementation: amend §4 (v1.1.0) as a separate change per §12.** Suggested text: "Partial and temporary files of a cancelled or failed download are deleted. Only complete files appear in the destination." |
| Permanent file deletion for "delete file" (FR-029) sits close to constitution §3, which bans arbitrary file-delete commands for the frontend | You decided on permanent deletion with a warning (no Recycle Bin). It is not arbitrary: one recorded file, after two user steps, with no path accepted | Recycle Bin needs an extra dependency; removing the option loses a wanted feature. **Add one sentence to the same §3/§4 amendment**: "deleting the recorded file of a download entry after explicit confirmation is allowed". |
| The one port also reads and rewrites tags and converts | The same adapter owns yt-dlp and ffmpeg | A second port would be an abstraction with one implementation (constitution Q6) |

## Responsibilities

| Concern | UI (`src/`) | Rust (`src-tauri/`) |
|---|---|---|
| Link entry | Collects text, paste button, shows the error under the input | Validates, normalizes, strips playlist parts |
| Preview | Draws title, thumbnail, choices | Asks the tool, parses, builds the preview |
| Choices | Holds the form (quality, format, subtitles, edited tags) | Re-validates every choice against the preview and catalog |
| Download | Shows progress, cancel, summary | Runs the job, owns state, files, cleanup |
| Files and storage | None | All of it |
| Records | Lists, asks "delete file too?" | Stores, deletes the recorded file only |
| Errors | Chooses where to show (toast, inline, preview area) by `code` | Classifies, redacts, supplies `code` and message |
| Window close, deep link | Shows the confirmation | Intercepts, validates, forwards |
| Destination folder | Shows the current folder before a download, lets the user change it (native picker) | Stores it, defaults to Downloads, re-checks it at each start |
| Record removal | Asks "delete the file too?" (keep preselected); for delete, shows the permanent-deletion warning and a second confirmation | Deletes only the recorded file; keeps file and entry if that fails |

## Process lifecycle (yt-dlp and ffmpeg)

1. **Start**: Rust builds arguments from the allow-list, spawns the tool by absolute path with output piped. A job folder is created first.
2. **Run**: three concurrent tasks per job: read stdout lines, read stderr lines, wait for exit. A cancel signal and a **stall watchdog** are also watched. The watchdog restarts its 60-second timer on every progress line. On expiry it sends a `stalled` event; the UI asks "keep waiting or stop"; the watchdog re-arms for another 60 seconds. All work is async, so commands return immediately and the UI never blocks.
3. **Item finished**: the tagged line gives a file path. Core checks it is inside the job folder, applies the ffmpeg tag rewrite if the user edited fields, then **commits**: reserve a unique name, move, write the record, emit `itemFinished`. The commit point is the start of the move. A cancel before it discards the item (a running tag rewrite or conversion is killed). A cancel after it waits for the move and record to finish, so the item is kept whole: complete file and record, or neither (FR-017).
4. **Cancel**: set state `Cancelling`; run `taskkill /T /F` on the tool's process id; wait for exit; delete the job folder (retry a few times for locked files); emit `cancelled`. Files from items already finished stay.
5. **Stop after a stall**: the user's "stop" answer ends the job as `failed` (error `stalled`) with the same cleanup as a cancel. Cancelling or closing the window stays possible while the question is shown.
6. **Failure**: tool exits non-zero. Stderr is classified. For a playlist item the item is recorded as failed and the sequence continues (FR-018a), otherwise the job ends `failed` after cleanup.
7. **Inspect runs**: one at a time. At 30 s the run is killed and the user sees the connection error with "try again" (FR-014a). A newer one replaces the older.
8. **App exit**: close request is held while a job runs; `quit_app` cancels first. At startup, leftover job folders are deleted (covers crashes).
9. **Ownership**: `DownloadService` is the only owner of the active job. State changes are short critical sections, and no lock is held across an await.

## Error handling strategy

Three layers (constitution §5), each with its own enum:

| Layer | Enum | Examples | Converted to the next layer by |
|---|---|---|---|
| Adapter | `ToolError` | cannot start, non-zero exit with stderr class, unparsable output, timeout | `From<ToolError> for CoreError` (stderr classification happens inside the adapter) |
| Core | `CoreError` | invalid link, unsupported link, media unavailable, network, busy, invalid request, destination unwritable, not found, io | `From<CoreError> for IpcError` |
| IPC | `IpcError` | `code`, `message`, `details?`, `retryable` | Serialized to the UI |

- The UI chooses where to show an error from its `code` ([table](contracts/ipc.md#errors)).
- `details` passes through one redactor (query strings, cookie-like values, home folder). It is the only way technical text leaves Rust.
- No panics on production paths. Startup assertions only.
- No log file. Diagnosis is by the expandable details and the copy button.

## State management

- **Backend is the source of truth** for download state (the job state machine in [data-model.md](data-model.md#downloadjob-state-machine)).
- **UI state** is one reducer in a context. Slices: link input, inspection (idle, loading, ready, error), choices, job mirror, records, dialogs and toasts.
- Events from the download channel are reduced into the job mirror. After a reload, `get_active_job` rebuilds it.
- Choices are validated twice: once in the UI for feedback, once in Rust for truth.
- No state library.

## Testing strategy

| Area | How | When written |
|---|---|---|
| Core rules (link checks, sanitizer, state machine, unique naming, records, settings, metadata limits, playlist summary, Remora link parsing) | Plain unit tests, temp folders from `tempfile` | **Before** the code (TDD) |
| Adapter: process lifecycle (start, progress, finish, cancel, kill whole tree, timeout, nonzero exit) | Integration tests running `fake_ytdlp` and `fake_ffmpeg` scenarios | After the adapter |
| Adapter: argument building and stderr classification | Table-driven unit tests | After the adapter |
| IPC: DTO shapes | Rust writes sample JSON; frontend type-checks it | After |
| UI | Vitest: reducer, link input, error placement, confirmation dialogs | After |
| Contrast | A small helper in the test suite computes the contrast ratio of each theme text and surface token pair over the lightest and darkest background and fails below 4.5:1 | After the theme exists |
| Commit point and stall | Fake ffmpeg and fake yt-dlp scenarios: slow rewrite, slow move, silence for 60 s (the limit is shortened by a setting in tests) | After the adapter |
| File deletion | Automated: only the recorded file is deleted; a missing or locked file keeps the entry and reports an error; the entry is never removed without the user choosing | After the records code |
| Real tools | Manual run of [quickstart.md](quickstart.md); not automated | Per release and tool update |

Known gap (constitution): nothing detects changes in real yt-dlp or ffmpeg behaviour except the manual run.

## Dependency management

- Versions come from the lock files, which are committed. Updates are deliberate (`cargo update` or `npm update` as their own change).
- A new dependency needs a line in research R21 before it is added.
- Bundled binaries are pinned in `src-tauri/binaries/MANIFEST.json` (version, source, SHA-256). An update to either tool is its own change with a decision record and a quickstart run.
- Removed from the scaffold: `tauri-plugin-opener`.

## UI design: glass

- Layered look: a full-window gradient background, with panels as translucent surfaces (`backdrop-blur`, light 1 px border, soft shadow). Panels are: link bar, preview card, choices panel, progress card, history list, dialogs.
- daisyUI supplies controls (buttons, inputs, select, progress, toast, modal, drawer, tabs). A custom daisyUI theme sets colours; a small set of shared glass classes sets the surface. No second component library.
- Layout: one main column. The link bar is on top, then the preview and the choices, then progress. The earlier-downloads list opens as a side drawer. Metadata editing opens as a second drawer.
- States are designed, not afterthoughts: empty (waiting for a link), loading (skeleton on the preview card), network error (in the preview area), unavailable (toast), downloading (progress with cancel), finishing (indeterminate), finished (summary), playlist warning (modal).
- Accessibility (FR-030 to FR-033, SC-010): every control is reachable and usable by keyboard in a logical order; dialogs use the native `<dialog>` element, which traps focus and returns it on close; one focus-ring style for every control; text and essential icons keep 4.5:1 against the worst background the glass can sit on; reduced-motion and reduced-transparency fall back to solid surfaces and no non-essential motion; status is never colour-only (icon plus text). Screen-reader announcements are out of scope for this release.

## Project Structure

### Documentation (this feature)

```text
specs/001-media-inspection/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   ├── ipc.md
│   ├── ytdlp-invocation.md
│   └── fixtures/            # JSON samples, written by Rust tests, checked by UI tests
└── tasks.md                 # created by /speckit-tasks, not by this command
```

### Source code (repository root)

```text
src-tauri/
├── Cargo.toml                  # deps, lints
├── clippy.toml                 # unwrap/expect allowed in tests only
├── tauri.conf.json             # strict CSP, product name Remora, Windows installer only, sidecars, deep-link scheme
├── build.rs                    # app manifest: the command list
├── capabilities/main.json      # least-privilege grant for the main window
├── binaries/                   # yt-dlp, ffmpeg, MANIFEST.json
├── examples/
│   ├── fake_ytdlp.rs           # test double
│   └── fake_ffmpeg.rs          # test double
├── tests/                      # integration tests against the fakes
└── src/
    ├── main.rs
    ├── lib.rs                  # composition root: builds adapter and service, registers commands
    ├── core/                   # no Tauri, no yt-dlp
    │   ├── mod.rs
    │   ├── error.rs            # CoreError
    │   ├── link.rs             # MediaLink: validate, normalize, single-video form
    │   ├── preview.rs          # MediaPreview and related types
    │   ├── formats.rs          # FormatCatalog
    │   ├── metadata.rs         # MetadataSet, limits, changes
    │   ├── downloader.rs       # the one port: trait Downloader + request and event types
    │   ├── job.rs              # DownloadJob state machine
    │   ├── service.rs          # DownloadService: one active job, orchestration, cleanup
    │   ├── files.rs            # job folders, unique names, safe move, startup cleanup, record file deletion
    │   ├── records.rs          # RecordStore (JSON file)
    │   ├── settings.rs         # SettingsStore (JSON file)
    │   └── redact.rs           # detail redaction
    ├── adapters/
    │   └── ytdlp/              # the only module that knows tool details
    │       ├── mod.rs          # YtDlpDownloader: impl Downloader
    │       ├── args.rs         # allow-listed argument builders
    │       ├── process.rs      # spawn, read lines, kill tree, timeout
    │       ├── parse.rs        # inspect JSON, progress lines, finished lines
    │       ├── classify.rs     # exit code + stderr -> ToolError
    │       ├── ffmpeg.rs       # tag read, tag rewrite, conversion
    │       └── error.rs        # ToolError
    └── ipc/                    # Tauri glue; no rules
        ├── mod.rs
        ├── commands.rs         # the 13 commands
        ├── dto.rs              # wire types
        ├── error.rs            # IpcError and conversion
        ├── events.rs           # download events forwarded to the channel
        ├── state.rs            # managed state (service, settings, stores)
        ├── deep_link.rs        # parse and forward remora:// links
        └── window.rs           # close interception

src/
├── main.tsx
├── App.tsx
├── ipc/
│   ├── client.ts               # one typed function per command
│   ├── types.ts                # hand-written DTO types
│   └── errors.ts               # error code -> UI placement
├── state/
│   ├── reducer.ts
│   ├── AppContext.tsx
│   └── selectors.ts
├── features/
│   ├── link/                   # LinkInput, paste button, inline error
│   ├── preview/                # PreviewCard, NetworkError
│   ├── download/               # Choices, Progress, PlaylistWarning, PlaylistSummary
│   ├── metadata/               # MetadataDrawer
│   ├── history/                # RecordsDrawer, RemoveRecordDialog
│   └── shell/                  # CloseConfirm, Toasts, Settings (destination)
├── components/glass/           # Glass surface, small shared pieces
├── styles/index.css            # tailwind, daisyUI theme, glass classes
└── test/                       # setup and fixtures check
```

**Structure decision**: one Rust crate, three modules for the three layers, one `adapters/ytdlp` module. A flat feature-folder UI with no domain/use-case/DI layers.

### Scaffold changes (the repository already holds a Clean Architecture demo)

| Existing | Plan |
|---|---|
| `src-tauri/src/{domain,application,infrastructure,presentation}` with an in-memory `Download` repository | Replaced by `core/`, `adapters/`, `ipc/`. The demo entity and repository trait go: the repository trait is a second port, which the constitution does not allow. |
| `src/{domain,application,infrastructure,di}` classes | Replaced by `ipc/`, `state/`, `features/`. |
| `csp: null`, product name and identifier "Media Downloader", bundle targets `all`, 800×600 window | Strict CSP, name Remora, identifier changed now (before any release), Windows installer only, a larger default window with a minimum size. |
| `tauri-plugin-opener` and `opener:default` | Removed. |
| README | Updated after the change to match the real layout. |

## Decisions needed from you

1. ~~Amend constitution §4~~ **Done 2026-12-23: constitution v1.1.0** (§3 deletion exception, §4 partial files deleted).
2. ~~ffmpeg build and licence~~ **Decided 2026-12-23: LGPL build** (research R22.1).
3. ~~Keep WMV in v1 or drop it~~ **Decided 2026-12-23: keep WMV** (research R9).
4. ~~Confirm `thiserror`~~ **Decided 2026-12-23: keep `thiserror`** (research R21).
5. ~~Recycle Bin and the `trash` crate~~ **Decided 2026-12-23: no `trash`; "delete file" is permanent with a warning** (research R23).
6. ~~Accessibility fallback~~ **Decided 2026-12-23: try the browser media queries first.** If WebView2 does not report the Windows transparency setting, the fallback is chosen after that check (research R26).
7. ~~Two risks~~ **Accepted 2026-12-23**: orphaned tool processes after a Remora crash are cleaned only at the next start; the one-file yt-dlp may start slowly, so measure SC-001 first and switch to the folder-style build only if it fails.
