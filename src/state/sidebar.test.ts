import { describe, expect, it } from "vitest";
import { NARROW_BREAKPOINT_PX, NARROW_QUERY, effectiveCollapsed, toggleSidebar, type SidebarInput } from "./sidebar";

const wide = (saved: SidebarInput["saved"]): SidebarInput => ({ saved, narrow: false, manualExpandWhileNarrow: false });

describe("effectiveCollapsed", () => {
  it("follows the saved choice on a wide window", () => {
    expect(effectiveCollapsed(wide("expanded"))).toBe(false);
    expect(effectiveCollapsed(wide("collapsed"))).toBe(true);
  });

  it("collapses by itself when narrow, whatever was saved", () => {
    expect(effectiveCollapsed({ saved: "expanded", narrow: true, manualExpandWhileNarrow: false })).toBe(true);
    expect(effectiveCollapsed({ saved: "collapsed", narrow: true, manualExpandWhileNarrow: false })).toBe(true);
  });

  it("stays expanded while narrow if the user expanded it by hand", () => {
    expect(effectiveCollapsed({ saved: "collapsed", narrow: true, manualExpandWhileNarrow: true })).toBe(false);
  });

  it("ignores a leftover manual expand once the window is wide again", () => {
    expect(effectiveCollapsed({ saved: "collapsed", narrow: false, manualExpandWhileNarrow: true })).toBe(true);
  });
});

describe("toggleSidebar", () => {
  it("flips and persists the saved choice on a wide window", () => {
    expect(toggleSidebar(wide("expanded"))).toEqual({ saved: "collapsed", manualExpandWhileNarrow: false, persist: true });
    expect(toggleSidebar(wide("collapsed"))).toEqual({ saved: "expanded", manualExpandWhileNarrow: false, persist: true });
  });

  it("only flips the manual override on a narrow window and never persists", () => {
    const narrow: SidebarInput = { saved: "expanded", narrow: true, manualExpandWhileNarrow: false };
    const expanded = toggleSidebar(narrow);
    expect(expanded).toEqual({ saved: "expanded", manualExpandWhileNarrow: true, persist: false });
    const collapsedAgain = toggleSidebar({ ...narrow, manualExpandWhileNarrow: true });
    expect(collapsedAgain).toEqual({ saved: "expanded", manualExpandWhileNarrow: false, persist: false });
  });
});

describe("breakpoint", () => {
  it("is 900 px: the query matches widths up to 899 px", () => {
    expect(NARROW_BREAKPOINT_PX).toBe(900);
    expect(NARROW_QUERY).toBe("(max-width: 899px)");
  });
});
