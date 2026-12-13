import { Icon } from "../primitives/Icon";
import { IconName } from "../../types/icons";
import { ConnectedInstance } from "../../bindings";
import { describeServerLocation } from "../../lib/serverLocation";
import { FlagIcon } from "../FlagIcon";
import { Button } from "../primitives/Button";
import { StatusCard } from "./StatusCard";
import { StatusHero } from "./StatusHero";

interface BlockedPanelProps {
  droppedInstance: ConnectedInstance | null;
  isReconnecting: boolean;
  isDisconnecting: boolean;
  onReconnect: () => void;
  onDisconnect: () => void;
}

export function BlockedPanel({
  droppedInstance,
  isReconnecting,
  isDisconnecting,
  onReconnect,
  onDisconnect,
}: BlockedPanelProps) {
  const location = droppedInstance
    ? describeServerLocation(droppedInstance.provider, droppedInstance.region)
    : null;

  return (
    <div className="flex h-full flex-col gap-4">
      <StatusHero
        tone="blocked"
        icon={
          <Icon name={IconName.SHIELD_EXCLAMATION} size={40} className="text-fg-warning-medium" />
        }
        title="Traffic blocked"
      >
        {location && (
          <p className="flex items-center gap-1.5 text-body-sm text-fg-moderate">
            Dropped from:
            <FlagIcon countryCode={location.countryCode} round size={16} />
            <span className="text-fg-lighter">{location.label}</span>
          </p>
        )}
      </StatusHero>

      <div className="flex flex-col gap-2">
        {droppedInstance && (
          <Button
            variant="primary"
            size="lg"
            loading={isReconnecting}
            disabled={isDisconnecting}
            onClick={onReconnect}
            className="w-full"
          >
            Reconnect
          </Button>
        )}
        <Button
          variant="danger-outline"
          size="lg"
          loading={isDisconnecting}
          disabled={isReconnecting}
          onClick={onDisconnect}
          className="w-full"
        >
          Disconnect
        </Button>
      </div>

      <StatusCard title="The VPN tunnel is down">
        <p className="text-body-sm text-fg-moderate">
          The kill switch is blocking all other traffic so your real IP address is not exposed.
          ByocVPN can still reach your cloud accounts to start, connect to or terminate servers.
        </p>
        <p className="text-body-sm text-fg-moderate">
          Disconnecting ends the session and restores your normal connection.
        </p>
      </StatusCard>
    </div>
  );
}
