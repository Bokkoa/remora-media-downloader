# Constitution: Remora (Tauri + Rust)

Remora is a desktop app that downloads media by wrapping yt-dlp. Users are the author and a few friends. Windows only.

The author is learning Rust and desktop development while building it.

## 1. Decision Precedence

When rules conflict, the higher item wins.

1. Security invariants and Tauri capability boundaries
2. Correctness, memory safety, and explicit error handling
3. Domain invariants and data integrity
4. Code clarity, modularity, and minimal diffs
5. Performance and bundle-size optimizations

## 2. Architecture and Boundaries

- The backend uses **ports and adapters** in a single crate.
- The **core** holds the app's rules and imports neither Tauri nor yt-dlp.
- The **downloader is the only port** (trait). yt-dlp is one adapter behind it.
- Tauri commands connect the frontend to the core. Progress leaves the core as plain channels or return values.
- **Backend (`src-tauri/`)** owns filesystem access, OS integration, long-running I/O, and privileged state.
- **Frontend (`src/`)** renders the UI and calls Rust through typed `invoke` commands, channels, or events. It never duplicates privileged logic.

## 3. Security Invariants (Non-Negotiable)

- **Least-privilege capabilities:** scope permissions per window and command. Avoid broad filesystem, shell, or unrestricted HTTP grants.
- **Path and input validation:** canonicalize and validate user-supplied paths against allowed roots before reading or writing. Reject traversal attempts.
- **Secrets:** never hardcode tokens or ship private keys in frontend bundles or `tauri.conf.json`.
- **Webview hygiene:** keep the CSP strict. Treat all external, HTML, and Markdown content as untrusted, including video titles and descriptions.
- **Bundled tools:** yt-dlp and ffmpeg ship inside the installer. A newer version reaches users through a new release.
- **yt-dlp arguments:** Rust builds every argument from fixed choices and an allow-list of advanced options. Free-text arguments are not accepted. Each new option gets a risk review.
- Do not disable CSP, sandboxing, or capability checks to work around build or runtime errors.
- Do not expose raw shell execution or arbitrary file deletion to the frontend. The one allowed deletion is the file recorded for a download entry, after the user chooses "delete file" and confirms a warning that it is permanent. No deletion command may take a path from the frontend. The only path the frontend may send to Rust is the destination folder chosen with the native folder picker, and Rust validates it per the path rules above.
- Check that `capabilities/` and `tauri.conf.json` match any newly added commands.

## 4. Data Integrity

- Never overwrite an existing file. Rename the new one automatically.
- Temporary and partial files of a cancelled or failed download are deleted. Only complete files appear in the destination. An item counts as complete once its file is in the destination and its record is saved.

## 5. Error Handling

- Each layer has its own error enum: adapter errors map to core errors, which map to a serializable IPC error with a code and a message.
- The UI shows a readable message, with expandable details and a copy button.
- Error details must not expose tokens or cookies.
- There is no log file and no automatic error reporting.

## 6. Dependencies

- Write it yourself unless the problem is complex or security-sensitive.
- TODO: define "complex" with examples.

## 7. Testing

- **Core:** test-driven. Write the failing test first.
- **yt-dlp adapter:** test against a fake executable that mimics yt-dlp.
- **Adapters and UI:** test after implementation or manually.
- **Known gap:** no test detects changes in real yt-dlp behaviour.

## 8. Code Quality

- `clippy` warnings are errors.
- `unwrap()` and `expect()` are lint errors outside tests.
- `unsafe` is forbidden in project code.
- Any other exception to these lints needs a written reason.

## 9. Documentation

- Specs and plans record what is built and how.
- Short decision records capture each significant choice, the reason, and the rejected alternatives.
- Public items require doc comments, enforced by lint.

## 10. Performance

- The UI never freezes.
- Long tasks show progress and can be cancelled.
- Concurrent downloads are capped.

## 11. Workflow

- Follow Spec Kit order: specify, plan, tasks, implement.
- The author approves each step before the next one starts.
- Commit directly to `main`.
- All verification gates pass before every commit:
  - `cargo check --manifest-path src-tauri/Cargo.toml`
  - `cargo clippy --manifest-path src-tauri/Cargo.toml -- -D warnings`
  - `cargo fmt --manifest-path src-tauri/Cargo.toml --check`
  - `cargo test --manifest-path src-tauri/Cargo.toml`
  - Frontend typecheck, lint, and tests

## 12. Amendments

- Change this document only as a separate change, never inside feature work.
- Each amendment states its reason and raises the version number.

**Version:** 1.1.1 | **Ratified:** 2026-12-19 | **Amended:** 2026-12-23

**Amendment 1.1.1 reason:** the 1.1.0 wording "no command may take a path" was meant for deletion only and contradicted the destination-folder setting (found by `/speckit-analyze`, finding C1).

**Amendment 1.1.0 reason:** spec 001 clarifications: removal of partial files on cancel or failure (FR-017) and permanent deletion of a recorded file after confirmation (FR-029).
