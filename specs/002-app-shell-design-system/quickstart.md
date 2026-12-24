# Quickstart: validating the shell

Prerequisites: Windows 11, Node and Rust installed, dependencies installed (`npm install`). Spec references are to [spec.md](spec.md).

## Automated gates (before every commit, constitution §11)

```text
cargo check --manifest-path src-tauri/Cargo.toml
cargo clippy --manifest-path src-tauri/Cargo.toml -- -D warnings
cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo test --manifest-path src-tauri/Cargo.toml
npm run typecheck
npm run lint
npm run test
npm run build
```

Automated checks that belong to this feature: window geometry cases; sidebar rule; preference parsing and the reset notice; reducer; contrast for every theme pair, surface and control state; navigation and switch component tests.

## Manual scenarios (run with `npm run tauri dev`)

| # | Scenario | Expected | Spec |
|---|---|---|---|
| 1 | Start the app | Sidebar visible, Download active, logo and name shown | FR-001, 008, 009 |
| 2 | Click each section | Content changes, active marker moves, none is blank | FR-002, 003, SC-006 |
| 3 | Move through the sidebar with Tab and Enter only | Same result as the mouse; focus always visible | FR-014, SC-004 |
| 4 | Switch theme from the footer, then from Settings | Whole window changes at once; both controls agree | FR-004 |
| 5 | Close and reopen after choosing dark while Windows is light | Dark from the first frame, no flash | FR-005, SC-002 |
| 6 | Fresh profile; change the Windows light/dark setting while running | App follows until a choice is made; after a choice it stays | FR-005a |
| 6b | After choosing dark, pick Follow Windows in Settings | Appearance matches Windows at once and follows later changes; footer toggle still flips light/dark | FR-004, FR-005a |
| 7 | Collapse the sidebar, restart | Still collapsed | FR-006 |
| 8 | Narrow the window below 900 px | Sidebar collapses by itself; expand by hand works; widening restores the saved state | FR-007a |
| 9 | Shrink to the minimum, then maximize | Nothing clipped or overlapped at any size | FR-007, SC-005 |
| 10 | Resize and move the window, close, reopen | Same size and place; maximized state kept | FR-007b |
| 11 | Close on a second screen, unplug it, reopen | Opens centred at default size on the remaining screen | FR-007b |
| 12 | Corrupt `remora.theme` (dev tools) and reload | Defaults, one dismissible notice, app usable | FR-020 |
| 13 | Windows display scale 100%, 125%, 150%; larger text size | No clipping or overlap | FR-021, SC-005 |
| 14 | Windows: transparency effects off | Solid surfaces, all readable (plan R4 check) | FR-016, SC-008 |
| 15 | Windows: animation effects off | No animation | FR-016 |
| 15b | Windows high-contrast theme on (and toggled while running) | System colours; nothing lost: active marker, control states and focus all visible | FR-016a, SC-008 |
| 16 | Hover, focus, press and disable a button, switch and nav entry | Distinct states, same look for same kind | FR-013, SC-007 |
| 17 | View the logo in both themes at 100% and 150% | Sharp, outline visible, pixels not smoothed | FR-009 |
| 18 | Open History and Download | Empty state and unavailable state are clearly different, neither looks like an error | FR-017, 018 |
| 19 | Ask the author and two friends to say which section is active and open another, unaided, with a stopwatch | Each takes under 5 seconds | SC-001 |
