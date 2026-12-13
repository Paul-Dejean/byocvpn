import { useState } from "react";
import { Icon } from "../primitives/Icon";
import { IconName } from "../../types/icons";
import { CapacityMode, Instance, InstanceState } from "../../types";
import { PROVIDER_METADATA } from "../../constants/providers";
import { useInstanceUptime } from "../../hooks/useInstanceUptime";
import { useInstanceCost } from "../../hooks/useInstanceCost";
import { describeServerLocation } from "../../lib/serverLocation";
import { formatCompactUptime } from "../../lib/time";
import { FlagIcon } from "../FlagIcon";
import { Button } from "../primitives/Button";
import { Tag } from "../primitives/Tag";
import { DisconnectReminder } from "./DisconnectReminder";
import { ServerRowDetails } from "./ServerRowDetails";
import { ServerRowMenu } from "./ServerRowMenu";

interface ServerRowProps {
  instance: Instance;
  isConnected: boolean;
  isConnecting: boolean;
  isTerminating: boolean;
  onConnect: (instance: Instance) => void;
  onTerminate: (instance: Instance) => void;
}

export function ServerRow({
  instance,
  isConnected,
  isConnecting,
  isTerminating,
  onConnect,
  onTerminate,
}: ServerRowProps) {
  const [isExpanded, setIsExpanded] = useState(false);
  const uptimeSeconds = useInstanceUptime(instance.launchedAt);
  const capacityMode = instance.capacityMode ?? CapacityMode.OnDemand;
  const estimatedCost = useInstanceCost(
    instance.provider,
    instance.region,
    instance.instanceType,
    capacityMode,
    uptimeSeconds,
  );
  const location = describeServerLocation(instance.provider, instance.region);
  const hasError = instance.state === InstanceState.Error;
  const canConnect = instance.state === InstanceState.Running && !isConnected;

  return (
    <div className="group/row flex flex-col gap-3 rounded-lg bg-bg-light px-3 py-4 transition-colors hover:bg-bg-lighter">
      <div className="flex h-9 items-center gap-3">
        <button
          type="button"
          onClick={() => setIsExpanded((previous) => !previous)}
          aria-expanded={isExpanded}
          aria-label={isExpanded ? "Hide details" : "Show details"}
          className="flex size-4 shrink-0 items-center justify-center rounded-xs text-icon-moderate transition-colors group-hover/row:text-icon-lighter"
        >
          <Icon
            name={IconName.ANGLE_RIGHT}
            size={16}
            className={`transition-transform ${isExpanded ? "rotate-90" : ""}`}
          />
        </button>
        <FlagIcon countryCode={location.countryCode} round size={24} />
        <div className="mr-1 flex min-w-0 flex-1 flex-col">
          <span className="truncate text-body-sm font-medium text-fg-lighter">
            {location.label}
          </span>
          <span className="flex items-center gap-1.5 text-caption text-fg-medium">
            {PROVIDER_METADATA[instance.provider].shortLabel}
            {capacityMode === CapacityMode.Spot && (
              <Tag tone="brand" icon={<Icon name={IconName.BOLT} size={10} />}>
                Spot
              </Tag>
            )}
          </span>
        </div>
        <div className="mr-1 flex shrink-0 gap-4">
          <Metric label="Uptime" value={formatCompactUptime(uptimeSeconds / 3600)} />
          <Metric
            label="Cost"
            value={estimatedCost === null ? "—" : `$${estimatedCost.toFixed(4)}`}
          />
        </div>
        <div className="flex shrink-0 items-center gap-1.5">
          {isConnected ? (
            <Tag tone="success" dot>
              Connected
            </Tag>
          ) : hasError ? (
            <Tag tone="danger">Error</Tag>
          ) : (
            <Button
              variant="outline"
              size="md"
              loading={isConnecting && canConnect}
              disabled={!canConnect}
              onClick={() => onConnect(instance)}
            >
              Connect
            </Button>
          )}
          <ServerRowMenu
            instance={instance}
            isTerminating={isTerminating}
            onTerminate={() => onTerminate(instance)}
          />
        </div>
      </div>

      {hasError && instance.errorReason && (
        <p className="text-caption text-fg-danger-medium">{instance.errorReason}</p>
      )}

      {!isTerminating && (
        <div className="empty:hidden">
          <DisconnectReminder instanceId={instance.id} />
        </div>
      )}

      {isExpanded && <ServerRowDetails instance={instance} capacityMode={capacityMode} />}
    </div>
  );
}

interface MetricProps {
  label: string;
  value: string;
}

function Metric({ label, value }: MetricProps) {
  return (
    <div className="flex shrink-0 flex-col">
      <span className="text-caption text-fg-medium">{label}</span>
      <span className="text-body-sm text-fg-lighter text-numeric">{value}</span>
    </div>
  );
}
