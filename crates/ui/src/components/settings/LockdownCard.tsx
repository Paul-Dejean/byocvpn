import { Lock } from "lucide-react";
import { useLockdown } from "../../hooks/useLockdown";
import { Button } from "../primitives/Button";
import { Tag } from "../primitives/Tag";
import { Toggle } from "../primitives/Toggle";
import { SettingsRow } from "./SettingsRow";

export function LockdownCard() {
  const { lockdownStatus, setLockdownEnabled, openSystemVpnSettings } = useLockdown();

  if (lockdownStatus === null || lockdownStatus.control === "unavailable") {
    return null;
  }
  const isEnabled = lockdownStatus.enabled;
  if (lockdownStatus.control === "system") {
    return (
      <SystemLockdownRow
        isEnabled={isEnabled === true}
        onOpenSettings={() => void openSystemVpnSettings()}
      />
    );
  }
  if (isEnabled === null) {
    return <UnreachableLockdownRow />;
  }
  return (
    <AppLockdownRow isEnabled={isEnabled} onToggle={() => void setLockdownEnabled(!isEnabled)} />
  );
}

function UnreachableLockdownRow() {
  return (
    <SettingsRow
      icon={<Lock size={16} />}
      title="Lockdown"
      description="Keeps traffic blocked even when you are disconnected"
      control={<Tag tone="warning">Unavailable</Tag>}
    >
      <p className="text-caption text-fg-moderate">
        The VPN daemon did not report the lockdown state. It may not be running, or it may be an
        older version that needs to be restarted.
      </p>
    </SettingsRow>
  );
}

interface AppLockdownRowProps {
  isEnabled: boolean;
  onToggle: () => void;
}

function AppLockdownRow({ isEnabled, onToggle }: AppLockdownRowProps) {
  return (
    <SettingsRow
      icon={<Lock size={16} />}
      title="Lockdown"
      description="Keeps traffic blocked even when you are disconnected"
      control={<Toggle checked={isEnabled} onChange={onToggle} ariaLabel="Toggle lockdown" />}
    >
      <p className="text-caption text-fg-moderate">
        With lockdown on, this computer can only reach the internet through the VPN. While you are
        disconnected every other app is offline, and ByocVPN can still start and connect to servers.
        Turn it off here, or run "byocvpn lockdown off", to use your normal connection.
      </p>
    </SettingsRow>
  );
}

interface SystemLockdownRowProps {
  isEnabled: boolean;
  onOpenSettings: () => void;
}

function SystemLockdownRow({ isEnabled, onOpenSettings }: SystemLockdownRowProps) {
  return (
    <SettingsRow
      icon={<Lock size={16} />}
      title="Lockdown"
      description="Managed by Android"
      control={isEnabled ? <Tag tone="success">On</Tag> : <Tag>Off</Tag>}
    >
      <p className="text-caption text-fg-moderate">
        To block all traffic whenever the VPN is down, open the VPN settings, tap the gear next to
        ByocVPN, and turn on both "Always-on VPN" and "Block connections without VPN". ByocVPN can
        still start and connect to servers while other apps are offline.
      </p>
      <div>
        <Button variant="secondary" size="md" onClick={onOpenSettings}>
          Open VPN settings
        </Button>
      </div>
    </SettingsRow>
  );
}
