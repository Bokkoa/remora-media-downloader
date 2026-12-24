import type { IconName } from "./components/icons";

/** Ids of the main sections (data-model.md `Section.id`). */
export type SectionId = "download" | "history" | "settings";

/** Whether a section's feature exists yet (data-model.md `Section.status`). */
export type SectionStatus = "available" | "unavailable";

export interface Section {
  id: SectionId;
  label: string;
  icon: IconName;
  status: SectionStatus;
}

/** The fixed, ordered list of main sections (FR-001). Order here is the order shown. */
export const SECTIONS: readonly Section[] = [
  { id: "download", label: "Download", icon: "download", status: "unavailable" },
  { id: "history", label: "History", icon: "history", status: "unavailable" },
  { id: "settings", label: "Settings", icon: "settings", status: "available" },
];

/** The section shown at startup. */
export const DEFAULT_SECTION: SectionId = "download";
