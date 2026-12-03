import { CircleAlert, Zap } from "lucide-react";
import {
  AppError,
  CapacityMode,
  CloudProviderName,
  JobStepState,
  JobStepStatus,
} from "../../types";
import { PROVIDER_METADATA } from "../../constants/providers";
import { summarizeError } from "../../lib/describeError";
import { describeServerLocation } from "../../lib/serverLocation";
import { FlagIcon } from "../FlagIcon";
import { Button } from "../primitives/Button";
import { ProgressBar } from "../primitives/ProgressBar";
import { Spinner } from "../primitives/Spinner";
import { Tag } from "../primitives/Tag";

interface DeploymentRowProps {
  provider: CloudProviderName;
  region: string;
  capacityMode: CapacityMode;
  steps: JobStepState[];
  hasFailed: boolean;
  error: AppError | null;
  onDismiss: () => void;
}

export function DeploymentRow({
  provider,
  region,
  capacityMode,
  steps,
  hasFailed,
  error,
  onDismiss,
}: DeploymentRowProps) {
  const location = describeServerLocation(provider, region);
  const completedCount = steps.filter((step) => step.status === JobStepStatus.Completed).length;
  const currentStep =
    steps.find((step) => step.status === JobStepStatus.Running) ??
    steps.find((step) => step.status === JobStepStatus.Pending) ??
    null;
  const progress =
    steps.length === 0 ? 0 : (completedCount + (currentStep ? 0.5 : 0)) / steps.length;

  return (
    <div className="flex flex-col gap-3 rounded-lg bg-bg-light px-4 py-3">
      <div className="flex items-center gap-3">
        <FlagIcon countryCode={location.countryCode} round size={28} />
        <div className="flex min-w-0 flex-1 flex-col">
          <span className="flex items-center gap-2 text-body-sm font-medium text-fg-lighter">
            <span className="truncate">{location.label}</span>
            {hasFailed && <Tag tone="danger">Failed</Tag>}
          </span>
          <span className="flex items-center gap-1.5 text-caption text-fg-moderate">
            {PROVIDER_METADATA[provider].shortLabel}
            {capacityMode === CapacityMode.Spot && (
              <Tag tone="brand" icon={<Zap size={10} aria-hidden="true" />}>
                Spot
              </Tag>
            )}
          </span>
        </div>
        <Button variant="outline" size="md" onClick={onDismiss}>
          {hasFailed ? "Dismiss" : "Cancel"}
        </Button>
      </div>

      {hasFailed ? (
        <p className="flex items-center gap-1.5 text-caption text-fg-danger-medium">
          <CircleAlert size={14} className="shrink-0" />
          {error ? summarizeError(error) : "Couldn't deploy server."}
        </p>
      ) : (
        <div className="flex flex-col gap-2">
          <div className="flex items-center justify-between gap-3">
            <span className="flex items-center gap-2 text-body-sm text-fg-lighter">
              <Spinner size="sm" />
              {currentStep?.label ?? "Finishing"}
            </span>
            <span className="text-caption text-fg-moderate text-numeric">
              {Math.min(completedCount + 1, steps.length)}/{steps.length}
            </span>
          </div>
          <ProgressBar value={progress} ariaLabel="Deployment progress" />
        </div>
      )}
    </div>
  );
}
