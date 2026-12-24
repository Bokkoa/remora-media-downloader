---

description: "Task list for Media Inspection and Download (Remora)"
---

# Tasks: Media Inspection and Download

**Input**: Design documents from `specs/001-media-inspection/`

**Prerequisites**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md), [data-model.md](data-model.md), [contracts/ipc.md](contracts/ipc.md), [contracts/ytdlp-invocation.md](contracts/ytdlp-invocation.md), [quickstart.md](quickstart.md)

**Tests**: Requested by constitution §7. Core code is test-first: write the test, run it, see it **fail**, then implement. Adapter, IPC and UI tests are written after the code. Real yt-dlp and ffmpeg are never used in automated tests; the fakes are.

**Organization**: Grouped by user story. Each story is independently testable at its checkpoint.

**Gate** (constitution §11, run before every commit, written "run the gates" below):

```text
cargo check  --manifest-path src-tauri/Cargo.toml
cargo clippy --manifest-path src-tauri/Cargo.toml -- -D warnings
cargo fmt    --manifest-path src-tauri/Cargo.toml --check
cargo test   --manifest-path src-tauri/Cargo.toml
npm run typecheck && npm run lint && npm run test
```

**Approval**: the author approves each phase before the next starts (constitution §11). Commit directly to `main` after each gate run.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: can run in parallel (different files, no dependency on an unfinished task)
- **[Story]**: US1 to US6, from spec.md
- Field constraints are cited as `data-model.md` + `Entity.field` instead of repeated here
- Rust paths are under `src-tauri/`, UI paths under `src/`
- Every public Rust item gets a doc comment (constitution §9, lint enforced)

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Replace the scaffold demo with the planned structure, tooling and security settings.

- [X] T001 Delete the scaffold demo code: `src-tauri/src/{domain,application,infrastructure,presentation}/` and `src/{domain,application,infrastructure,di,presentation}/`. Keep `main.rs`, `lib.rs`, `main.tsx` only as empty shells to rebuild.
- [X] T002 Update `src-tauri/Cargo.toml`: add `tokio` (features process, io-util, sync, time, rt, macros), `url`, `tauri-plugin-deep-link`, `tauri-plugin-single-instance`, `tauri-plugin-dialog`; dev-dependency `tempfile`; remove `tauri-plugin-opener`; keep `thiserror`, `serde`, `serde_json`, `uuid`. Add `[lints]`: `unsafe_code = "forbid"`, `missing_docs = "warn"`, clippy `unwrap_used` and `expect_used` = "deny". Justification per research R21.
- [X] T003 [P] Create `src-tauri/clippy.toml` with `allow-unwrap-in-tests = true` and `allow-expect-in-tests = true`.
- [X] T004 Update `src-tauri/tauri.conf.json`: product name Remora, a new app identifier (before any release), Windows installer target only, window with a minimum size, `bundle.externalBin` for yt-dlp and ffmpeg, deep-link scheme `remora`, and a strict CSP per research R17 (own scripts and styles, `img-src 'self' data: https:`, IPC allowed, no inline script).
- [X] T005 Create `src-tauri/build.rs` app manifest listing the 13 commands of [contracts/ipc.md](contracts/ipc.md), and replace `src-tauri/capabilities/default.json` with `src-tauri/capabilities/main.json`: window `main` only, own commands, event listen, dialog `open` for directories, no shell, filesystem, HTTP or opener permissions.
- [X] T006 [P] Update `package.json` and `vite.config.ts`: add `tailwindcss`, `@tailwindcss/vite`, `daisyui`, `@tauri-apps/plugin-deep-link`, `@tauri-apps/plugin-dialog`, dev tools `vitest`, `@testing-library/react`, `jsdom`, `eslint`, `typescript-eslint`; remove `@tauri-apps/plugin-opener`; add scripts `typecheck`, `lint`, `test`; enable the Tailwind Vite plugin.
- [X] T007 [P] Create `eslint.config.js` and `vitest.config.ts` (jsdom environment, setup file `src/test/setup.ts`), and set `tsconfig.json` to strict.
- [X] T008 [P] Create `src-tauri/binaries/MANIFEST.json` (tool name, version, source URL, SHA-256, licence) and `src-tauri/binaries/README.md` with the steps to place the pinned yt-dlp and the **LGPL** ffmpeg build under the sidecar names Tauri expects. Add the executables to `.gitignore`.
- [X] T009 Run the gates. The app must still build as an empty shell. Commit.

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Errors, the port, the process helper, test fakes, the UI shell and the glass theme. No user story can start before this ends.

**⚠️ CRITICAL**: complete before Phase 3.

### Backend foundation (test-first for core)

- [X] T010 [P] Write tests first in `src-tauri/src/core/redact.rs` for the detail redactor: masks URL query strings, cookie-like values, and the user's home folder path (research R15, FR-023). Confirm they fail.
- [X] T011 Implement `src-tauri/src/core/redact.rs` until T010 passes.
- [X] T012 [P] Create `src-tauri/src/core/error.rs` with `CoreError` (invalid link, unsupported link, media unavailable, network, busy, invalid request, destination unwritable, not found, io, stalled, cancelled) using `thiserror`, per plan "Error handling strategy".
- [X] T013 [P] Create `src-tauri/src/adapters/ytdlp/error.rs` with `ToolError` (cannot start, tool missing, non-zero exit with class, unparsable output, timeout) and `From<ToolError> for CoreError`.
- [X] T014 [P] Create `src-tauri/src/ipc/error.rs` with `IpcError { code, message, details, retryable }`, `From<CoreError> for IpcError` applying the redactor, and the code table of [contracts/ipc.md](contracts/ipc.md#errors).
- [X] T015 Create the `Downloader` port in `src-tauri/src/core/downloader.rs`: trait with `inspect`, `download` (returns an event stream and a cancel handle), `read_metadata`, `rewrite_metadata` and `convert`, plus the request and event types it uses. Doc comments state that it is the only port (constitution §2).
- [X] T016 [P] Write tests first for `src-tauri/src/core/job.rs`: the state machine and invariants of `data-model.md` `DownloadJob` (one final state, never left, `Cancelling` only from running states). Confirm they fail.
- [X] T017 Implement `src-tauri/src/core/job.rs` until T016 passes.
- [X] T018 Create the module skeletons `src-tauri/src/core/mod.rs`, `src-tauri/src/adapters/mod.rs`, `src-tauri/src/ipc/mod.rs` and `src-tauri/src/ipc/state.rs` (managed state holding the service and stores), and wire an empty composition root in `src-tauri/src/lib.rs`.

### Test fakes and process helper

- [X] T019 [P] Create `src-tauri/examples/fake_ytdlp.rs`: scenarios chosen by the `FAKE_SCENARIO` environment variable: `success`, `playlist-one-failure`, `private-video`, `network-loss`, `hang`, `silent` (no output for a set time), `slow-output`, and `grandchild` (starts a child that must also be killed). Output follows the tagged formats of [contracts/ytdlp-invocation.md](contracts/ytdlp-invocation.md).
- [X] T020 [P] Create `src-tauri/examples/fake_ffmpeg.rs`: scenarios `success`, `fail`, `slow` for tag rewrite, tag read and convert.
- [X] T021 Create `src-tauri/src/adapters/ytdlp/process.rs`: start a tool by absolute path with piped output, read stdout and stderr lines as an async stream, wait for exit, and **kill the whole tree** with `taskkill /PID <pid> /T /F` (fixed arguments, system folder path). Resolve tool paths from the app folder, never `PATH` (research R1, R3).
- [X] T022 Write integration tests in `src-tauri/tests/process.rs` using the fakes: normal exit, non-zero exit, cancel kills tool and grandchild, no tool left running.

### Frontend foundation

- [X] T023 [P] Create `src/ipc/types.ts` with the wire types of [contracts/ipc.md](contracts/ipc.md#types) written by hand, and `src/ipc/errors.ts` mapping each error `code` to its UI placement.
- [X] T024 [P] Create `src/styles/index.css`: Tailwind import, a custom daisyUI theme (light and dark), the glass surface classes (translucent fill, `backdrop-blur`, light border, soft shadow), one shared focus-ring style, and `prefers-reduced-motion` and `prefers-reduced-transparency` rules that switch to solid surfaces (research R13, R26, FR-031, FR-033).
- [X] T025 [P] Create `src/components/glass/Glass.tsx` (surface component) and the app background gradient.
- [X] T026 Write `src/test/contrast.test.ts`: a small helper computes the contrast ratio of each theme text and surface token pair over the lightest and darkest background and fails below 4.5:1 (FR-032, SC-010).
- [X] T027 Create the state skeleton `src/state/reducer.ts`, `src/state/AppContext.tsx`, `src/state/selectors.ts` with slices for link input, inspection, choices, job mirror, records and dialogs (research R12), and tests in `src/state/reducer.test.ts` for the initial state and unknown actions.
- [X] T028 [P] Create `src/features/shell/Toasts.tsx` (info, error; errors stay until dismissed; FR-021) and `src/App.tsx` assembling the page shell with the provider.
- [X] T029 [P] Create `src/ipc/client.ts` skeleton: one typed `invoke` wrapper helper that converts a failure into `IpcError`, and `src/ipc/client.test.ts` for that conversion.
- [X] T030 Run the gates. The empty app starts with the glass shell. Commit.

**Checkpoint**: Foundation ready. Ask the author for approval before Phase 3.

---

## Phase 3: User Story 1 - Paste a link and preview the media (Priority: P1) 🎯 MVP

**Goal**: A pasted link is validated and previewed, with nothing saved to disk.

**Independent Test**: Quickstart scenarios 1, 2, 3, 18, 23 and 17. A valid link shows a preview, "hello" shows an inline error, no files appear, a cut network shows the error in the preview area after 30 s.

### Core (test-first)

- [ ] T031 [US1] Write tests first in `src-tauri/src/core/link.rs` for `MediaLink`: http and https only, maximum length, no control characters, host required (`data-model.md` `MediaLink.normalized`), plus the single-video form removing playlist and tracking parts (`data-model.md` `MediaLink.single_video_form`, FR-005). Confirm they fail.
- [ ] T032 [US1] Implement `src-tauri/src/core/link.rs` with the `url` crate until T031 passes.
- [ ] T033 [P] [US1] Create `src-tauri/src/core/preview.rs` with `MediaPreview`, `QualityOption`, `SubtitleLanguage`, `PlaylistInfo` as in `data-model.md` `MediaPreview`, and tests that an unavailable media yields an error, never an empty preview.

### Adapter (tests after)

- [ ] T034 [P] [US1] Create `src-tauri/src/adapters/ytdlp/args.rs` with the inspect argument builder and the "always present" options of [contracts/ytdlp-invocation.md](contracts/ytdlp-invocation.md), with table-driven tests.
- [ ] T035 [P] [US1] Create `src-tauri/src/adapters/ytdlp/parse.rs`: parse the inspect JSON into `MediaPreview` (single video; qualities best first; subtitle languages; metadata fields), with unit tests using sample text emitted by the fake.
- [ ] T036 [P] [US1] Create `src-tauri/src/adapters/ytdlp/classify.rs`: map exit code and stderr to `ToolError` (private or deleted, network, unsupported, other), table-driven tests.
- [ ] T037 [US1] Implement `inspect` in `src-tauri/src/adapters/ytdlp/mod.rs`: run, 30 s limit then kill and report the connection error (FR-014a), a newer inspection cancels the older one.
- [ ] T038 [US1] Add integration tests in `src-tauri/tests/inspect.rs` with `fake_ytdlp`: success, `private-video`, `network-loss`, `hang` (30 s limit shortened by a setting), superseded inspection.

### IPC

- [ ] T039 [US1] Create DTOs for inspection in `src-tauri/src/ipc/dto.rs` and the commands `inspect_link` and `cancel_inspect` in `src-tauri/src/ipc/commands.rs`. The syntax check runs first and answers at once without starting a process (SC-002). Register them in `src-tauri/src/lib.rs`.
- [ ] T040 [P] [US1] Add `inspectLink` and `cancelInspect` to `src/ipc/client.ts`.

### UI

- [ ] T041 [P] [US1] Create `src/features/link/LinkInput.tsx`: text input, paste button (read on the click only, FR-002), Enter to inspect, the error shown directly under the input (FR-003), keyboard operable.
- [ ] T042 [P] [US1] Create `src/features/preview/PreviewCard.tsx` with loading skeleton, preview content (title, thumbnail with fallback, duration, uploader, site), and `src/features/preview/NetworkError.tsx` (in the preview area, try again button, expandable details with copy, FR-022, FR-023).
- [ ] T043 [US1] Wire inspection into the reducer and `src/App.tsx`: a new link replaces the old preview, an empty input cancels the inspection, `media_unavailable` shows a toast (FR-021).
- [ ] T044 [US1] Write UI tests: `src/features/link/LinkInput.test.tsx` (inline error placement, paste button), `src/features/preview/PreviewCard.test.tsx` (states), and reducer tests for the inspection flow.
- [ ] T045 [US1] Run the gates, then quickstart scenarios 1, 2, 3, 17, 18, 23 by hand. Commit.

**Checkpoint**: US1 works on its own. Ask for approval before Phase 4.

---

## Phase 4: User Story 2 - Download a video with embedded information (Priority: P2)

**Goal**: Choose a quality and download a video with metadata, thumbnail and subtitles. Cancel at any time. One download at a time. Nothing is overwritten, nothing is left behind.

**Independent Test**: Quickstart scenarios 4, 5, 6, 7, 16, 22, 24.

### Core (test-first)

- [ ] T046 [US2] Write tests first in `src-tauri/src/core/files.rs`: job folder creation under the app temp folder, unique name selection `Name (1).ext` with exclusive reservation (FR-016), move into the destination, refusal of paths outside the job folder (`data-model.md` `DownloadRecord.file_path`), deletion of a job folder, and startup cleanup of leftover job folders. Confirm they fail.
- [ ] T047 [US2] Implement `src-tauri/src/core/files.rs` until T046 passes.
- [ ] T048 [P] [US2] Write tests first in `src-tauri/src/core/settings.rs`: default destination is the Windows Downloads folder, only absolute existing writable directories accepted, `destination_usable` computed, atomic write and `schema_version` (`data-model.md` `Settings.destination`, FR-015a; research R14). Confirm they fail.
- [ ] T049 [US2] Implement `src-tauri/src/core/settings.rs` until T048 passes.
- [ ] T050 [P] [US2] Write tests first in `src-tauri/src/core/records.rs`: add, list, atomic write, an unreadable file is renamed to `.bak` and the store starts empty with a flag, a record exists only with its file (`data-model.md` `DownloadRecord.file_path`). Confirm they fail.
- [ ] T051 [US2] Implement `src-tauri/src/core/records.rs` until T050 passes.
- [ ] T052 [US2] Write tests first in `src-tauri/src/core/service.rs` using a test double of the `Downloader` trait: one active job only (`busy`), request validation against the last preview (`data-model.md` `DownloadRequest.quality_id`), progress events, finish creates the record, cancel before the commit point discards the item, cancel after it keeps the item whole (research R25), a stall raises `stalled` after 60 s of silence (limit settable in tests) and "stop" ends the job as failed with cancel cleanup, cleanup of the job folder on cancel or failure (FR-017). Confirm they fail.
- [ ] T053 [US2] Implement `DownloadService` in `src-tauri/src/core/service.rs`: single owner of the active job, short critical sections, no lock held across an await, the stall watchdog paused while the state is Finishing, commit order reserve name, move, save record, emit event (research R24, R25), until T052 passes.

### Adapter (tests after)

- [ ] T054 [P] [US2] Extend `src-tauri/src/adapters/ytdlp/args.rs` with the video download builder (job folder paths, output template, embed metadata, thumbnail, subtitles with the language-code check, quality selector from `qualityId`) and table-driven tests; no option may come from the UI except through the allow-list.
- [ ] T055 [P] [US2] Extend `src-tauri/src/adapters/ytdlp/parse.rs` with tagged progress lines and the item-finished line, with tests.
- [ ] T056 [US2] Implement `download` in `src-tauri/src/adapters/ytdlp/mod.rs`: event stream, cancel handle that kills the tree and waits for exit, mapping to `ToolError`.
- [ ] T057 [US2] Add integration tests in `src-tauri/tests/download.rs` with the fakes: success with progress, cancel mid-download (no tool left), `grandchild` is killed, `network-loss`, `silent` triggers the stall question.

### IPC

- [ ] T058 [US2] Add the commands `start_download`, `cancel_download`, `stop_stalled`, `get_active_job`, `get_settings`, `set_destination`, `quit_app`, with the download event channel in `src-tauri/src/ipc/events.rs`, progress limited to about 4 per second, and the DTOs in `src-tauri/src/ipc/dto.rs`.
- [ ] T059 [US2] Create `src-tauri/src/ipc/window.rs`: intercept the close request, send `close-requested` when a job runs, and make `quit_app` cancel, wait for cleanup (bounded), then exit (FR-017a, research R16).
- [ ] T060 [US2] At startup in `src-tauri/src/lib.rs`: delete leftover job folders and check the destination; register the dialog plugin.
- [ ] T061 [P] [US2] Extend `src/ipc/client.ts` and `src/ipc/types.ts` for the new commands and the download channel.

### UI

- [ ] T062 [P] [US2] Create `src/features/download/Choices.tsx`: quality select with the best preselected, subtitle language checkboxes, remembered last choices, and the current destination with a change button using the native folder picker (FR-007a, FR-015a).
- [ ] T063 [P] [US2] Create `src/features/download/Progress.tsx`: percent, speed, time left, item x of n, an indeterminate "finishing" state, cancel button, and the info message after cancel (FR-013, FR-014).
- [ ] T064 [P] [US2] Create `src/features/download/StallDialog.tsx` (keep waiting or stop) and `src/features/shell/CloseConfirm.tsx`, both with the native `<dialog>` element, focus return and keyboard operation (FR-014a, FR-017a, FR-030, FR-031).
- [ ] T065 [US2] Reduce download events into the job mirror, resync with `get_active_job` after a reload, disable the download button with a reason while a job runs (FR-015), and show completion feedback with the saved file name and folder.
- [ ] T066 [US2] Write UI tests: reducer for job events, `Progress.test.tsx`, `StallDialog.test.tsx`, `CloseConfirm.test.tsx` (focus handling, keyboard).
- [ ] T067 [US2] Run the gates, then quickstart scenarios 4, 5, 6, 7, 16, 22, 24, 25 by hand. Check the process list for leftover tools. Commit.

**Checkpoint**: US1 and US2 work. This is the first usable app. Ask for approval before Phase 5.

---

## Phase 5: User Story 3 - Download audio only (Priority: P3)

**Goal**: Audio output in a chosen format with cover art, artist and title, including formats yt-dlp cannot produce (WMV).

**Independent Test**: Quickstart scenario 8, plus a WMV conversion.

- [ ] T068 [P] [US3] Write tests first in `src-tauri/src/core/formats.rs` for the format catalog: rows mp3, m4a, opus, flac, wav (audio) and wmv (converted), lookup by id, unknown id rejected (`data-model.md` `DownloadRequest.format_id`). Confirm they fail, then implement `src-tauri/src/core/formats.rs`.
- [ ] T069 [US3] Extend the validation in `src-tauri/src/core/service.rs` with tests first: audio mode needs a catalog `format_id`, video mode needs a `quality_id`.
- [ ] T070 [P] [US3] Extend `src-tauri/src/adapters/ytdlp/args.rs` with the audio builder (`-x`, `--audio-format` from the catalog, thumbnail embedding, the fixed "Artist - Title" parse option) and tests.
- [ ] T071 [P] [US3] Create `src-tauri/src/adapters/ytdlp/ffmpeg.rs` with `convert` (fixed codec options per catalog row, input and output inside the job folder) and integration tests in `src-tauri/tests/convert.rs` with `fake_ffmpeg` (success, fail, cancel during conversion discards the item).
- [ ] T072 [US3] Connect the convert step into the item-finished flow in `src-tauri/src/core/service.rs` before the commit point.
- [ ] T073 [P] [US3] Add the mode switch (video or audio) and the format select to `src/features/download/Choices.tsx`, hiding quality and subtitles in audio mode.
- [ ] T074 [US3] Write UI tests for the mode switch and format select in `src/features/download/Choices.test.tsx`.
- [ ] T075 [US3] Run the gates, then quickstart scenario 8 and a WMV download by hand. Commit.

**Checkpoint**: US1 to US3 work.

---

## Phase 6: User Story 4 - Edit metadata and manage earlier downloads (Priority: P4)

**Goal**: Edit metadata before a download or on an earlier download (as a new file), and list, open and remove earlier downloads.

**Independent Test**: Quickstart scenarios 9, 10, 11, 12, 21.

### Core (test-first)

- [ ] T076 [US4] Write tests first in `src-tauri/src/core/metadata.rs`: the fixed field list, 500-character limit, no control characters, year empty or four digits, only changed fields reported (`data-model.md` `MetadataSet.fields`). Confirm they fail, then implement `src-tauri/src/core/metadata.rs`.
- [ ] T077 [US4] Write tests first in `src-tauri/src/core/service.rs` for record operations: edit creates a new file and a new record and leaves the original untouched (FR-027); a missing file gives `not_found` (FR-028); removal with "keep file" removes only the entry; removal with "delete file" deletes only the recorded regular file and keeps file and entry when deletion fails; no operation accepts a path (`data-model.md` `DownloadRecord.file_path`, FR-029). Confirm they fail, then implement them.

### Adapter (tests after)

- [ ] T078 [P] [US4] Extend `src-tauri/src/adapters/ytdlp/ffmpeg.rs` with `read_metadata` (tag dump) and `rewrite_metadata` (stream copy, one `key=value` argument per changed field, output a new file), and integration tests with `fake_ffmpeg`.
- [ ] T079 [US4] Apply user-edited metadata in the download flow: after the tool finishes and before the commit point, run `rewrite_metadata` when `metadataChanges` is not empty (`src-tauri/src/core/service.rs`).

### IPC

- [ ] T080 [US4] Add the commands `list_records`, `get_record_metadata`, `edit_record_metadata`, `remove_record` to `src-tauri/src/ipc/commands.rs` with DTOs in `src-tauri/src/ipc/dto.rs` (`RecordDto` carries the file name only, never a path), and extend `src/ipc/client.ts` and `src/ipc/types.ts`.

### UI

- [ ] T081 [P] [US4] Create `src/features/metadata/MetadataDrawer.tsx`: lists the available fields with original and edited values, validation messages from the field rules, keyboard operable, used before download and for earlier downloads (FR-011).
- [ ] T082 [P] [US4] Create `src/features/history/RecordsDrawer.tsx`: list with idle and empty states, file-missing marking, actions edit and remove (FR-026, FR-028).
- [ ] T083 [P] [US4] Create `src/features/history/RemoveRecordDialog.tsx`: "keep file" preselected; choosing "delete file" shows a warning that the deletion is permanent and cannot be undone and needs a second confirmation (FR-029); native `<dialog>`.
- [ ] T084 [US4] Write UI tests: `MetadataDrawer.test.tsx`, `RecordsDrawer.test.tsx`, `RemoveRecordDialog.test.tsx` (default choice, two-step confirmation, focus return).
- [ ] T085 [US4] Run the gates, then quickstart scenarios 9, 10, 11, 12, 21 by hand. Commit.

**Checkpoint**: US1 to US4 work.

---

## Phase 7: User Story 5 - Download a playlist safely (Priority: P5)

**Goal**: A playlist asks for confirmation, can be limited to the single video, continues past failed items and reports them at the end.

**Independent Test**: Quickstart scenarios 13, 14, 15.

- [ ] T086 [P] [US5] Write tests first in `src-tauri/src/core/service.rs` for playlist behaviour: a failed item is skipped and the rest continue, the end summary lists failed items with reasons, a cancel keeps completed items and discards the current one, one set of choices applies to all items, metadata changes are rejected for playlists (`data-model.md` `DownloadRequest.metadata_changes`). Confirm they fail, then implement.
- [ ] T087 [P] [US5] Extend `src-tauri/src/adapters/ytdlp/parse.rs` and `args.rs`: parse the flat playlist listing into `PlaylistInfo` (`data-model.md` `MediaPreview.playlist`), choose `--yes-playlist` or `--no-playlist` explicitly, and use the single-video link form when requested. Tests included.
- [ ] T088 [US5] Add integration tests in `src-tauri/tests/playlist.rs` with `fake_ytdlp` `playlist-one-failure`: skip and continue, cancel midway.
- [ ] T089 [US5] Emit `itemFailed` and a `completed` event with failures from the service, and extend the IPC DTOs and `src/ipc/types.ts` accordingly.
- [ ] T090 [P] [US5] Create `src/features/download/PlaylistWarning.tsx`: warns that several videos will be downloaded, shows the item count, offers "only this video" and "all", and the default selection is stated in the dialog (FR-019, FR-020).
- [ ] T091 [P] [US5] Create `src/features/download/PlaylistSummary.tsx`: finished, failed items with reasons, counts, shown also after a cancel (FR-018a).
- [ ] T092 [US5] Hide metadata editing for playlists and apply one set of choices to all items in `src/features/download/Choices.tsx`; write UI tests for the warning and the summary.
- [ ] T093 [US5] Run the gates, then quickstart scenarios 13, 14, 15 by hand. Commit.

**Checkpoint**: US1 to US5 work.

---

## Phase 8: User Story 6 - Open a download from the browser (Priority: P6)

**Goal**: A `remora://open?url=...` link opens Remora on that media link and never starts a download.

**Independent Test**: Quickstart scenarios 19 and 20.

- [ ] T094 [US6] Write tests first in `src-tauri/src/ipc/deep_link.rs` for parsing: only host `open` and one `url` parameter, the inner link validated like pasted text (`data-model.md` `MediaLink.normalized`), overlong or odd text rejected, nothing here can start a download (FR-025). Confirm they fail, then implement.
- [ ] T095 [US6] Register `tauri-plugin-deep-link` and `tauri-plugin-single-instance` in `src-tauri/src/lib.rs`: a second launch forwards its link to the running window and brings it to front; emit the `link-received` event; an invalid link raises an `invalid_link` message.
- [ ] T096 [P] [US6] Add a listener for `link-received` in `src/App.tsx`: fill the input, inspect, replace any existing preview, do not interrupt a running download, ask before discarding unsaved metadata edits (spec US6, Edge Cases).
- [ ] T097 [US6] Write UI tests for the listener in `src/App.test.tsx`: preview replaced, running job untouched, no download started.
- [ ] T098 [US6] Verify scheme registration in `tauri dev` and in the built installer (research R10), including an uninstall check, and record the result in a decision record. Run the gates and quickstart scenarios 19 and 20. Commit.

**Checkpoint**: All six stories work.

---

## Phase 9: Polish & Cross-Cutting Concerns

**Purpose**: Contracts, accessibility, performance, documentation and the full quickstart.

- [ ] T099 [P] Add the contract drift guard: a Rust test in `src-tauri/tests/contract_fixtures.rs` writes one JSON sample per DTO to `specs/001-media-inspection/contracts/fixtures/`, and `src/ipc/contract.test.ts` type-checks those files against `src/ipc/types.ts` (research R11).
- [ ] T100 [P] Seed the decision records (constitution §9) from research.md in `docs/decisions/` (one page each: single port, per-layer errors, bundled tools, job folder cleanup, commit point, permanent deletion, LGPL ffmpeg).
- [ ] T101 Check reduced transparency in WebView2 (research R26). If the Windows setting is not reported, add the fallback chosen there and a decision record; then run quickstart scenario 26.
- [ ] T102 Keyboard and focus pass over every screen and dialog (FR-030, FR-031): tab order, focus return, no keyboard traps. Run quickstart scenario 25 and fix findings.
- [ ] T103 Measure SC-001 (preview in 5 s) with the real one-file yt-dlp, and SC-008 (UI stays responsive during progress with the blurred surfaces). If SC-001 fails, switch to the folder-style yt-dlp build behind the same path lookup and write a decision record (accepted risk).
- [ ] T104 Security audit against [contracts/ipc.md](contracts/ipc.md#capabilities-least-privilege): `capabilities/main.json` against the 13 commands, the CSP in a normal session, no shell, filesystem, HTTP or opener permission, error details contain no cookies, query strings or home folder.
- [ ] T105 Update `README.md` so the layout and run steps match the real structure, and update `.specify/memory/constitution.md` only if a rule changed (separate change, version bump).
- [ ] T106 Run the full [quickstart.md](quickstart.md) with the real tools: all 26 scenarios, the security spot checks and the visual checks. Record results and any yt-dlp or ffmpeg version in `src-tauri/binaries/MANIFEST.json`.
- [ ] T107 Final run of the gates and review of `checklists/desktop-ux-lifecycle.md` and `checklists/requirements.md`; report any unchecked item to the author.

---

## Dependencies & Execution Order

### Phase dependencies

- **Setup (Phase 1)**: none.
- **Foundational (Phase 2)**: needs Phase 1. Blocks every story.
- **US1 (Phase 3)**: needs Phase 2. Delivers the MVP preview.
- **US2 (Phase 4)**: needs Phase 2 and the inspection types from US1 (the request is validated against the last preview).
- **US3 (Phase 5)**: needs US2.
- **US4 (Phase 6)**: needs US2 (records) and uses US3's conversion path for format-aware editing.
- **US5 (Phase 7)**: needs US2; the link sanitizer is in US1.
- **US6 (Phase 8)**: needs US1 only (it just fills and inspects), so it can run any time after Phase 3.
- **Polish (Phase 9)**: after the stories wanted for release.

### Within each story

- Core tests first and failing, then implementation.
- Adapter before IPC, IPC before UI.
- Run the gates and commit at the end of each phase. The author approves before the next phase.

### Parallel opportunities

- Phase 1: T003, T006, T007, T008.
- Phase 2: T010, T012, T013, T014, T016, T019, T020, T023, T024, T025, T028, T029.
- Phase 3: T033, T034, T035, T036, then T041 and T042.
- Phase 4: T048 and T050 with T046; T054 and T055; T062, T063, T064.
- Phase 6: T081, T082, T083.
- Phase 7: T086, T087, T090, T091.

### Parallel example: User Story 1

```text
Task: "Create preview types in src-tauri/src/core/preview.rs"          (T033)
Task: "Inspect argument builder in src-tauri/src/adapters/ytdlp/args.rs" (T034)
Task: "Inspect JSON parser in src-tauri/src/adapters/ytdlp/parse.rs"     (T035)
Task: "Error classifier in src-tauri/src/adapters/ytdlp/classify.rs"     (T036)
```

---

## Implementation Strategy

### MVP first

1. Phase 1 and Phase 2.
2. Phase 3 (US1): link, validation, preview. Stop and validate by hand.
3. Phase 4 (US2): the first real download. This is the first release a friend can use.

### Incremental delivery

US3 (audio), US4 (metadata and history), US5 (playlists), US6 (browser link), each validated at its checkpoint. If scope must shrink, US4 to US6 can be moved to a later feature without breaking US1 to US3.

---

## Notes

- Every task names a file. Tasks that edit an existing file name it again; nothing is created twice.
- A task is done when its tests pass and the gates pass, not when the code compiles.
- Never test against real yt-dlp or ffmpeg in automated tests (constitution §7). The real tools are used only in the manual quickstart (T045, T067, T075, T085, T093, T098, T106).
- The review checklist `checklists/desktop-ux-lifecycle.md` is reviewer-owned. `/speckit-implement` reads it as a gate and does not tick it.

## Phase 10: Convergence

- [ ] T108 Launch the app once (`npm run tauri dev`) and confirm the glass shell renders under the strict CSP (no blocked styles or scripts, no console errors); relax only what is proven necessary per T004/T030 (partial)
- [ ] T109 Add the reduced-transparency fallback hook: set `data-reduce-transparency` on the root element when the WebView does not report `prefers-reduced-transparency`, per research R25 / FR-032 (partial)
- [ ] T110 Update `contracts/ipc.md` header: wire types live in `src/ipc/types.ts` and `src-tauri/src/ipc/` (no `dto.rs` exists yet), or create `dto.rs` when US1 needs it, per plan: IPC contract (partial)
