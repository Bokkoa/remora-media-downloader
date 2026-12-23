import type { AppState } from "./reducer";

export const selectToasts = (state: AppState) => state.toasts;
