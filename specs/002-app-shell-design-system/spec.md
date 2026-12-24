# Feature Specification: Application Shell and Design System

**Feature Branch**: `002-app-shell-design-system`

**Created**: 2026-12-23

**Status**: Draft

**Input**: User description: "Create a new feature specification for the Remora Application Shell and Design System: navigation between main sections, dark and light themes, consistent controls, resizable layout, active-section indication, branding with the existing pixel art logo, empty and unavailable states, collapsible sidebar, consistent typography and spacing, subtle glassmorphism, accessible contrast and keyboard navigation. Out of scope: downloading, metadata extraction, queue management, external tools, browser integration."

## Clarifications

### Session 2026-12-23

- Q: On first run, which appearance? → A: Follow the Windows light/dark setting until the user chooses; the user's choice then wins.
- Q: Which main sections does the sidebar list? → A: Three, in this order: Download (paste a link and preview), History (earlier downloads), Settings (destination folder, appearance).
- Q: Can the user go back to following Windows after choosing? → A: Yes. Settings offers three options: Follow Windows, Light, Dark. The footer switch only toggles light and dark.
- Q: Where does the light/dark switch live? → A: A switch in the sidebar footer, visible in every section and in the collapsed sidebar, plus the same choice in Settings.
- Q: If saved preferences can't be read at startup, does Remora tell the user? → A: Yes. It opens with defaults and shows a short, dismissible notice that preferences were reset.
- Q: Must disabled control text meet 4.5:1? → A: No. Disabled text is exempt, but the control's boundary keeps at least 3:1 and it is visibly different from the enabled state.
- Q: What does Settings show in this release? → A: The appearance choice, plus a "Destination folder" entry shown as unavailable with the reason "available with downloads".
- Q: What are the collapse width and the minimum window size? → A: The sidebar collapses by itself below 900 px window width; the minimum window size is 760 × 560 px.
- Q: When is a saved window position restored? → A: Only if at least about 100 × 50 px of the window's title bar is on a connected screen; otherwise Remora opens centered at the default size.
- Q: Are Windows high-contrast themes in scope? → A: Yes. With a high-contrast theme on, Remora uses the system colours and every function stays usable.
- Q: Review-checklist gaps (tab order, collapsed names, marker, logo fallback, toggle under Follow Windows, preference reset cases, minimized close, scale change while running, content width, SC-001 trials, text size, screen readers)? → A: Resolved by the wording now in FR-001, FR-006, FR-004, FR-005, FR-007b, FR-009, FR-010, FR-012, FR-014, FR-018, FR-020, FR-021, SC-001, SC-005 and Assumptions. Content width 960 px; SC-001 uses 3 testers; screen readers not required but names and current-page marker kept.
- Q: What happens to the sidebar when the window gets narrow? → A: Below a set window width the sidebar collapses by itself; the user can still expand it by hand.
- Q: Does Remora remember the window's size and position? → A: Yes: size, position and maximized state are restored on the next start; if the saved place is off-screen, it opens centered at the default size.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Move between the main sections (Priority: P1)

The user opens Remora and sees a sidebar listing the main sections. The section they are in is clearly marked. Choosing another section shows it at once. Sections that are not built yet still open, and show a clear placeholder instead of a blank or broken screen.

**Why this priority**: The shell is the frame every present and future feature lives in. Without navigation, no other part of the design system can be seen or used.

**Independent Test**: Open Remora, move through every section using the mouse and then using only the keyboard, and check that the active section is always identifiable and no screen is blank.

**Acceptance Scenarios**:

1. **Given** Remora has just started, **When** the main window appears, **Then** the sidebar is visible, one section is shown as active, and that section's content is displayed.
2. **Given** any section is active, **When** the user selects a different section, **Then** the new section's content replaces the old one and the active marker moves to the new section.
3. **Given** a section whose feature is not available yet, **When** the user opens it, **Then** a placeholder explains what the section will be for and that it is not available yet.
4. **Given** the user uses only the keyboard, **When** they move through the sidebar and activate an entry, **Then** they reach the same result as with the mouse, and the focused entry is always clearly visible.

---

### User Story 2 - Choose a light or dark appearance (Priority: P2)

The user can switch Remora between a light and a dark appearance at any time, or set it to follow the Windows setting. The choice applies to the whole app immediately and is still in place the next time Remora starts.

**Why this priority**: Appearance is a visible, personal preference and a core part of the visual identity, but the app is usable without it.

**Independent Test**: Switch theme from any section, confirm every visible element changes, close and reopen Remora, and confirm the choice was kept.

**Acceptance Scenarios**:

1. **Given** the light appearance is active, **When** the user switches to dark, **Then** the whole window changes at once, with no part left in the old appearance.
2. **Given** the user chose an appearance, **When** Remora is closed and opened again, **Then** the same appearance is shown from the first frame, without a flash of the other one.
3. **Given** either appearance, **When** any text is shown on any surface, **Then** it stays readable at the required contrast level.
5. **Given** the user chose Light or Dark earlier, **When** they choose Follow Windows in Settings, **Then** the appearance matches the Windows setting at once and keeps following it.
4. **Given** the user has never chosen an appearance, **When** Remora starts, **Then** it shows the appearance matching the Windows light or dark setting; once the user chooses one, that choice is used from then on, even if the Windows setting differs.

---

### User Story 3 - Collapse the sidebar and resize the window (Priority: P3)

The user can collapse the sidebar to give content more room, and expand it again. The window can be resized from its minimum size up to full screen without clipped, overlapping or unreachable content.

**Why this priority**: It improves comfort and fit on different screens, but the app is fully usable with a fixed sidebar and window.

**Independent Test**: Collapse and expand the sidebar in every section, then resize the window from the smallest allowed size to maximized and check that all content stays reachable.

**Acceptance Scenarios**:

1. **Given** the sidebar is expanded, **When** the user collapses it, **Then** only a compact form remains, every section is still reachable and identifiable, and the content area grows.
2. **Given** the sidebar is collapsed, **When** the user expands it, **Then** labels return and the active section stays marked.
3. **Given** the user collapsed the sidebar, **When** Remora is closed and opened again, **Then** the sidebar is in the same state.
4. **Given** the window is made smaller, **When** it reaches the minimum size, **Then** it stops shrinking, and nothing is cut off, overlapped or made unreachable at that size.
5. **Given** the window is made larger or maximized, **When** content is shown, **Then** it uses the space sensibly and does not stretch into unreadable line lengths.

---

### User Story 4 - Recognize Remora and understand each state (Priority: P4)

Remora's pixel art logo and name identify the app in the window, and all screens share one look: the same type scale, spacing, surfaces and controls. When a section has nothing to show, or something is unavailable, the user sees a clear explanation of why and what they can do, never a blank area.

**Why this priority**: It completes the identity and removes confusion in edge states. It builds on the shell and themes already working.

**Independent Test**: Review every section and control in both appearances against the design rules, and trigger each empty and unavailable state.

**Acceptance Scenarios**:

1. **Given** Remora is open, **When** the user looks at the sidebar, **Then** the pixel art logo and the name "Remora" are visible; in the collapsed sidebar the logo alone remains.
2. **Given** a section has no content yet (for example, no earlier items), **When** it is shown, **Then** an empty state explains why it is empty and what the user can do next.
3. **Given** a section or action is unavailable (not built yet, or temporarily not possible), **When** the user meets it, **Then** it is shown as unavailable with a plain reason, and it is not mistaken for an error.
4. **Given** any interactive control, **When** the user hovers, focuses, presses or finds it disabled, **Then** each state looks different from the others and looks the same for every control of that kind.
5. **Given** the user has asked Windows for reduced transparency or reduced motion, **When** Remora is shown, **Then** surfaces are solid and motion is removed, and nothing is lost in readability or function.

---

### Edge Cases

- The window is narrowed below 900 px: the sidebar collapses by itself, and widening it again restores the user's saved sidebar state. At the minimum size the content area must never shrink to an unusable width.
- The user changes the Windows light/dark setting while Remora is open: if no appearance was chosen in Remora, the app follows the change; if one was chosen, it stays as chosen.
- The window is moved to a screen with a different scale (display zoom), or the screen it was saved on is no longer connected.
- The Windows text size is increased: text must not be clipped or overlap.
- A label, such as a section name or empty-state message, is much longer than expected.
- A Windows high-contrast theme is switched on or off while Remora is open: the appearance follows at once.
- The user switches theme or collapses the sidebar repeatedly and quickly.
- The saved appearance or sidebar choice cannot be read at startup: Remora falls back to defaults, opens, and shows a dismissible notice that preferences were reset.
- The pixel art logo is shown at a small size or on a different background: it must stay sharp and recognizable in both appearances.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Remora MUST show a persistent navigation area listing exactly three main sections, in this fixed order: Download, History and Settings, with the active section clearly marked by a visible bar or shape plus fill, never by colour alone. Download is the section shown at startup.
- **FR-002**: Selecting a section MUST show its content without restarting or reloading the app, and MUST move the active marker to it.
- **FR-003a**: In this release Settings MUST show the appearance choice (FR-004) and a "Destination folder" entry marked unavailable, with the plain reason that it is available with downloads (FR-018).
- **FR-003**: Every section MUST open to something meaningful. A section whose feature is not yet available MUST show a placeholder stating its purpose and that it is not available yet.
- **FR-004**: The user MUST be able to switch between a light and a dark appearance from within the app at any time, using a light/dark switch in the sidebar footer that is visible in every section, also when the sidebar is collapsed. Settings MUST offer three options: Follow Windows, Light and Dark. The footer switch changes to the opposite of the appearance shown now; while Follow Windows is active, using it turns the setting into a chosen Light or Dark. Both controls MUST always show the same appearance, and the whole window MUST change together.
- **FR-005a**: Until the user chooses Light or Dark, Remora MUST follow the Windows light or dark setting, including when it changes while the app is open. Choosing Follow Windows in Settings MUST return to this behavior at any time.
- **FR-005**: Remora MUST remember the chosen appearance and show it from the first displayed frame of the next start, without showing the other appearance first (checked by eye, see SC-002).
- **FR-006**: The user MUST be able to collapse and expand the navigation area. In the collapsed form every section MUST stay reachable and recognizable: each entry keeps its name for keyboard and assistive use and shows it as a tooltip on hover and on keyboard focus. Remora MUST remember the choice.
- **FR-007a**: Below a window width of 900 px the sidebar MUST collapse by itself so content keeps enough room. The user MUST still be able to expand it by hand; that manual choice lasts until the window width changes across 900 px again. An automatic collapse MUST NOT overwrite the user's saved sidebar preference.
- **FR-007b**: Remora MUST remember the window's size, position and maximized state and restore them at the next start. The saved position MUST be restored only if at least about 100 × 50 px of the window's title bar is on a connected screen; otherwise it MUST open centered at the default size. Closing the window while minimized saves its last normal size and position, and the next start opens normal, not minimized.
- **FR-007**: The window MUST have a minimum size of 760 × 560 px. At every size from the minimum to full screen, no content may be clipped, overlap or become unreachable.
- **FR-008**: The navigation area, the logo and the name MUST remain visible in every section, so the user always knows where they are.
- **FR-009**: Remora's existing pixel art logo and name MUST appear in the navigation area, with the logo alone shown when it is collapsed. The logo MUST stay sharp and recognizable at the sizes used, in both appearances: pixels are never smoothed (shown at whole-number scales only), and its dark outline MUST stay visible on both the light and the dark appearance. If the image cannot be loaded, the name "Remora" MUST still be shown.
- **FR-010**: All screens MUST share one set of visual rules: type scale, spacing, corner shapes, surfaces and control styles (defined in plan R9), so that equal things look equal everywhere.
- **FR-011**: Surfaces MAY use a subtle transparent, frosted look: the fill at least 70% opaque and the blur at most 20 px. Text MUST NOT depend on what is behind such a surface to stay readable.
- **FR-012**: The visual hierarchy MUST make the primary content and the primary action of each section stand out from secondary information (see the type scale and surface levels in plan R9). Content text lines never exceed 960 px in width.
- **FR-013**: Every interactive control MUST have distinct, consistent resting, hover, focus, pressed and disabled states. A disabled control MUST not look like an enabled one.
- **FR-014**: Every function MUST be usable with the keyboard alone, in this order: the three sections, the footer theme switch, the collapse button, then the content area. Keyboard focus MUST always be clearly visible, with one focus style across the app.
- **FR-015**: Normal text MUST have at least 4.5:1 contrast with its background, and larger text and control boundaries at least 3:1, in both appearances and in every enabled control state. Text of a disabled control is exempt from the 4.5:1 rule, but its boundary MUST keep at least 3:1 and it MUST be visibly different from the enabled state.
- **FR-016a**: When a Windows high-contrast theme is on, Remora MUST use the system's colours for text, backgrounds, borders and focus indicators, drop decorative effects such as transparency and gradients, and keep every function usable, including the active-section marker and the difference between control states.
- **FR-016**: When Windows is set to reduce transparency, Remora MUST use solid surfaces. When it is set to reduce motion, Remora MUST remove or shorten animation. In both cases nothing may become unreadable or unusable.
- **FR-017**: Every section that can have no content MUST show an empty state saying why it is empty and, where possible, what the user can do next.
- **FR-018**: Unavailable features or actions MUST be shown as unavailable with a plain-language reason, and MUST be visibly different from errors and from empty states: an unavailable state uses an information icon and the wording "not available yet" or "not possible right now"; an empty state uses an empty-box icon and the wording "nothing here yet".
- **FR-019**: Switching sections, theme or sidebar state MUST feel immediate and MUST NOT lose what the user has typed or selected in other sections.
- **FR-020**: If the saved appearance or sidebar preference cannot be read at startup (an invalid value, or storage that is unavailable; an absent value is a normal first run and shows no notice, also after the user's data was cleared), Remora MUST open with defaults and show a short, dismissible notice that preferences were reset. The notice MUST NOT block use.
- **FR-021**: The main window MUST keep working correctly when the Windows display scale or text size changes, including while Remora is running or when a screen is removed. The window stays usable, and nothing is saved until it closes.
- **FR-022**: The first release of this feature MUST include the shell, sections and shared visual rules only. It MUST NOT include downloading, metadata extraction, queue management, external tool integration or browser integration.

### Key Entities

- **Section**: A top-level area of the app. Has a name, an icon, an order, and a status (available or not yet available).
- **Appearance preference**: Follow Windows (the default), Light or Dark, kept between runs. While it is Follow Windows, the Windows setting applies.
- **Layout preference**: Whether the navigation area is collapsed or expanded, kept between runs.
- **Window placement**: The window's size, position and maximized state, kept between runs. If it cannot be read, Remora silently opens at the default size, centered, with no notice.
- **Empty or unavailable state**: A message with a reason and, where possible, a suggested next step, shown in place of missing content.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: A new user can identify which section is active, and move to any other section, in under 5 seconds without instructions, for all of 3 testers (the author and two friends).
- **SC-002**: Switching theme, section or sidebar state shows the full result in under 200 ms, with no flash of the previous appearance.
- **SC-003**: 100% of text and control boundaries in both appearances meet the required contrast levels.
- **SC-004**: Every function in the shell can be reached and operated with the keyboard alone, and the focused element is visible at every step.
- **SC-005**: At every window size from the minimum to maximized, at 100%, 125% and 150% display scale, and at Windows text size 100% and 150%, no content is clipped, overlapped or unreachable.
- **SC-006**: 100% of sections show a meaningful placeholder, empty or unavailable state; none is ever blank.
- **SC-007**: In a review of all screens, no two controls of the same kind differ in look or state behavior.
- **SC-008**: With reduced transparency, reduced motion or a Windows high-contrast theme on, no screen loses readability or function.

## Assumptions

- Remora runs on Windows 11 only, as set out for the whole product; the shell follows Windows conventions for window behavior, scaling, and accessibility settings.
- The pixel art logo already exists in the project (`public/logo.png`, confirmed by the author); this feature places it in the shell and does not redraw it.
- Settings holds the appearance choice and, for the downloading feature, the destination folder. In this release the folder entry is shown as unavailable. The appearance switch is also in the sidebar footer, as a two-state light/dark toggle; both controls always show the same appearance and change the same single preference.
- Sections whose features are not built yet (all three, until the media inspection feature lands) show placeholders or empty states.
- Appearance and sidebar choices are kept on the user's computer only; nothing is sent anywhere.
- Screen-reader support is not a requirement of this release (as in the media inspection feature), but controls keep readable names and the active section is exposed as the current page, because this costs almost nothing.
- The shell builds on the accessibility rules already agreed for Remora (keyboard use, visible focus, 4.5:1 contrast, reduced transparency and motion), and extends them.
- This feature replaces only the temporary starter screen (title, one panel and the message area) made during the first build. The visual rules, themes and checks already in place are reused and extended, not rebuilt. It does not change any download behavior.
- This feature is built before the screens of the media inspection feature (spec 001, user story 1 onward), so those screens are placed in the shell once and not moved later.
