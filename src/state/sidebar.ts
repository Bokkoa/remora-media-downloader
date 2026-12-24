/** The user's saved sidebar choice (data-model.md `Layout preference.remora.sidebar`). */
export type SidebarChoice = "expanded" | "collapsed";

/** Window width below which the sidebar collapses by itself (FR-007a). */
export const NARROW_BREAKPOINT_PX = 900;

/** The media query that is true while the window is narrow. */
export const NARROW_QUERY = `(max-width: ${NARROW_BREAKPOINT_PX - 1}px)`;

export interface SidebarInput {
  /** What the user saved. Only a deliberate user action on a wide window changes it. */
  saved: SidebarChoice;
  /** The window is narrower than the breakpoint. */
  narrow: boolean;
  /** The user expanded the sidebar by hand during the current narrow spell. */
  manualExpandWhileNarrow: boolean;
}

/** Whether the sidebar is shown collapsed right now (FR-006, FR-007a). */
export function effectiveCollapsed({ saved, narrow, manualExpandWhileNarrow }: SidebarInput): boolean {
  if (narrow) return !manualExpandWhileNarrow;
  return saved === "collapsed";
}

export interface SidebarToggleResult {
  saved: SidebarChoice;
  manualExpandWhileNarrow: boolean;
  /** True when the result must be written to storage (a deliberate choice on a wide window). */
  persist: boolean;
}

/**
 * What happens when the user presses the collapse/expand button.
 * Wide: the saved choice flips and is persisted. Narrow: only the temporary manual
 * override flips, and nothing is persisted (FR-007a).
 */
export function toggleSidebar(input: SidebarInput): SidebarToggleResult {
  if (input.narrow) {
    return {
      saved: input.saved,
      manualExpandWhileNarrow: !input.manualExpandWhileNarrow,
      persist: false,
    };
  }
  return {
    saved: input.saved === "collapsed" ? "expanded" : "collapsed",
    manualExpandWhileNarrow: false,
    persist: true,
  };
}
