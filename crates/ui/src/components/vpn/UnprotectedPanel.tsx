import { Icon } from "../primitives/Icon";
import { IconName } from "../../types/icons";
import { useLockdown } from "../../hooks/useLockdown";
import { useNetworkLocation } from "../../hooks/useNetworkLocation";
import { describeServerLocation } from "../../lib/serverLocation";
import { Instance } from "../../types";
import { FlagIcon } from "../FlagIcon";
import { Banner } from "../primitives/Banner";
import { Button } from "../primitives/Button";
import { Spinner } from "../primitives/Spinner";
import { PanelField } from "./PanelField";
import { StatusCard } from "./StatusCard";
import { StatusHero } from "./StatusHero";

interface UnprotectedPanelProps {
  hasServers: boolean;
  isDeploying: boolean;
  runningInstance: Instance | null;
  isConnecting: boolean;
  onConnect: (instance: Instance) => void;
}

export function UnprotectedPanel({
  hasServers,
  isDeploying,
  runningInstance,
  isConnecting,
  onConnect,
}: UnprotectedPanelProps) {
  const { location, isLoading } = useNetworkLocation(false);
  const { lockdownStatus } = useLockdown();
  const hasLocation = location !== null && (location.country || location.city);
  const isStarting = runningInstance === null && isDeploying;

  return (
    <div className="flex h-full flex-col gap-3">
      <StatusHero
        tone="unprotected"
        icon={<Icon name={IconName.SHIELD_SLASH} size={48} className="text-icon-danger-moderate" />}
        title="Unprotected"
      >
        <p className="max-w-64 text-body-sm text-fg-medium">
          {describeState(hasServers, isStarting)}
        </p>
      </StatusHero>

      {(runningInstance || isStarting) && (
        <Button
          variant="primary"
          size="lg"
          loading={isConnecting}
          disabled={runningInstance === null}
          onClick={() => runningInstance && onConnect(runningInstance)}
          className="w-full"
        >
          {runningInstance
            ? `Connect to ${describeServerLocation(runningInstance.provider, runningInstance.region).label}`
            : "Connect"}
        </Button>
      )}

      {lockdownStatus?.enabled && (
        <Banner variant="warning" title="Lockdown is on">
          Other apps are offline until you connect. ByocVPN can still start and reach servers.
        </Banner>
      )}

      <StatusCard>
        <div className="flex flex-col gap-1">
          <span className="text-caption font-medium text-fg-medium">Current location</span>
          {isLoading ? (
            <Spinner size="sm" />
          ) : hasLocation && location ? (
            <span className="flex items-center gap-2 text-body-sm font-medium text-fg-lighter">
              <FlagIcon countryCode={location.countryCode} round size={16} />
              {location.country}
              {location.city ? `, ${location.city}` : ""}
            </span>
          ) : (
            <span className="text-body-sm text-fg-moderate">Unavailable</span>
          )}
        </div>
        <PanelField
          label="Current IP"
          value={location?.publicIpV6 || location?.publicIpV4 || "—"}
          valueStyle="numeric"
          wrap
        />
      </StatusCard>
    </div>
  );
}

function describeState(hasServers: boolean, isStarting: boolean): string {
  if (isStarting) {
    return "Your server is starting. You can connect in about a minute.";
  }
  return hasServers
    ? "Anyone can see what you browse. Connect to a server to go private."
    : "Anyone can see what you browse. Deploy a server to go private.";
}
