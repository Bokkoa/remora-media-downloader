import { createContext, useContext, useReducer, type Dispatch, type ReactNode } from "react";
import { initialState, reducer, type Action, type AppState } from "./reducer";

const StateContext = createContext<AppState | null>(null);
const DispatchContext = createContext<Dispatch<Action> | null>(null);

/** Provides app state. `initial` lets App pass the saved preferences and tests pass any state. */
export function AppProvider({ children, initial = initialState }: { children: ReactNode; initial?: AppState }) {
  const [state, dispatch] = useReducer(reducer, initial);
  return (
    <StateContext.Provider value={state}>
      <DispatchContext.Provider value={dispatch}>{children}</DispatchContext.Provider>
    </StateContext.Provider>
  );
}

export function useAppState(): AppState {
  const value = useContext(StateContext);
  if (!value) throw new Error("useAppState must be used inside AppProvider");
  return value;
}

export function useAppDispatch(): Dispatch<Action> {
  const value = useContext(DispatchContext);
  if (!value) throw new Error("useAppDispatch must be used inside AppProvider");
  return value;
}
