import { describe, expect, it } from "vitest";
import { SIDEBAR_KEY, THEME_KEY, loadPreferences, saveSidebar, saveTheme } from "./storage";

/** A minimal in-memory Storage. */
function memory(initial: Record<string, string> = {}): Storage {
  const data = new Map(Object.entries(initial));
  return {
    get length() {
      return data.size;
    },
    clear: () => data.clear(),
    getItem: (k) => data.get(k) ?? null,
    key: (i) => [...data.keys()][i] ?? null,
    removeItem: (k) => void data.delete(k),
    setItem: (k, v) => void data.set(k, v),
  };
}

function throwing(): Storage {
  const fail = () => {
    throw new Error("storage unavailable");
  };
  return { length: 0, clear: fail, getItem: fail, key: fail, removeItem: fail, setItem: fail };
}

describe("loadPreferences", () => {
  it("treats missing values as a normal first run: defaults, no notice", () => {
    expect(loadPreferences(memory())).toEqual({ theme: "system", sidebar: "expanded", reset: false });
  });

  it("reads valid saved values", () => {
    const s = memory({ [THEME_KEY]: "dark", [SIDEBAR_KEY]: "collapsed" });
    expect(loadPreferences(s)).toEqual({ theme: "dark", sidebar: "collapsed", reset: false });
  });

  it("drops an invalid theme, keeps a valid sidebar, and asks for the notice", () => {
    const s = memory({ [THEME_KEY]: "purple", [SIDEBAR_KEY]: "collapsed" });
    expect(loadPreferences(s)).toEqual({ theme: "system", sidebar: "collapsed", reset: true });
  });

  it("drops an invalid sidebar value and asks for the notice", () => {
    const s = memory({ [SIDEBAR_KEY]: "wide" });
    expect(loadPreferences(s)).toEqual({ theme: "system", sidebar: "expanded", reset: true });
  });

  it("falls back to defaults with the notice when storage throws", () => {
    expect(loadPreferences(throwing())).toEqual({ theme: "system", sidebar: "expanded", reset: true });
  });

  it("falls back to defaults with the notice when there is no storage at all", () => {
    expect(loadPreferences(null)).toEqual({ theme: "system", sidebar: "expanded", reset: true });
  });
});

describe("saving", () => {
  it("saves light and dark, and removes the key for system", () => {
    const s = memory();
    expect(saveTheme("dark", s)).toBe(true);
    expect(s.getItem(THEME_KEY)).toBe("dark");
    expect(saveTheme("system", s)).toBe(true);
    expect(s.getItem(THEME_KEY)).toBeNull();
  });

  it("saves the sidebar choice", () => {
    const s = memory();
    expect(saveSidebar("collapsed", s)).toBe(true);
    expect(s.getItem(SIDEBAR_KEY)).toBe("collapsed");
  });

  it("reports failure instead of throwing", () => {
    expect(saveTheme("dark", throwing())).toBe(false);
    expect(saveSidebar("collapsed", throwing())).toBe(false);
    expect(saveTheme("dark", null)).toBe(false);
  });
});
