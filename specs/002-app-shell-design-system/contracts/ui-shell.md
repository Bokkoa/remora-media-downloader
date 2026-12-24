# Contract: Shell, preferences and window placement

There is **no new IPC command, event or capability** in this feature. Everything below is a contract inside the UI, or between the app and the storage it owns.

## Sections

Fixed order: `download`, `history`, `settings`. Startup section: `download`. Each section must render something meaningful in every state (FR-003, FR-017, FR-018); an empty render is a bug.

## Navigation (accessibility contract)

- Container: a `nav` labelled "Main".
- Each entry is a button with its label text. In the collapsed sidebar the label is hidden visually but kept as the accessible name, with a tooltip on hover and keyboard focus.
- Active entry: `aria-current="page"`, plus a visible marker that does not rely on colour alone.
- Tab order: logo (not focusable), the three entries, theme switch, collapse button, then the content area.
- One focus ring style everywhere (FR-014). No keyboard trap.

## Preference keys

| Key | Values | Writer |
|---|---|---|
| `remora.theme` | `light`, `dark`; absent = follow Windows | Footer toggle (light/dark), Settings (Follow Windows removes the key) |
| `remora.sidebar` | `expanded`, `collapsed`; absent = expanded | Collapse button only |

`public/theme-init.js` reads `remora.theme` only, must tolerate any value, and sets `data-theme` on the root element only for `light` or `dark`. It must not throw.

## Root element attributes

| Attribute | Meaning |
|---|---|
| `data-theme` | `remora-light` / `remora-dark` when the user chose; absent when following Windows |
| `data-reduce-transparency` | `true` only if the reduced-transparency fallback is in use (plan R4) |

## Window placement file

`window.json` in the app-data folder. Schema in [data-model.md](../data-model.md). Owned by Rust, never exposed to the UI. Written atomically on close.

## Component contracts

- `EmptyState({ title, reason, nextStep? })`: icon, title, reason, optional next step. Never an error style.
- `UnavailableState({ title, reason })`: icon, title, plain reason. Visually distinct from `EmptyState` and from errors (FR-018).
- `Logo({ collapsed })`: logo plus the name "Remora"; logo only when collapsed (FR-009).
- Every interactive component defines resting, hover, focus, pressed and disabled looks through shared styles, not per-component values (FR-013).

## Layout rules

- Window minimum: 760 x 560 (existing configuration).
- Sidebar widths: about 240 px expanded, 72 px collapsed.
- Content column has a maximum readable width of 960 px; extra space stays empty rather than stretching lines (US3 scenario 5).
- Narrow threshold: 900 px (plan R8).
