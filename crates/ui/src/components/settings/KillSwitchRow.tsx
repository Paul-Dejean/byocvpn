import { useLockdown } from "../../hooks/useLockdown";
import { Button } from "../primitives/Button";
import { Tag } from "../primitives/Tag";
import { Toggle } from "../primitives/Toggle";
import { SettingsRow } from "./SettingsRow";

const KILL_SWITCH_TOOLTIP =
  "If the VPN connection drops, all internet traffic is blocked so your real IP is never exposed. Traffic resumes when you reconnect or turn off the VPN.";

const LOCKDOWN_TOOLTIP =
  "With lockdown on, this computer can only reach the internet through the VPN. While you are disconnected every other app is offline, and ByocVPN can still start and connect to servers.";

export function KillSwitchRow() {
  const { lockdownStatus, setLockdownEnabled, openSystemVpnSettings } = useLockdown();

  if (lockdownStatus === null || lockdownStatus.control === "unavailable") {
    return (
      <SettingsRow
        title="Kill switch"
        description="Block all traffic outside the VPN tunnel"
        tooltip={KILL_SWITCH_TOOLTIP}
        control={
          <Tag tone="success" dot>
            Always on
          </Tag>
        }
      />
    );
  }

  if (lockdownStatus.control === "system") {
    return (
      <SettingsRow
        title="Lockdown"
        description="Managed by Android. Block all traffic whenever the VPN is down."
        tooltip='Open the VPN settings, tap the gear next to ByocVPN, and turn on both "Always-on VPN" and "Block connections without VPN".'
        control={
          <div className="flex items-center gap-2">
            {lockdownStatus.enabled ? (
              <Tag tone="success" dot>
                On
              </Tag>
            ) : (
              <Tag>Off</Tag>
            )}
            <Button variant="secondary" size="sm" onClick={() => void openSystemVpnSettings()}>
              Open VPN settings
            </Button>
          </div>
        }
      />
    );
  }

  if (lockdownStatus.enabled === null) {
    return (
      <SettingsRow
        title="Lockdown"
        description="Keep traffic blocked even when you are disconnected"
        tooltip="The VPN daemon did not report the lockdown state. It may not be running, or it may be an older version that needs to be restarted."
        control={<Tag tone="warning">Unavailable</Tag>}
      />
    );
  }

  const isEnabled = lockdownStatus.enabled;

  return (
    <SettingsRow
      title="Lockdown"
      description="Block all traffic outside the VPN tunnel, even while disconnected"
      tooltip={`${KILL_SWITCH_TOOLTIP} ${LOCKDOWN_TOOLTIP}`}
      tooltipTitle="Kill switch and lockdown"
      control={
        <Toggle
          checked={isEnabled}
          onChange={() => void setLockdownEnabled(!isEnabled)}
          ariaLabel="Toggle lockdown"
        />
      }
    />
  );
}
