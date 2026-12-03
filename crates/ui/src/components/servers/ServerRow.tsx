import { useState } from "react";
import { ChevronRight, Zap } from "lucide-react";
import { CapacityMode, Instance, InstanceState } from "../../types";
import { PROVIDER_METADATA } from "../../constants/providers";
import { useInstanceUptime } from "../../hooks/useInstanceUptime";
import { useInstanceCost } from "../../hooks/useInstanceCost";
import { describeServerLocation } from "../../lib/serverLocation";
import { formatCompactUptime } from "../../lib/time";
import { FlagIcon } from "../FlagIcon";
import { Button } from "../primitives/Button";
import { IconButton } from "../primitives/IconButton";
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
    <div className="flex flex-col rounded-lg bg-bg-light">
      <div className="flex h-17 items-center gap-2.5 px-4">
        <IconButton
          size="sm"
          onClick={() => setIsExpanded((previous) => !previous)}
          aria-expanded={isExpanded}
          aria-label={isExpanded ? "Hide details" : "Show details"}
          className="-ml-1"
        >
          <ChevronRight
            size={16}
            className={`transition-transform ${isExpanded ? "rotate-90" : ""}`}
          />
        </IconButton>
        <FlagIcon countryCode={location.countryCode} round size={28} />
        <div className="flex min-w-0 flex-1 flex-col">
          <span className="truncate text-body-sm font-medium text-fg-lighter">
            {location.label}
          </span>
          <span className="flex items-center gap-1.5 text-caption text-fg-moderate">
            {PROVIDER_METADATA[instance.provider].shortLabel}
            {capacityMode === CapacityMode.Spot && (
              <Tag tone="brand" icon={<Zap size={10} aria-hidden="true" />}>
                Spot
              </Tag>
            )}
          </span>
        </div>
        <Metric label="Uptime" value={formatCompactUptime(uptimeSeconds / 3600)} />
        <Metric
          label="Cost"
          value={estimatedCost === null ? "—" : `$${estimatedCost.toFixed(4)}`}
        />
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

      {hasError && instance.errorReason && (
        <p className="px-4 pb-3 text-caption text-fg-danger-medium">{instance.errorReason}</p>
      )}

      {!isTerminating && (
        <div className="px-4 pb-3 empty:hidden">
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
    <div className="flex w-14 shrink-0 flex-col">
      <span className="text-caption text-fg-moderate">{label}</span>
      <span className="text-body-sm font-medium text-fg-lighter text-numeric">{value}</span>
    </div>
  );
}
