import { Icon } from "../primitives/Icon";
import { IconName } from "../../types/icons";
import { ConnectedInstance } from "../../bindings";
import { Button } from "../primitives/Button";
import { ServerLocation } from "../servers/ServerLocation";

interface BlockedStatusCardProps {
  droppedInstance: ConnectedInstance | null;
  isReconnecting: boolean;
  isDisconnecting: boolean;
  onReconnect: () => void;
  onDisconnect: () => void;
}

export function BlockedStatusCard({
  droppedInstance,
  isReconnecting,
  isDisconnecting,
  onReconnect,
  onDisconnect,
}: BlockedStatusCardProps) {
  return (
    <section className="flex flex-col gap-4 rounded-xl border border-bd-warning-lighter bg-bg-moderate p-4">
      <div className="flex items-center gap-3">
        <div className="flex size-12 shrink-0 items-center justify-center rounded-full bg-bg-warning-faint">
          <Icon name={IconName.SHIELD_EXCLAMATION} size={24} className="text-fg-warning-medium" />
        </div>
        <div className="flex min-w-0 flex-col gap-1">
          <h2 className="text-feature font-semibold text-fg-lighter">Traffic blocked</h2>
          {droppedInstance && (
            <ServerLocation provider={droppedInstance.provider} region={droppedInstance.region} />
          )}
        </div>
      </div>

      <p className="text-caption text-fg-medium">
        The VPN tunnel is down, so other apps are offline to keep your real IP address hidden.
        ByocVPN can still manage your servers. Disconnecting restores your normal connection.
      </p>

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
          variant="danger"
          size="lg"
          loading={isDisconnecting}
          disabled={isReconnecting}
          onClick={onDisconnect}
          className="w-full"
        >
          Disconnect
        </Button>
      </div>
    </section>
  );
}
