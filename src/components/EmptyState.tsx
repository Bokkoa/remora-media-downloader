import type { ReactNode } from "react";
import { Icon } from "./icons";

interface EmptyStateProps {
  title: string;
  /** Why there is nothing to show. */
  reason: string;
  /** What the user can do next, if anything. */
  nextStep?: ReactNode;
}

/** Shown where a section has no content yet. Neutral look, never an error (FR-017, FR-018). */
export function EmptyState({ title, reason, nextStep }: EmptyStateProps) {
  return (
    <div className="flex flex-col items-center gap-2 py-8 text-center" data-state="empty">
      <Icon name="empty-box" size={40} />
      <p className="text-xs uppercase tracking-wide opacity-80">Nothing here yet</p>
      <h2 className="text-xl font-semibold">{title}</h2>
      <p className="max-w-prose text-sm">{reason}</p>
      {nextStep ? <p className="max-w-prose text-sm font-medium">{nextStep}</p> : null}
    </div>
  );
}
