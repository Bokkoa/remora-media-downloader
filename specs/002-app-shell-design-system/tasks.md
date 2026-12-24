---

description: "Task list for Application Shell and Design System (Remora)"
---

# Tasks: Application Shell and Design System

**Input**: Design documents from `specs/002-app-shell-design-system/`

**Prerequisites**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md), [data-model.md](data-model.md), [contracts/ui-shell.md](contracts/ui-shell.md), [quickstart.md](quickstart.md). Spec 001 Phases 1 and 2 are done and reused.

**Tests**: Constitution §7. The one Rust rule (window geometry) is test-first: write the test, run it, see it **fail**, then implement. Frontend and Tauri-hook tests are written after the code. Window file handling and appearance at the OS level are manual (quickstart).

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
- **[Story]**: US1 to US4, from spec.md
- Field constraints are cited as `data-model.md` + `Entity.field` instead of repeated here
- Rust paths are under `src-tauri/`, UI paths under `src/`
- Task numbers restart at T001 in this file; they are not the same as the numbers in spec 001's `tasks.md`

---

## Phase 1: Setup

**Purpose**: Small prerequisites in the existing project.

- [X] T001 Extend `src/test/setup.ts` with a controllable `window.matchMedia` stub (width and `prefers-color-scheme` can be set per test and listeners fire on change) so shell tests can simulate narrow windows and OS appearance
- [X] T002 [P] Create empty module skeletons with doc comments: `src-tauri/src/core/window_place.rs` (declared in `core/mod.rs`) and `src-tauri/src/ipc/window_state.rs` (declared in `ipc/mod.rs`); run `cargo check` and `cargo clippy -- -D warnings` clean

**Checkpoint**: existing gates still pass; nothing visible changes.

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: The shared pieces every story uses: design tokens, control states, section list, state slices, preference reading, and the two state components. No story starts before this phase is done.

- [X] T003 Extend `src/styles/index.css` with the design tokens from plan R9: type scale (12, 14, 16, 20, 28 px), 4 px spacing step, two radii (8 and 16 px), three surface levels (base, raised glass, overlay; glass fill at least 70% opaque and blur at most 20 px, FR-011), and layout widths (sidebar about 240 px expanded, 72 px collapsed, content text width at most 960 px, FR-012); use relative units so text size and scale changes do not clip (FR-010, FR-021)
- [X] T004 Define in `src/styles/index.css` one resting, hover, focus (existing ring), pressed and disabled style per control kind used in this release: button, nav item, toggle switch, choice group; disabled text is exempt from 4.5:1 but the boundary keeps 3:1 and the look differs from enabled (FR-013, FR-015, spec Clarifications)
- [X] T005 [P] Create `src/components/icons.tsx` with small hand-written inline SVG icons: download, history, settings, sidebar collapse/expand, sun, moon, info, empty-box (no icon library, plan R5)
- [X] T006 [P] Create `src/sections.ts`: the fixed ordered list `download`, `history`, `settings` with label, icon and status per [contracts/ui-shell.md](contracts/ui-shell.md); the allowed values are those of `data-model.md` + `Section.id` (download, history, settings) and `data-model.md` + `Section.status` (available, unavailable) (FR-001)
- [X] T007 [P] Create `src/components/EmptyState.tsx` and `src/components/UnavailableState.tsx` per the component contracts: icon, title, reason, optional next step; unavailable uses a neutral/info look and never the error colour; both use icon plus text (FR-017, FR-018)
- [X] T008 Extend `src/test/contrast.test.ts` (or a sibling test) so every new surface level and every control state colour is checked: 4.5:1 for text in enabled states, 3:1 for control boundaries including disabled, in both themes (FR-015, SC-003)
- [X] T009 Extend `src/state/reducer.ts` with slices and actions for `activeSection` (default `download`), appearance mode (`system`, `light`, `dark`), saved sidebar choice, `narrow` flag and `manualExpandWhileNarrow`; add reducer tests to `src/state/reducer.test.ts`
- [X] T010 Create `src/preferences/storage.ts`, the only code touching local storage: read and write `remora.theme` and `remora.sidebar`, validate values, drop invalid ones and report that a reset happened (see data-model.md `Appearance preference.remora.theme` and `Layout preference.remora.sidebar`; FR-020); tolerate storage that throws; add `src/preferences/storage.test.ts` covering missing, valid, invalid and throwing storage
- [X] T011 [P] Create `src/state/sidebar.ts`: the pure rule that returns the effective collapsed state from the saved choice, `narrow` and `manualExpandWhileNarrow` (narrow gives collapsed unless expanded by hand during this narrow spell; widening clears it; an automatic collapse never changes the saved choice; FR-006, FR-007a); add `src/state/sidebar.test.ts` covering each combination and the width threshold crossing

**Checkpoint**: run the gates. Tokens, states, sections, preferences and the sidebar rule exist and are tested. The app still shows the Phase 2 starter screen.

---

## Phase 3: User Story 1 - Move between the main sections (Priority: P1) 🎯 MVP

**Goal**: A sidebar with the three sections, the active one marked, and every section showing something meaningful. This replaces the starter screen.

**Independent Test**: Quickstart scenarios 1, 2, 3 and 18.

- [X] T012 [P] [US1] Create `src/features/shell/NavItem.tsx`: a button with the section label as its accessible name, icon, `aria-current="page"` when active, and a marker that does not rely on colour alone; in the collapsed form the label is visually hidden but remains the accessible name and shows as a tooltip on hover and on keyboard focus (FR-001, FR-006, FR-014)
- [X] T013 [US1] Create `src/features/shell/Sidebar.tsx`: a `nav` labelled "Main" listing the three sections in order from `src/sections.ts`, with a placeholder footer area and the wordmark "Remora" (the logo image is added in US4); Tab order per [contracts/ui-shell.md](contracts/ui-shell.md) (FR-001, FR-008, FR-014)
- [X] T014 [P] [US1] Create `src/features/shell/DownloadView.tsx` showing `UnavailableState` ("Downloading arrives with the next release", plain reason, FR-018) and `src/features/shell/HistoryView.tsx` showing `EmptyState` ("No downloads yet" with why and what to do next, FR-017)
- [X] T015 [P] [US1] Create `src/features/shell/SettingsView.tsx` with a heading and the "Destination folder" entry shown as `UnavailableState` with the reason "available with downloads" (FR-003a); the appearance control is added in US2
- [X] T016 [US1] Create `src/features/shell/SectionView.tsx` choosing the view from the active section; section content reads its own slice of app state so switching loses nothing (FR-002, FR-003, FR-019)
- [X] T017 [US1] Replace `src/App.tsx` with the shell layout (sidebar + content area with the maximum readable width) inside `AppProvider`, keep `Toasts`, remove the starter panel; on startup load preferences with `src/preferences/storage.ts` into the reducer and queue the "Your preferences were reset" toast once if a reset happened (FR-020, FR-022)
- [X] T018 [US1] Component tests in `src/features/shell/Shell.test.tsx`: starts on Download; selecting each section changes content and moves `aria-current`; no section renders empty; keyboard Tab and Enter reach and activate every entry; a value typed in a test field survives a section switch (FR-002, FR-003, FR-014, FR-019)
- [ ] T019 [US1] Run the gates, then manual quickstart scenarios 1, 2, 3 and 18 with `npm run tauri dev`; confirm no CSP errors in the console (closes the check from spec 001 T030 and its convergence T108)

**Checkpoint**: Story 1 works alone. The shell is usable, in the light theme or whatever Windows is set to.

---

## Phase 4: User Story 2 - Choose a light or dark appearance (Priority: P2)

**Goal**: Follow Windows by default, a light/dark toggle in the footer, a three-option choice in Settings, remembered between runs, applied before the first paint.

**Independent Test**: Quickstart scenarios 4, 5, 6, 6b and 12.

- [ ] T020 [US2] Create `src/preferences/theme.ts`: apply the appearance mode to the root element (`system` removes `data-theme`; `light` and `dark` set it); expose the effective appearance by listening to the OS preference; write only through `src/preferences/storage.ts` (`system` removes the key; see data-model.md `Appearance preference.remora.theme`; FR-004, FR-005, FR-005a); add `src/preferences/theme.test.ts` using the matchMedia stub from T001, covering OS changes while in `system` and no change while `light` or `dark`
- [ ] T021 [P] [US2] Create `public/theme-init.js`: a classic script of about 15 lines that reads `remora.theme`, sets `data-theme` only for `light` or `dark`, never throws on any value; load it as a blocking script in `<head>` of `index.html` (no inline script, CSP unchanged; plan R2); add `src/preferences/theme-init.test.ts` that runs the file against valid, invalid and throwing storage
- [ ] T022 [US2] Create `src/features/shell/ThemeSwitch.tsx`: a light/dark toggle for the sidebar footer, visible when collapsed, that flips the effective appearance and stores the result as a chosen mode; wire it into `src/features/shell/Sidebar.tsx` (FR-004)
- [ ] T023 [US2] Add the three-option choice (Follow Windows, Light, Dark) to `src/features/shell/SettingsView.tsx`, reachable and changeable by keyboard; both controls read the same state so they always show the same appearance (FR-004, FR-005a)
- [ ] T024 [US2] Component tests in `src/features/shell/Theme.test.tsx`: footer toggle and Settings agree after each change; Follow Windows returns to the OS appearance at once; an invalid saved value gives defaults plus one dismissible notice (FR-004, FR-005a, FR-020)
- [ ] T025 [US2] Run the gates, then manual quickstart scenarios 4, 5, 6, 6b and 12; confirm no flash of the other theme on a cold start with dark chosen while Windows is light (plan R2 VERIFY, SC-002)

**Checkpoint**: Story 2 works with Stories 1. Appearance survives restarts.

---

## Phase 5: User Story 3 - Collapse the sidebar and resize the window (Priority: P3)

**Goal**: Collapse and expand by hand, automatic collapse below 900 px, a working minimum size, and window placement that survives restarts.

**Independent Test**: Quickstart scenarios 7, 8, 9, 10, 11 and 13.

- [ ] T026 [US3] Add the collapse/expand button to the footer in `src/features/shell/Sidebar.tsx` that changes and saves the sidebar choice via `src/preferences/storage.ts` (see data-model.md `Layout preference.remora.sidebar`); labels hide and only the logo-ready icon column remains when collapsed (FR-006)
- [ ] T027 [US3] Wire the 900 px threshold in the shell: a media-query listener sets `narrow` in app state; the layout uses the effective state from `src/state/sidebar.ts`; an automatic collapse never writes storage (FR-007a)
- [ ] T028 [US3] Layout work in `src/styles/index.css` and `src/App.tsx`: sidebar widths, a content column with a readable maximum width, nothing clipped, overlapped or unreachable from 760 × 560 up to full screen, and at 100%, 125% and 150% scale and larger Windows text size (FR-007, FR-021)
- [ ] T029 [US3] Component tests in `src/features/shell/Sidebar.test.tsx`: manual collapse persists; narrowing collapses without saving; manual expand while narrow holds until the window widens; widening restores the saved choice (FR-006, FR-007a)
- [ ] T030 [P] [US3] **Test first.** Write failing tests in `src-tauri/src/core/window_place.rs` for the geometry rule: a saved rectangle is usable only if at least about 100 × 50 px of its title bar lies on a connected screen; cases: fully on screen, partly on screen, title bar off screen, screen removed, tiny overlap, multiple screens, saved size smaller than the minimum 760 × 560 (clamped), maximized flag kept. Show the tests failing (FR-007b)
- [ ] T031 [US3] Implement the pure function and its types in `src-tauri/src/core/window_place.rs` (screen rectangles in, a placement or "centre at default size" out) until the tests pass; no Tauri import, doc comments on every public item (constitution §2, §8)
- [ ] T032 [US3] Implement `src-tauri/src/ipc/window_state.rs`: read `window.json` from the app-data folder resolved by the Tauri layer, writing through one shared atomic JSON write helper in `src-tauri/src/core/store.rs` (create it here with its own tests if spec 001 has not yet; spec 001's settings and records stores reuse it, no second copy), ask the window for its screens, apply the placement through the core function; when the window actually closes (after any confirmation that spec 001 adds in FR-017a; a cancelled close saves nothing) write the normal (not maximized) rectangle plus the maximized flag atomically (see data-model.md `Window placement.x`, `Window placement.y`, `Window placement.width`, `Window placement.height`, `Window placement.maximized`, `Window placement.version`); a missing, unreadable or invalid file means default size, centred, no message; no `unwrap` or `expect`; errors map through the existing error layers (FR-007b)
- [ ] T033 [US3] Call `ipc::window_state` from the setup hook and the window close event in `src-tauri/src/lib.rs`; set the window to start hidden in `src-tauri/tauri.conf.json` and show it after placement on every path, including every failure, so the window can never stay hidden; keep the minimum size 760 × 560 and make no CSP or capability change (FR-007, FR-007b)
- [ ] T034 [US3] Unit tests for the file read and write in `src-tauri/src/ipc/window_state.rs` and for the shared helper in `src-tauri/src/core/store.rs` using `tempfile` (valid, missing, corrupt, version mismatch, atomic replace, no partial file left on failure); no Tauri window needed for these
- [ ] T035 [US3] Run the gates, then manual quickstart scenarios 7 to 11 and 13, including unplugging a second screen and moving between screens of different scale (plan risk)

**Checkpoint**: Story 3 works with Stories 1 and 2.

---

## Phase 6: User Story 4 - Recognize Remora and understand each state (Priority: P4)

**Goal**: The pixel art logo, accessibility modes (reduced transparency and motion, high contrast), and a final consistency review.

**Independent Test**: Quickstart scenarios 14, 15, 15b, 16 and 17.

- [ ] T036 [US4] Derive `public/logo-native.png` from `public/logo.png` at the art's true pixel grid (plan R6: about 57 × 57 blocks, to be confirmed by measuring); record the grid size and method in `research.md` R6. **If the grid cannot be recovered cleanly, stop and ask the author for a small export** (FR-009)
- [ ] T037 [US4] Create `src/components/Logo.tsx`: the native-grid image on a light rounded tile in both themes, shown at whole-number scales with pixelated rendering, with the name "Remora" beside it and the logo alone when `collapsed`; keep an accessible name; if the image fails to load, the name still shows; use it in `src/features/shell/Sidebar.tsx` (FR-008, FR-009)
- [ ] T038 [US4] Perform the reduced-transparency check from spec 001 R26 and plan R4 with Windows "Transparency effects" turned off and on while Remora runs; record the result in `research.md` R4 (this also satisfies spec 001's convergence T109). Add the fixed fallback (`data-reduce-transparency`, read once at startup) **only if** the media query is not reported (FR-016)
- [ ] T039 [US4] Add the high-contrast handling in `src/styles/index.css` with the forced-colors media query: system colours for text, backgrounds, borders and the focus ring, no gradients or transparency, the active marker and the five control states still distinguishable (FR-016a)
- [ ] T040 [US4] Review every control and screen against the design tokens and state styles; fix any two controls of the same kind that differ; extend `src/features/shell/Shell.test.tsx` with checks that the empty state and unavailable state differ in icon, wording and colour family and are not error-styled and that each section's primary content and action stand out from secondary information (FR-010, FR-012, FR-013, FR-017, FR-018, SC-007)
- [ ] T041 [US4] Run the gates, then manual quickstart scenarios 14, 15, 15b, 16 and 17 (reduced transparency, animation off, high contrast on and toggled while running, control states, logo on both themes at 100% and 150%)

**Checkpoint**: all four stories work together.

---

## Phase 7: Polish and Cross-Cutting Concerns

- [ ] T042 Run the full quickstart (scenarios 1 to 18) and record the result under a short "Results" note in `quickstart.md`
- [ ] T043 Update spec 001 (append only; do not renumber): add a note at the top of `specs/001-media-inspection/tasks.md` that its Phase 2 starter screen task is replaced by this feature and that its user-story screens go into `DownloadView`, `HistoryView` and `SettingsView`; and a note in its Convergence phase that T108 (CSP check at runtime) and T109 (reduced-transparency fallback) are done by this feature's T019 and T038
- [ ] T044 [P] Check requirements traceability: every FR and SC in `spec.md` maps to a task above or a manual scenario; add anything missing as a new task at the end of this file
- [ ] T045 Final gate run: all gates, plus `npm run build`; confirm `capabilities/` and `tauri.conf.json` have no new permission and the CSP is unchanged (constitution §3)

---

## Dependencies and Execution Order

- **Phase 1 then Phase 2** must finish first. T001 is needed by all later UI tests.
- **US1 (Phase 3)** needs Phase 2. It is the MVP.
- **US2 (Phase 4)** needs US1 (footer and Settings exist).
- **US3 (Phase 5)** needs US1. The Rust tasks (T030 to T034) do not depend on any frontend task and may start after Phase 1.
- **US4 (Phase 6)** needs US1 (Sidebar) and benefits from US2 (both themes). T038 and T039 may start any time after T004.
- **Polish (Phase 7)** last.
- Spec 001's Phase 3 (US1 screens) starts only after this feature's Phase 3 checkpoint, so those screens are placed in the shell once.

Within a phase: tests marked "test first" (T030) before their implementation (T031); components before the views that use them; run the gates at the end of every phase.

### Parallel opportunities

- Phase 1: T002 beside T001.
- Phase 2: T005, T006, T007 and T011 are independent files and can run together.
- US1: T012, T014 and T015 together.
- US3: T030 to T034 (Rust) in parallel with T026 to T029 (frontend).
- US2: T021 beside T020.

## Implementation Strategy

- **MVP**: Phases 1 to 3. A working shell with navigation and honest placeholders, ready for spec 001's screens.
- **Then** US2 (appearance), US3 (sidebar and window), US4 (logo and accessibility modes), approving each phase before the next.
- **Risks to watch**: logo grid recovery (T036), reduced-transparency reporting (T038), window never hidden on failure (T033), moving between screens of different scale (T035).
- **Open review items**: unticked items in `checklists/shell-quality.md` (for example CHK013 logo outline on dark, CHK016 toggle behavior under Follow Windows, CHK025 closing while minimized, CHK026 screen unplugged while running) are handled by task wording where possible and otherwise need `/speckit-clarify`.
