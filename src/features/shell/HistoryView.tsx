import { EmptyState } from "../../components/EmptyState";

/** Empty state: nothing has been downloaded yet (FR-017). */
export function HistoryView() {
  return (
    <EmptyState
      title="No downloads yet"
      reason="Your earlier downloads will be listed here, so you can find them again."
    />
  );
}
