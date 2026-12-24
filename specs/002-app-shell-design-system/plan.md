# Implementation Plan: Application Shell and Design System

**Branch**: `002-app-shell-design-system` | **Date**: 2026-12-23 | **Spec**: [spec.md](./spec.md)

Supporting files: [research.md](research.md) · [data-model.md](data-model.md) · [contracts/ui-shell.md](contracts/ui-shell.md) · [quickstart.md](quickstart.md)

## Summary

Replace the temporary starter screen with the real Remora shell: a sidebar with three sections (Download, History, Settings), a light/dark switch, a collapsible and self-collapsing sidebar, window placement that survives restarts, the pixel art logo, and shared empty and unavailable states. The visual rules, themes and checks from spec 001 Phase 2 are **reused and extended**, not rebuilt.

Almost all of it is frontend. The only Rust work is remembering the window's size and position, because only Rust can place the window before it is shown.

```text
 Window placed by Rust before it is shown (saved size/position, checked against screens)
        |
 index.html --> theme-init.js (blocking, tiny) sets the saved theme before first paint
        |
 React:  AppProvider
          ├─ Sidebar (logo, 3 nav entries, theme switch, collapse button)
          └─ Section view (Download | History | Settings) -> placeholder / empty / unavailable states
 Preferences (theme, sidebar) live in the webview's own storage, read and written by one small module.
```

- **No new IPC commands, no new capabilities, no new dependencies.**
- Section switching is plain state, not a router: three fixed sections do not justify one (constitution §6).
- Anything the user typed lives in app state, not inside a screen, so switching sections loses nothing (FR-019).

## Technical Context

**Language/Version**: TypeScript (strict), React 19; Rust (edition 2024) for window placement only

**Primary Dependencies**: none new. Existing: Tailwind CSS 4, daisyUI 5, Tauri 2. Icons are small hand-written inline SVGs. See [research R5](research.md#r5-no-new-dependencies).

**Storage**: appearance and sidebar choice in the webview's local storage (two keys). Window placement in one JSON file `window.json` in the app-data folder, written atomically.

**Testing**: Vitest (reducer, preference parsing, sidebar rule, contrast, component tests with Testing Library); `cargo test` for the window-placement geometry (written first, TDD)

**Target Platform**: Windows 11, x64

**Project Type**: desktop app (Tauri)

**Performance Goals**: theme, section and sidebar changes fully shown in under 200 ms (SC-002); no flash of the other theme at startup

**Constraints**: strict CSP unchanged (no inline script or style); WCAG contrast 4.5:1 text, 3:1 large text and control boundaries (FR-015); keyboard-only use; solid surfaces and no motion when Windows asks (FR-016); no new capability grants

**Scale/Scope**: 3 sections, 1 window, 2 preference keys, 1 small Rust file plus one pure function

No unresolved NEEDS CLARIFICATION. All decisions are recorded under [Decisions](#decisions-made-by-you).

## Constitution Check

*GATE before research and again after design.*

| Rule | Plan | Result |
|---|---|---|
| §1 precedence | No security surface added; accessibility and clarity beat visual flourish | Pass |
| §2 ports and adapters; frontend holds no privileged logic | Window geometry rules are a pure function in `core/`; the Tauri calls live in `ipc/`. Appearance and sidebar are not privileged: the UI owns them | Pass |
| §3 least privilege, strict CSP | No new command or permission. `theme-init.js` is a same-origin file, so `script-src 'self'` still holds. No `unsafe-inline` added | Pass |
| §3 path validation | The window file path comes from Rust's app-data folder, never from the UI. Nothing in the UI sends a path | Pass |
| §3 untrusted content | Only fixed app text is shown in this feature | Pass |
| §4 never overwrite | `window.json` is rewritten atomically (temp file, then replace). It is app state, not a user file | Pass |
| §5 errors | Unreadable preferences give a dismissible notice with defaults (FR-020). Window file errors fall back silently (decision 3) | Pass |
| §6 write it yourself | No router, state, icon, UI-kit or window-state dependency. Each rejected in R5 | Pass |
| §7 TDD for core; UI and adapters after | Geometry function test first. UI tests after the code | Pass |
| §8 lints | Same lints; the new Rust file has doc comments and no `unwrap` | Pass |
| §9 decision records | R1 to R9 | Pass |
| §10 UI never freezes | All changes are synchronous state updates; file write on close only | Pass |
| §11 gates | Same list; quickstart repeats it | Pass |

**Gate result**: passes. Re-check after design: unchanged.

## Complexity Tracking

No constitution violations. Two choices add small cost on purpose:

| Choice | Why | Simpler alternative rejected because |
|---|---|---|
| Own window-placement code (about 80 lines) instead of the official window-state plugin | You are learning Rust; a plugin adds a dependency and its permissions for one small job; the off-screen rule in FR-007b is easy to test as a pure function | The plugin does more than needed and the off-screen case would still need checking. You chose own code (decision 2). |
| A blocking `theme-init.js` file besides the React code | Applies the saved theme before the first paint (FR-005, SC-002) under a CSP that forbids inline scripts | Applying the theme in React only shows one frame of the wrong theme |

## Project Structure

### Documentation (this feature)

```text
specs/002-app-shell-design-system/
├── plan.md              # this file
├── research.md          # decisions R1..R9
├── data-model.md        # preferences, sections, window placement
├── quickstart.md        # manual and automated checks
├── contracts/ui-shell.md
└── tasks.md             # created later by /speckit-tasks
```

### Source Code (repository root)

```text
public/
├── logo.png                 # existing art (1254 x 1254)
├── logo-native.png          # NEW: the art at its true pixel grid (see R6)
└── theme-init.js            # NEW: ~15 lines, applies saved theme before first paint

index.html                   # loads theme-init.js as a blocking script in <head>

src/
├── App.tsx                  # REPLACED: shell layout (sidebar + section view)
├── sections.ts              # NEW: fixed list of the 3 sections (name, icon, status)
├── preferences/
│   ├── storage.ts           # NEW: the only code that touches local storage; parses and validates
│   └── storage.test.ts
├── state/
│   ├── reducer.ts           # EXTENDED: activeSection, theme, sidebar slices
│   ├── sidebar.ts           # NEW: pure rule for effective collapsed state (FR-006, FR-007a)
│   └── *.test.ts
├── features/shell/
│   ├── Sidebar.tsx          # logo, nav, footer (theme switch, collapse button)
│   ├── NavItem.tsx
│   ├── ThemeSwitch.tsx
│   ├── SectionView.tsx      # picks the section's view
│   ├── DownloadView.tsx     # placeholder now; spec 001 fills it
│   ├── HistoryView.tsx      # empty state now
│   ├── SettingsView.tsx     # appearance control plus an unavailable destination-folder entry; spec 001 makes it work
│   └── Toasts.tsx           # existing, reused for the "preferences reset" notice
├── components/
│   ├── Logo.tsx             # NEW
│   ├── EmptyState.tsx       # NEW
│   ├── UnavailableState.tsx # NEW
│   ├── icons.tsx            # NEW: inline SVG icons
│   └── glass/Glass.tsx      # existing
└── styles/index.css         # EXTENDED: type scale, spacing, control states, layout tokens

src-tauri/src/
├── core/window_place.rs     # NEW: pure geometry (is the saved window on a screen?). TDD.
├── core/store.rs            # NEW (shared with spec 001): atomic JSON write helper
├── ipc/window_state.rs      # NEW: reads/writes window.json, applies to the window, saves on close
└── lib.rs                   # setup hook calls ipc::window_state
```

**Structure Decision**: extend the existing single-crate Rust layout and the existing `src/` layout from spec 001. New frontend code goes in `features/shell` and `components`. The Rust geometry rule is in `core/`, the Tauri calls in `ipc/`, as the constitution requires.

## Design

### Sections and navigation (FR-001 to FR-003, FR-008, FR-014, FR-019)

- `sections.ts` holds the three entries: id, label, icon, order, and `status` (`available` or `unavailable`). The order is fixed. Download is active at startup.
- The sidebar is a `<nav aria-label="Main">` with real buttons. The active one has `aria-current="page"` and a visible marker that does not rely on colour alone (a bar plus a filled background).
- Active section is part of app state. Each section reads its own slice of state, so leaving and returning loses nothing.
- Until spec 001's screens exist, the views show: Download, an **unavailable** state ("Downloading is coming in the next release"); History, an **empty** state ("No downloads yet"); Settings, the appearance control plus a "Destination folder" entry shown as unavailable ("available with downloads").

### Appearance (FR-004, FR-005, FR-005a)

- Three modes: *system* (follow Windows, the default), `light`, `dark`. Settings offers all three; the footer switch is a two-state toggle.
- Unset: no `data-theme` attribute. The existing themes already follow the system setting through the CSS media query, including live changes.
- Light or dark: `data-theme` is set on the root element. The footer toggle flips the *effective* appearance and stores the result as a chosen mode. Settings can set the mode back to system. Both read the same state, so they always show the same appearance.
- `theme-init.js` runs before the first paint, reads the saved value and sets `data-theme`. If the value is missing or invalid it does nothing.

### Sidebar (FR-006, FR-007a)

- Two inputs: the saved choice (`expanded` or `collapsed`) and whether the window is narrower than 900 px (a media-query listener).
- The pure rule in `state/sidebar.ts` returns the effective state. Narrow means collapsed, unless the user expanded it by hand during this narrow spell. Widening the window clears that manual expand. An automatic collapse never writes to storage.
- Window minimum width is 760 px (existing config). The collapsed bar is 72 px, so content always has at least 688 px.

### Window placement (FR-007, FR-007b)

- At startup Rust reads `window.json`, asks the window for the connected screens, and applies size, position and maximized state only if the saved rectangle overlaps a screen enough to be grabbed. Otherwise it keeps the default size and centres the window.
- On close Rust writes the current placement. A maximized window saves its restored (not maximized) size plus a maximized flag.
- All of this runs in the setup hook and the close event. **No command is exposed to the UI.**

### Branding (FR-009)

- The art has a dark outline and a transparent background. On the dark theme the outline nearly disappears, so the logo sits on a light rounded tile in both themes (R6).
- Pixel art must not be smoothed. It is shown from a version at its true pixel grid, scaled by whole numbers, with pixelated rendering.

### Design system (FR-010 to FR-016)

- Tokens, not one-off values: a type scale (5 sizes), a spacing scale (4 px steps), 2 corner radii, 3 surface levels, 1 focus ring. Defined once in `index.css`.
- Controls (button, switch, nav item, input) get one definition each of resting, hover, focus, pressed and disabled. A test helper renders each state and checks contrast against the theme.
- Glass is allowed on the sidebar and cards. Text always sits on a fill opaque enough to pass 4.5:1 in both themes (existing contrast test, extended with the new surfaces).
- Windows high-contrast themes (FR-016a) are handled with the forced-colors media query: system colours, no gradients or transparency, borders and focus ring kept visible. Needs its own manual check and a quickstart scenario.
- Reduced transparency and motion keep the Phase 2 media-query rules. R26 of spec 001 has an open check that this feature must now perform (R4).

### Empty and unavailable states (FR-017, FR-018)

- `EmptyState`: icon, title, reason, optional next step. `UnavailableState`: same shape, a different icon and colour family (neutral/info, never the error red), and wording that says "not available yet" or "not possible right now".
- Both use text plus icon, never colour alone.

### Preferences failure (FR-020)

- `storage.ts` validates every value it reads. Anything invalid is dropped, defaults apply, and the reducer queues one toast: "Your preferences were reset." It is dismissible and does not block anything.

## Testing Strategy

| Area | How | When |
|---|---|---|
| Window geometry rule (`core/window_place.rs`) | `cargo test`, plain cases: fully on screen, partly on screen, off-screen, screen removed, tiny overlap | **Before** the code |
| Sidebar rule, preference parsing, reducer | Vitest, pure functions | After (constitution §7) |
| Contrast of every theme pair, surface and control state | Vitest, extended helper | After |
| Navigation, theme switch, collapse, notice | Testing Library component tests | After |
| Window file read/write and close hook | Manual (quickstart) | After |
| Layout at min size, scale 125%/150%, text size | Manual (quickstart) | After |

## Error Handling Strategy

- Preferences: invalid or unreadable values give defaults plus one notice (FR-020).
- Window file: missing, unreadable or invalid means default size, centred, no message (decision 3).
- No IPC errors are added.

## Decisions (made by you)

All three were decided on 2026-12-23:

1. **Appearance and sidebar choices**: the webview's local storage (R1).
2. **Window placement**: own code, not the plugin (R7).
3. **Unreadable `window.json`**: no notice, silent defaults. FR-020 applies to appearance and sidebar only, and the spec says so.

Also added on request: a **Follow Windows** option in Settings, so the user can return to following the OS after choosing (R3).

## Risks and checks (VERIFY)

- **Logo size.** At 1254 px the art would blur when shrunk to a sidebar size. The plan needs the true pixel grid of the art (looks like about 57 x 57 blocks). If it cannot be recovered cleanly, a hand-exported small version is needed from you.
- **Reduced transparency.** Whether WebView2 reports Windows "Transparency effects" through the media query is still unverified (spec 001, R26). This feature makes the check and picks the fallback if needed.
- **Window placement on mixed-scale screens.** Saved sizes are in physical pixels; moving between 100% and 150% screens needs a manual check.
