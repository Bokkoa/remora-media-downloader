import { describe, expect, it } from "vitest";
import { createInitialState, initialState, reducer } from "./reducer";

describe("reducer toasts", () => {
  it("adds a toast with a fresh id", () => {
    const a = reducer(initialState, { type: "toast/show", kind: "info", message: "one" });
    const b = reducer(a, { type: "toast/show", kind: "error", message: "two" });
    expect(b.toasts.map((t) => [t.id, t.message])).toEqual([[1, "one"], [2, "two"]]);
  });

  it("dismisses only the chosen toast", () => {
    let s = reducer(initialState, { type: "toast/show", kind: "info", message: "one" });
    s = reducer(s, { type: "toast/show", kind: "info", message: "two" });
    s = reducer(s, { type: "toast/dismiss", id: 1 });
    expect(s.toasts.map((t) => t.message)).toEqual(["two"]);
  });

  it("never reuses an id after a dismiss", () => {
    let s = reducer(initialState, { type: "toast/show", kind: "info", message: "one" });
    s = reducer(s, { type: "toast/dismiss", id: 1 });
    s = reducer(s, { type: "toast/show", kind: "info", message: "two" });
    expect(s.toasts[0].id).toBe(2);
  });
});

describe("reducer shell state", () => {
  it("starts on the Download section", () => {
    expect(initialState.activeSection).toBe("download");
  });

  it("selects a section", () => {
    expect(reducer(initialState, { type: "section/select", section: "history" }).activeSection).toBe("history");
  });

  it("sets the appearance mode", () => {
    expect(reducer(initialState, { type: "theme/set", mode: "dark" }).themeMode).toBe("dark");
    const back = reducer({ ...initialState, themeMode: "dark" }, { type: "theme/set", mode: "system" });
    expect(back.themeMode).toBe("system");
  });

  it("builds the starting state from saved preferences", () => {
    const s = createInitialState({ theme: "light", sidebar: "collapsed" });
    expect([s.themeMode, s.sidebarSaved, s.activeSection]).toEqual(["light", "collapsed", "download"]);
  });

  it("flips the saved sidebar choice on a wide window", () => {
    const s = reducer(initialState, { type: "sidebar/toggle" });
    expect(s.sidebarSaved).toBe("collapsed");
    expect(reducer(s, { type: "sidebar/toggle" }).sidebarSaved).toBe("expanded");
  });

  it("only flips the manual override on a narrow window, leaving the saved choice alone", () => {
    const narrow = reducer(initialState, { type: "window/narrow", narrow: true });
    const s = reducer(narrow, { type: "sidebar/toggle" });
    expect(s.sidebarSaved).toBe("expanded");
    expect(s.manualExpandWhileNarrow).toBe(true);
  });

  it("clears the manual override when the window crosses the breakpoint again", () => {
    let s = reducer(initialState, { type: "window/narrow", narrow: true });
    s = reducer(s, { type: "sidebar/toggle" });
    s = reducer(s, { type: "window/narrow", narrow: false });
    expect(s.manualExpandWhileNarrow).toBe(false);
  });

  it("ignores a narrow event that changes nothing", () => {
    expect(reducer(initialState, { type: "window/narrow", narrow: false })).toBe(initialState);
  });
});
