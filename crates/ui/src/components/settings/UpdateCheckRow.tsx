import { useUpdateNotice } from "../../hooks/useUpdateNotice";
import { Toggle } from "../primitives/Toggle";
import { SettingsRow } from "./SettingsRow";

export function UpdateCheckRow() {
  const { isCheckEnabled, setCheckEnabled } = useUpdateNotice();

  return (
    <SettingsRow
      title="Check for updates"
      description="Look for a newer release on GitHub when the app starts"
      tooltip="Sends one request to GitHub's public API and shows a notice when a newer version exists. Nothing is downloaded or installed automatically."
      control={
        <Toggle
          checked={isCheckEnabled}
          onChange={() => void setCheckEnabled(!isCheckEnabled)}
          ariaLabel="Toggle update checks"
        />
      }
    />
  );
}
