import { useState } from "react";
import { Sidebar } from "./features/shell/Sidebar";
import { SectionView } from "./features/shell/SectionView";
import { Toasts } from "./features/shell/Toasts";
import { loadPreferences } from "./preferences/storage";
import { AppProvider, useAppDispatch, useAppState } from "./state/AppContext";
import { createInitialState } from "./state/reducer";
import { effectiveCollapsed } from "./state/sidebar";

/** The shell: sidebar plus the active section (FR-001, FR-002). */
export function Shell() {
  const state = useAppState();
  const dispatch = useAppDispatch();
  return (
    <>
      <div className="shell">
        <Sidebar
          collapsed={effectiveCollapsed({
            saved: state.sidebarSaved,
            narrow: state.narrow,
            manualExpandWhileNarrow: state.manualExpandWhileNarrow,
          })}
          activeSection={state.activeSection}
          onSelect={(section) => dispatch({ type: "section/select", section })}
        />
        <main className="content">
          <div className="content-inner">
            <SectionView active={state.activeSection} />
          </div>
        </main>
      </div>
      <Toasts />
    </>
  );
}

/** App root: reads the saved preferences once, then provides state to the shell. */
export default function App() {
  const [initial] = useState(() => createInitialState(loadPreferences()));
  return (
    <AppProvider initial={initial}>
      <Shell />
    </AppProvider>
  );
}
