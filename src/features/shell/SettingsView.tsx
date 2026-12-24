import { UnavailableState } from "../../components/UnavailableState";

/** Settings. The appearance choice is added by the appearance story; the folder arrives with downloads. */
export function SettingsView() {
  return (
    <div className="flex flex-col gap-4">
      <UnavailableState
        title="Destination folder"
        reason="Choosing where downloads are saved is available with downloads."
      />
    </div>
  );
}
