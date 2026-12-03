import { useEffect, useState } from "react";
import { AutoTerminateSettings, commands } from "../../bindings";
import { Select } from "../primitives/Select";
import { buildDurationOptions, NEVER_OPTION_VALUE, resolveDurationUnit } from "./durationOptions";
import { SettingsRow } from "./SettingsRow";

const DEFAULT_SETTINGS: AutoTerminateSettings = {
  autoTerminateEnabled: false,
  autoTerminateThresholdMinutes: 720,
  autoTerminateUnit: "hours",
};

const PRESET_MINUTES = [30, 60, 180, 720];

export function IdleServersRow() {
  const [settings, setSettings] = useState<AutoTerminateSettings>(DEFAULT_SETTINGS);

  useEffect(() => {
    commands
      .getAutoTerminateSettings()
      .then(setSettings)
      .catch((error) => console.error("Failed to load auto-terminate settings:", error));
  }, []);

  function updateSettings(updated: AutoTerminateSettings) {
    setSettings(updated);
    commands
      .saveAutoTerminateSettings(updated)
      .catch((error) => console.error("Failed to save auto-terminate settings:", error));
  }

  function handleChange(value: string) {
    if (value === NEVER_OPTION_VALUE) {
      updateSettings({ ...settings, autoTerminateEnabled: false });
      return;
    }
    const minutes = Number(value);
    updateSettings({
      autoTerminateEnabled: true,
      autoTerminateThresholdMinutes: minutes,
      autoTerminateUnit: resolveDurationUnit(minutes),
    });
  }

  const selectedValue = settings.autoTerminateEnabled
    ? String(settings.autoTerminateThresholdMinutes)
    : NEVER_OPTION_VALUE;

  return (
    <SettingsRow
      title="Stop idle servers"
      description="Stop servers running without a VPN connection after"
      tooltip="The idle timer resets every time you connect and only runs while the app is open. Servers are fully terminated, so a forgotten one won't keep costing you."
      control={
        <Select
          ariaLabel="Stop idle servers after"
          value={selectedValue}
          options={buildDurationOptions(
            PRESET_MINUTES,
            settings.autoTerminateEnabled ? settings.autoTerminateThresholdMinutes : null,
            true,
          )}
          onChange={handleChange}
          width={116}
        />
      }
    />
  );
}
