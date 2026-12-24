import type { IpcError } from "../ipc/types";
import type { ThemeMode } from "../preferences/storage";
import { DEFAULT_SECTION, type SectionId } from "../sections";
import { toggleSidebar, type SidebarChoice } from "./sidebar";

/** A short message shown in the toast area. */
export interface Toast {
  id: number;
  kind: "info" | "error";
  message: string;
  error?: IpcError;
}

/** App-wide UI state. Story phases extend this with preview, job and history slices. */
export interface AppState {
  toasts: Toast[];
  nextToastId: number;
  /** The section being shown. Not saved: Remora always starts on Download (FR-001). */
  activeSection: SectionId;
  /** Follow Windows, or the user's chosen appearance. */
  themeMode: ThemeMode;
  /** The user's saved sidebar choice. */
  sidebarSaved: SidebarChoice;
  /** The window is narrower than 900 px. */
  narrow: boolean;
  /** The user expanded the sidebar by hand during the current narrow spell. */
  manualExpandWhileNarrow: boolean;
}

export type Action =
  | { type: "toast/show"; kind: Toast["kind"]; message: string; error?: IpcError }
  | { type: "toast/dismiss"; id: number }
  | { type: "section/select"; section: SectionId }
  | { type: "theme/set"; mode: ThemeMode }
  | { type: "sidebar/toggle" }
  | { type: "window/narrow"; narrow: boolean };

export const initialState: AppState = {
  toasts: [],
  nextToastId: 1,
  activeSection: DEFAULT_SECTION,
  themeMode: "system",
  sidebarSaved: "expanded",
  narrow: false,
  manualExpandWhileNarrow: false,
};

/** Starting state built from the saved preferences. */
export function createInitialState(prefs: { theme: ThemeMode; sidebar: SidebarChoice; reset?: boolean }): AppState {
  const state: AppState = { ...initialState, themeMode: prefs.theme, sidebarSaved: prefs.sidebar };
  if (!prefs.reset) return state;
  // Saved preferences were invalid or unreadable: tell the user once, without blocking (FR-020).
  return {
    ...state,
    nextToastId: 2,
    toasts: [{ id: 1, kind: "info", message: "Your preferences were reset." }],
  };
}

export function reducer(state: AppState, action: Action): AppState {
  switch (action.type) {
    case "toast/show":
      return {
        ...state,
        nextToastId: state.nextToastId + 1,
        toasts: [
          ...state.toasts,
          { id: state.nextToastId, kind: action.kind, message: action.message, error: action.error },
        ],
      };
    case "toast/dismiss":
      return { ...state, toasts: state.toasts.filter((t) => t.id !== action.id) };
    case "section/select":
      return { ...state, activeSection: action.section };
    case "theme/set":
      return { ...state, themeMode: action.mode };
    case "sidebar/toggle": {
      const result = toggleSidebar({
        saved: state.sidebarSaved,
        narrow: state.narrow,
        manualExpandWhileNarrow: state.manualExpandWhileNarrow,
      });
      return { ...state, sidebarSaved: result.saved, manualExpandWhileNarrow: result.manualExpandWhileNarrow };
    }
    case "window/narrow":
      if (state.narrow === action.narrow) return state;
      // A new narrow spell starts or ends: the manual expand never carries over (FR-007a).
      return { ...state, narrow: action.narrow, manualExpandWhileNarrow: false };
  }
}
