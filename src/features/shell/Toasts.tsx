import { ErrorDetails } from "../../components/ErrorDetails";
import { useAppDispatch, useAppState } from "../../state/AppContext";
import { selectToasts } from "../../state/selectors";

/** Toast area. Announced politely to screen readers (FR-031). */
export function Toasts() {
  const toasts = selectToasts(useAppState());
  const dispatch = useAppDispatch();
  return (
    <div className="fixed bottom-4 right-4 z-50 flex w-96 max-w-[90vw] flex-col gap-2" role="status" aria-live="polite">
      {toasts.map((toast) => (
        <div key={toast.id} className={`glass-panel p-3 ${toast.kind === "error" ? "border-error" : ""}`}>
          <div className="flex items-start justify-between gap-2">
            <p>{toast.message}</p>
            <button
              type="button"
              className="btn btn-ghost btn-xs"
              aria-label="Dismiss message"
              onClick={() => dispatch({ type: "toast/dismiss", id: toast.id })}
            >
              ✕
            </button>
          </div>
          <ErrorDetails details={toast.error?.details} />
        </div>
      ))}
    </div>
  );
}
