import { Icon } from "../primitives/Icon";
import { IconName } from "../../types/icons";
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
    <div
      className={`flex flex-col rounded-lg bg-bg-light px-3 py-4 transition-colors hover:bg-bg-lighter ${hasFailed ? "gap-3" : "gap-2"}`}
    >
      <div className="flex h-9 items-center gap-3">
        <FlagIcon countryCode={location.countryCode} round size={24} />
        <div className="flex min-w-0 flex-1 flex-col">
          <span className="flex items-center gap-1.5 text-body-sm font-medium text-fg-lighter">
            <span className="truncate">{location.label}</span>
            {hasFailed ? <Tag tone="danger">Failed</Tag> : <Tag>Deploying</Tag>}
          </span>
          <span className="flex items-center gap-1.5 text-caption text-fg-medium">
            {PROVIDER_METADATA[provider].shortLabel}
            {capacityMode === CapacityMode.Spot && (
              <Tag tone="brand" icon={<Icon name={IconName.BOLT} size={10} />}>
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
        <p className="flex items-center gap-1.5 text-caption">
          <Icon
            name={IconName.EXCLAMATION_CIRCLE}
            size={16}
            className="shrink-0 text-icon-danger-medium"
          />
          <span className="shrink-0 text-fg-lighter">Couldn't deploy server</span>
          {error && (
            <>
              <span className="text-fg-moderate">·</span>
              <span className="truncate text-fg-danger-medium">{summarizeError(error)}</span>
            </>
          )}
        </p>
      ) : (
        <div className="flex flex-col gap-2">
          <div className="flex items-center justify-between gap-3">
            <span className="flex items-center gap-1.5 text-caption text-fg-lighter">
              <Spinner size="sm" />
              {currentStep?.label ?? "Finishing"}
            </span>
            <span className="text-caption text-fg-moderate">
              {Math.min(completedCount + 1, steps.length)}/{steps.length}
            </span>
          </div>
          <ProgressBar value={progress} size="md" ariaLabel="Deployment progress" />
        </div>
      )}
    </div>
  );
}
