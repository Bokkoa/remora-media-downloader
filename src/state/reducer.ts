import type { IpcError } from "../ipc/types";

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
}

export type Action =
  | { type: "toast/show"; kind: Toast["kind"]; message: string; error?: IpcError }
  | { type: "toast/dismiss"; id: number };

export const initialState: AppState = { toasts: [], nextToastId: 1 };

export function reducer(state: AppState, action: Action): AppState {
  switch (action.type) {
    case "toast/show":
      return {
        nextToastId: state.nextToastId + 1,
        toasts: [
          ...state.toasts,
          { id: state.nextToastId, kind: action.kind, message: action.message, error: action.error },
        ],
      };
    case "toast/dismiss":
      return { ...state, toasts: state.toasts.filter((t) => t.id !== action.id) };
  }
}
