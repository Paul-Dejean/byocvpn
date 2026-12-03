import { useEffect, useState } from "react";
import {
  isPermissionGranted,
  requestPermission,
  sendNotification,
} from "@tauri-apps/plugin-notification";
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
  const [permissionError, setPermissionError] = useState<string | null>(null);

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
    if (enabling) {
      const granted = await ensurePermission();
      if (!granted) {
        return;
      }
    }
    updateSettings({ ...settings, notificationEnabled: enabling });
  }

  async function ensurePermission(): Promise<boolean> {
    try {
      const alreadyGranted = await isPermissionGranted();
      if (!alreadyGranted) {
        const result = await requestPermission();
        if (result !== "granted") {
          setPermissionError("Notification permission was denied. Enable it in System Settings.");
          return false;
        }
      }
      setPermissionError(null);
      return true;
    } catch (error) {
      console.error("Could not check notification permission:", error);
      setPermissionError("Could not request notification permission.");
      return false;
    }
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
        {permissionError && (
          <Banner
            variant="danger"
            onDismiss={() => setPermissionError(null)}
            action={
              NOTIFICATION_SETTINGS_URL && (
                <Link size="sm" onClick={() => void openNotificationSettings()}>
                  Open System Settings
                </Link>
              )
            }
          >
            {permissionError}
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
  sendNotification({
    title: "ByocVPN",
    body: "Notifications are working!",
  });
}
