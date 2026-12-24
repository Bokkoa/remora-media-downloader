# Data Model: Application Shell and Design System

Small by design. Nothing here is a database; there are two preference keys, one fixed list, and one file.

## Section (fixed list, in code, not stored)

| Field | Notes |
|---|---|
| `id` | `download`, `history`, `settings` |
| `label` | Shown in the sidebar and as the view heading |
| `icon` | One inline SVG per section |
| `order` | 1, 2, 3: fixed (FR-001) |
| `status` | `available` or `unavailable`. All three views show a placeholder or empty state until spec 001 fills them |

The active section is in app state only. It is not saved: Remora always starts on Download (FR-001).

## Appearance preference (local storage key `remora.theme`)

| Value | Meaning |
|---|---|
| key absent | Mode *system*: follow Windows (FR-005a). Settings > Follow Windows removes the key |
| `"light"` / `"dark"` | The user's choice |
| anything else | Invalid: dropped, defaults apply, one notice (FR-020) |

## Layout preference (local storage key `remora.sidebar`)

| Value | Meaning |
|---|---|
| key absent | Default: `expanded` |
| `"expanded"` / `"collapsed"` | The user's saved choice |
| anything else | Invalid: dropped, defaults apply, one notice (FR-020) |

Only a deliberate user action writes this key. An automatic collapse in a narrow window does not (FR-007a).

Derived, not stored: `narrow` (window under 900 px), `manualExpandWhileNarrow` (cleared when the window widens), and the effective collapsed state.

## Window placement (file `window.json` in the app-data folder)

| Field | Notes |
|---|---|
| `version` | 1 |
| `x`, `y` | Position of the normal (not maximized) window, physical pixels |
| `width`, `height` | Size of the normal window, physical pixels |
| `maximized` | Whether to restore maximized |

Rules (FR-007b, plan R7):
- Written atomically on close; never read by the UI.
- Missing, unreadable or invalid file: default size, centred, no message.
- Rectangle not usable on any current screen: default size, centred. The file is overwritten at the next close.
- Size is clamped to the window's minimum (760 x 560).

## Notice

One toast, "Your preferences were reset.", queued at most once per start, when `remora.theme` or `remora.sidebar` holds an invalid value. Dismissible; does not block use.
