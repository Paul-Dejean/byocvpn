import { Icon } from "../primitives/Icon";
import { IconName } from "../../types/icons";
import { ConnectedInstance, TunnelMetrics } from "../../bindings";
import { PROVIDER_METADATA } from "../../constants/providers";
import { useSessionSeconds } from "../../hooks/useSessionSeconds";
import { formatBytes } from "../../lib/bytes";
import { describeServerLocation } from "../../lib/serverLocation";
import { formatDuration } from "../../lib/time";
import { FlagIcon } from "../FlagIcon";
import { Button } from "../primitives/Button";
import { IpAddressesCard } from "./IpAddressesCard";
import { PanelField } from "./PanelField";
import { StatusCard } from "./StatusCard";
import { StatusHero } from "./StatusHero";

interface ProtectedPanelProps {
  connectedInstance: ConnectedInstance;
  metrics: TunnelMetrics | null;
  connectedAt: number | null;
  isDisconnecting: boolean;
  isDaemonRunning: boolean;
  onDisconnect: () => void;
}

export function ProtectedPanel({
  connectedInstance,
  metrics,
  connectedAt,
  isDisconnecting,
  isDaemonRunning,
  onDisconnect,
}: ProtectedPanelProps) {
  const sessionSeconds = useSessionSeconds(connectedAt);
  const location = describeServerLocation(connectedInstance.provider, connectedInstance.region);

  return (
    <div className="flex h-full flex-col gap-3">
      <StatusHero
        tone="protected"
        icon={<Icon name={IconName.SHIELD_CHECK} size={48} className="text-icon-success-medium" />}
        title="You're protected"
      >
        <p className="flex items-center gap-1.5 text-body-sm text-fg-medium">
          Connected to:
          <FlagIcon countryCode={location.countryCode} round size={18} />
          <span className="text-fg-lighter">{location.label}</span>
        </p>
      </StatusHero>

      <Button
        variant="danger-outline"
        size="lg"
        loading={isDisconnecting}
        disabled={!isDaemonRunning}
        onClick={onDisconnect}
        title={
          isDaemonRunning
            ? undefined
            : "VPN daemon is not running. You may need to restart your computer."
        }
        className="w-full"
      >
        Disconnect
      </Button>

      <StatusCard title="Session" columns={2}>
        <PanelField label="Downloaded" value={formatBytes(metrics?.bytesReceived ?? 0)} />
        <PanelField label="Uploaded" value={formatBytes(metrics?.bytesSent ?? 0)} />
        <PanelField label="Duration" value={formatDuration(sessionSeconds)} />
        <PanelField
          label="Cloud"
          value={PROVIDER_METADATA[connectedInstance.provider].shortLabel}
        />
      </StatusCard>

      <IpAddressesCard ipV4={connectedInstance.publicIpV4} ipV6={connectedInstance.publicIpV6} />
    </div>
  );
}
