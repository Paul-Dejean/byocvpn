import { ShieldAlert } from "lucide-react";
import { ConnectedInstance } from "../../bindings";
import { Button } from "../primitives/Button";
import { ServerLocation } from "../servers/ServerLocation";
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
  return (
    <div className="flex h-full flex-col gap-3">
      <div className="flex min-h-0 flex-1 flex-col gap-3">
        <StatusHero
          tone="blocked"
          icon={<ShieldAlert size={48} strokeWidth={1.5} className="text-fg-warning-moderate" />}
          title="Traffic blocked"
        >
          {droppedInstance && (
            <ServerLocation
              provider={droppedInstance.provider}
              region={droppedInstance.region}
              layout="stacked"
            />
          )}
        </StatusHero>

        <section className="flex flex-col gap-2 rounded-lg bg-bg-medium p-4">
          <h3 className="text-body-sm text-fg-lighter">The VPN tunnel is down</h3>
          <p className="text-caption text-fg-medium">
            The kill switch is blocking all other traffic so your real IP address is not exposed.
            ByocVPN can still reach your cloud accounts to start, connect to or terminate servers.
          </p>
          <p className="text-caption text-fg-medium">
            Disconnecting ends the session and restores your normal connection.
          </p>
        </section>
      </div>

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
          disabledStyle="dim"
          onClick={onDisconnect}
          className="w-full"
        >
          Disconnect
        </Button>
      </div>
    </div>
  );
}
