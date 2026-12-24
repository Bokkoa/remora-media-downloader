import { UnavailableState } from "../../components/UnavailableState";

/** Placeholder until the media inspection feature fills this section (FR-003, FR-018). */
export function DownloadView() {
  return (
    <UnavailableState
      title="Download from a link"
      reason="Paste a media link here to preview it and download it. This arrives with the next release."
    />
  );
}
