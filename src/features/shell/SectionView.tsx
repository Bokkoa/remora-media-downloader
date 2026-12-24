import type { ComponentType } from "react";
import { SECTIONS, type SectionId } from "../../sections";
import { DownloadView } from "./DownloadView";
import { HistoryView } from "./HistoryView";
import { SettingsView } from "./SettingsView";

const DEFAULT_VIEWS: Record<SectionId, ComponentType> = {
  download: DownloadView,
  history: HistoryView,
  settings: SettingsView,
};

interface SectionViewProps {
  active: SectionId;
  /** Replaces the real views. Used by tests only. */
  views?: Record<SectionId, ComponentType>;
}

/**
 * Shows the active section. All three views stay mounted and the inactive ones are hidden,
 * so anything the user typed or selected in a section survives a switch (FR-019).
 * Hidden views are not focusable and are skipped by assistive technology.
 */
export function SectionView({ active, views = DEFAULT_VIEWS }: SectionViewProps) {
  return (
    <>
      {SECTIONS.map((section) => {
        const View = views[section.id];
        return (
          <section key={section.id} hidden={section.id !== active} aria-labelledby={`heading-${section.id}`}>
            <h1 id={`heading-${section.id}`} className="mb-4 text-3xl font-semibold" style={{ fontSize: "var(--fs-5)" }}>
              {section.label}
            </h1>
            <View />
          </section>
        );
      })}
    </>
  );
}
