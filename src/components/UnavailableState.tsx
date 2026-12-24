import { Icon } from "./icons";

interface UnavailableStateProps {
  title: string;
  /** Plain-language reason it is unavailable. */
  reason: string;
  /** "yet": the feature is not built yet. "now": it is not possible at the moment. */
  kind?: "yet" | "now";
}

/** Shown for a feature or action that cannot be used. Information look, never an error (FR-018). */
export function UnavailableState({ title, reason, kind = "yet" }: UnavailableStateProps) {
  return (
    <div
      className="flex items-start gap-3 rounded-lg border border-info p-4"
      style={{ background: "color-mix(in srgb, var(--color-info) 10%, transparent)" }}
      data-state="unavailable"
    >
      <span className="text-info" style={{ color: "var(--color-info)" }}>
        <Icon name="info" size={28} />
      </span>
      <div>
        <p className="text-xs uppercase tracking-wide opacity-80">
          {kind === "yet" ? "Not available yet" : "Not possible right now"}
        </p>
        <h2 className="text-xl font-semibold">{title}</h2>
        <p className="text-sm">{reason}</p>
      </div>
    </div>
  );
}
