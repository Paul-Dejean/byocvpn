import { useEffect, useState } from "react";
import { openUrl } from "@tauri-apps/plugin-opener";
import { NotificationSettings, commands } from "../../bindings";
import { Banner } from "../primitives/Banner";
import { Link } from "../primitives/Link";
import { Select } from "../primitives/Select";
import { Toggle } from "../primitives/Toggle";
import { buildDurationOptions, resolveDurationUnit } from "./durationOptions";
import { SettingsRow } from "./SettingsRow";

const DEFAULT_SETTINGS: NotificationSettings = {
  notificationEnabled: false,
  notificationThresholdMinutes: 60,
  notificationUnit: "minutes",
};

const PRESET_MINUTES = [30, 60, 180, 720, 1440];

const NOTIFICATION_SETTINGS_URL = navigator.platform.startsWith("Mac")
  ? "x-apple.systempreferences:com.apple.preference.notifications"
  : navigator.platform.startsWith("Win")
    ? "ms-settings:notifications"
    : null;

export function NotificationRows() {
  const [settings, setSettings] = useState<NotificationSettings>(DEFAULT_SETTINGS);
  const [isPermissionNoticeVisible, setIsPermissionNoticeVisible] = useState(false);

  useEffect(() => {
    commands
      .getNotificationSettings()
      .then(setSettings)
      .catch((error) => console.error("Failed to load notification settings:", error));
  }, []);

  function updateSettings(updated: NotificationSettings) {
    setSettings(updated);
    commands
      .saveNotificationSettings(updated)
      .catch((error) => console.error("Failed to save notification settings:", error));
  }

  async function handleToggleEnabled() {
    const enabling = !settings.notificationEnabled;
    updateSettings({ ...settings, notificationEnabled: enabling });
    if (!enabling) {
      setIsPermissionNoticeVisible(false);
      return;
    }
    const granted = await requestSystemPermission();
    setIsPermissionNoticeVisible(!granted);
  }

  function handleThresholdChange(value: string) {
    const minutes = Number(value);
    updateSettings({
      ...settings,
      notificationThresholdMinutes: minutes,
      notificationUnit: resolveDurationUnit(minutes),
    });
  }

  const isEnabled = settings.notificationEnabled;

  return (
    <>
      <SettingsRow
        title="Notifications"
        description={
          <>
            Desktop alerts from ByocVPN{" "}
            <Link size="sm" onClick={sendTestNotification} disabled={!isEnabled}>
              Send a test notification
            </Link>
          </>
        }
        control={
          <Toggle
            checked={isEnabled}
            onChange={() => void handleToggleEnabled()}
            ariaLabel="Toggle notifications"
          />
        }
      >
        {isPermissionNoticeVisible && (
          <Banner variant="warning" onDismiss={() => setIsPermissionNoticeVisible(false)}>
            ByocVPN notifications are turned off in System Settings.{" "}
            {NOTIFICATION_SETTINGS_URL && (
              <Link tone="inherit" onClick={() => void openNotificationSettings()}>
                Open System Settings
              </Link>
            )}
          </Banner>
        )}
      </SettingsRow>
      <SettingsRow
        title="Uptime reminder"
        description="Remind me when a server keeps running for"
        disabled={!isEnabled}
        control={
          <Select
            ariaLabel="Uptime reminder threshold"
            value={String(settings.notificationThresholdMinutes)}
            options={buildDurationOptions(
              PRESET_MINUTES,
              settings.notificationThresholdMinutes,
              false,
            )}
            onChange={handleThresholdChange}
            disabled={!isEnabled}
            width={116}
          />
        }
      />
    </>
  );
}

async function requestSystemPermission(): Promise<boolean> {
  try {
    return await commands.requestNotificationPermission();
  } catch (error) {
    console.error("Failed to request notification permission:", error);
    return false;
  }
}

async function openNotificationSettings() {
  if (!NOTIFICATION_SETTINGS_URL) {
    return;
  }
  try {
    await openUrl(NOTIFICATION_SETTINGS_URL);
  } catch (error) {
    console.error("Failed to open notification settings:", error);
  }
}

function sendTestNotification() {
  commands
    .sendTestNotification()
    .catch((error) => console.error("Failed to send the test notification:", error));
}
