import { Glass } from "./components/glass/Glass";
import { Toasts } from "./features/shell/Toasts";
import { AppProvider } from "./state/AppContext";

/** App shell. Feature areas are added by the user-story phases. */
export default function App() {
  return (
    <AppProvider>
      <main className="mx-auto flex min-h-screen max-w-3xl flex-col gap-4 p-6">
        <h1 className="text-2xl font-semibold">Remora</h1>
        <Glass aria-label="Download">
          <p>Paste a link to get started.</p>
        </Glass>
      </main>
      <Toasts />
    </AppProvider>
  );
}
