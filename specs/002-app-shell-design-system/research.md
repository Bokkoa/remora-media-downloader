# Research: Application Shell and Design System

Decisions behind [plan.md](plan.md). Items marked **VERIFY** need a check on a real machine.

## R1. Where appearance and sidebar choices are stored

- **Decision**: the webview's local storage, two keys, read and written by one module (`preferences/storage.ts`).
- **Why**: the values are UI-only and not privileged (constitution §2). Reading is instant, so the theme can be applied before the first paint. No command, permission or new dependency.
- **Alternatives**: Rust-owned `settings.json` (spec 001): one file for all settings, but the first paint would wait on an async call and two commands and two permissions would be added. Cookies: no benefit.
- **Risk**: local storage is tied to the app's webview profile. A reinstall that clears app data resets the choices, which is acceptable (FR-020 covers it).
- **Status**: decided (plan decision 1).

## R2. Applying the theme before the first paint

- **Decision**: a classic (non-module) `public/theme-init.js`, loaded blocking in `<head>`. It reads the saved theme and sets `data-theme`. No saved value: it does nothing, and the CSS media query follows Windows.
- **Why**: the CSP forbids inline scripts, and a module script runs after the first paint can start. A same-origin classic script satisfies `script-src 'self'`.
- **Alternatives**: React-only (one wrong frame); relaxing the CSP (forbidden by §3).
- **VERIFY**: no visible flash in WebView2 on a cold start with the dark theme chosen while Windows is light.

## R3. Following the Windows setting

- **Decision**: mode *system* means no attribute. The existing daisyUI themes already carry the system-dark preference, so the browser handles first run and live changes with no code.
- **Why**: least code, and live updates work without a listener (FR-005a).
- **Consequence**: the switch needs the *effective* theme to show its state, so one small media-query listener is still used for display.
- **Follow Windows after a choice** (added on request): Settings has three options, Follow Windows, Light, Dark. Choosing Follow Windows removes the saved key and the attribute. The footer toggle only flips between light and dark, based on what is shown now.

## R4. Reduced transparency

- **Decision**: unchanged from spec 001 R26: media queries first, and the `data-reduce-transparency` fallback only if WebView2 does not report the setting. This feature performs the check (it is the first one to ship visible glass).
- **Fallback** if needed: one fixed `reg.exe query` for the Windows setting at startup, exposed as one startup flag. This would be the only possible new Rust-to-UI channel, and would go through plan review.
- **VERIFY**: toggle Windows Settings > Accessibility > Visual effects > Transparency effects while Remora runs.

## R5. No new dependencies

| Candidate | Verdict | Why |
|---|---|---|
| Router | No | Three fixed sections. A state value is simpler, and there are no URLs to share. |
| State library | No | The reducer from spec 001 is enough. |
| Icon library | No | About 8 simple icons as inline SVG. A library adds weight and bundle review. |
| Extra UI kit | No | daisyUI already covers buttons, toggles and layout. |
| Window-state plugin | Not by default | See R7 (decision 2). |
| Fonts | No | System font stack. No font files, so the CSP needs no change. |

## R6. Logo

- **Facts**: `public/logo.png`, 1254 x 1254, a pixel art fish (a remora) with a dark outline on a transparent background.
- **Spec link**: FR-009 now requires the outline to stay visible on both appearances, which this tile satisfies.
- **Problem 1, contrast**: the near-black outline vanishes on the dark theme (base colour `#0f172a`). **Decision**: show it on a light rounded tile in both themes. The tile is part of the logo, not a theme surface.
- **Problem 2, sharpness**: shrinking 1254 px to about 48 px smooths the pixels. **Decision**: derive a version at the art's true pixel grid (the blocks look like about 22 px, so about 57 x 57), and show it at whole-number scales with pixelated rendering. The large original stays as the source.
- **VERIFY**: the exact grid size. If the art was upscaled unevenly the grid cannot be recovered, and the fallback is a small export from you.
- **Also**: the window and installer icons already exist in `src-tauri/icons`; regenerating them from this art is out of scope.

## R7. Window placement

- **Decision**: own code. A pure function in `core/window_place.rs` decides whether a saved rectangle is usable on the current screens. `ipc/window_state.rs` reads `window.json` at startup, applies it, and writes it on close.
- **Why**: small, testable first (TDD), no dependency, no extra permissions, and a good Rust exercise.
- **Rule for "usable"**: at least a 100 x 50 px part of the title-bar area of the saved window lies on some screen. Otherwise centre at the default size.
- **Maximized**: save the normal (restored) rectangle and a maximized flag, so un-maximizing later goes back to a sensible size.
- **Alternatives**: the official plugin (more features than needed, one more dependency); no persistence (spec FR-007b requires it).
- **Status**: decided (plan decision 2).

## R8. Narrow windows

- **Decision**: below 900 px wide the sidebar collapses by itself. Minimum window width stays 760 px, so with a 72 px collapsed bar the content has at least 688 px.
- **Rule** (pure function): narrow gives collapsed, unless the user expanded it during this narrow spell; widening clears that; an automatic collapse never writes the saved choice.
- **Why 900**: the expanded sidebar is about 240 px, which leaves about 660 px of content at the threshold, enough for the spec 001 preview layout.

## R9. Design tokens and control states

- **Decision**: a small set in `index.css`: type scale (12, 14, 16, 20, 28 px), spacing on a 4 px step, radii (8 and 16 px), three surface levels (base, raised glass, overlay), one focus ring (existing).
- **States**: each control kind has one definition for resting, hover, focus, pressed and disabled. Disabled uses lower emphasis but keeps 3:1 for its boundary where it carries meaning; text in a disabled control is exempt from 4.5:1 by WCAG, but still readable.
- **Testing**: extend the contrast test with the new surfaces and state colours. Component tests check that states exist as distinct classes. Visual sameness across controls is a manual review (SC-007).
- **Display scale and text size**: layout uses relative units, with no fixed-height text boxes (FR-021).
