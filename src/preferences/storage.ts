import type { SidebarChoice } from "../state/sidebar";

/** Appearance mode: follow Windows (default), or the user's choice (data-model.md `Appearance preference.remora.theme`). */
export type ThemeMode = "system" | "light" | "dark";

export const THEME_KEY = "remora.theme";
export const SIDEBAR_KEY = "remora.sidebar";

export interface LoadedPreferences {
  theme: ThemeMode;
  sidebar: SidebarChoice;
  /** True when a value was invalid or storage could not be read: show the "reset" notice (FR-020). */
  reset: boolean;
}

/** The storage to use. Reading `window.localStorage` itself can throw, so it is guarded. */
function defaultStorage(): Storage | null {
  try {
    return window.localStorage;
  } catch {
    return null;
  }
}

/**
 * Reads and validates the saved preferences. A missing value is a normal first run.
 * An invalid value, or storage that cannot be read, falls back to the default and sets `reset`.
 * Never throws.
 */
export function loadPreferences(storage: Storage | null = defaultStorage()): LoadedPreferences {
  const defaults: LoadedPreferences = { theme: "system", sidebar: "expanded", reset: false };
  if (!storage) return { ...defaults, reset: true };

  let rawTheme: string | null;
  let rawSidebar: string | null;
  try {
    rawTheme = storage.getItem(THEME_KEY);
    rawSidebar = storage.getItem(SIDEBAR_KEY);
  } catch {
    return { ...defaults, reset: true };
  }

  let reset = false;
  let theme: ThemeMode = "system";
  if (rawTheme !== null) {
    if (rawTheme === "light" || rawTheme === "dark") theme = rawTheme;
    else reset = true;
  }
  let sidebar: SidebarChoice = "expanded";
  if (rawSidebar !== null) {
    if (rawSidebar === "expanded" || rawSidebar === "collapsed") sidebar = rawSidebar;
    else reset = true;
  }
  return { theme, sidebar, reset };
}

/** Saves the appearance mode. `system` removes the key. Returns false if storage failed. */
export function saveTheme(mode: ThemeMode, storage: Storage | null = defaultStorage()): boolean {
  if (!storage) return false;
  try {
    if (mode === "system") storage.removeItem(THEME_KEY);
    else storage.setItem(THEME_KEY, mode);
    return true;
  } catch {
    return false;
  }
}

/** Saves the sidebar choice. Returns false if storage failed. */
export function saveSidebar(choice: SidebarChoice, storage: Storage | null = defaultStorage()): boolean {
  if (!storage) return false;
  try {
    storage.setItem(SIDEBAR_KEY, choice);
    return true;
  } catch {
    return false;
  }
}
