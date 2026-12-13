import { Icon } from "../primitives/Icon";
import { IconName } from "../../types/icons";
import { AppError, CloudProviderName, JobStepState, JobStepStatus } from "../../types";
import { PROVIDER_SETUP_GUIDES } from "../../constants/providerSetup";
import { Banner } from "../primitives/Banner";
import { Button } from "../primitives/Button";
import { Drawer } from "../primitives/Drawer";
import { ErrorBanner } from "./ErrorBanner";

interface JobProgressDrawerProps {
  isOpen: boolean;
  onClose: () => void;
  provider: CloudProviderName;
  title?: string;
  subtitle?: string;
  steps: JobStepState[];
  isComplete: boolean;
  successMessage?: string;
  error: AppError | null;
}

const STEP_LABEL_CLASSES: Record<JobStepStatus, string> = {
  [JobStepStatus.Pending]: "text-fg-moderate",
  [JobStepStatus.Running]: "text-fg-lighter",
  [JobStepStatus.Completed]: "text-fg-medium",
  [JobStepStatus.Failed]: "text-fg-danger-medium",
};

export function JobProgressDrawer({
  isOpen,
  onClose,
  provider,
  title,
  subtitle,
  steps,
  isComplete,
  successMessage,
  error,
}: JobProgressDrawerProps) {
  return (
    <Drawer
      isOpen={isOpen}
      onClose={onClose}
      title={title ?? `Setting up ${PROVIDER_SETUP_GUIDES[provider].displayName}`}
      subtitle={subtitle ?? "Preparing the network ByocVPN deploys servers into"}
      footer={
        <Button variant="secondary" size="md" onClick={onClose} className="w-full">
          Close
        </Button>
      }
    >
      <div className="flex flex-col gap-4">
        <ol className="flex flex-col gap-1 rounded-lg bg-bg-light p-3">
          {steps.map((step) => (
            <li key={step.id} className="flex h-8 items-center gap-3 text-body-sm">
              <StepStatusIcon status={step.status} />
              <span className={STEP_LABEL_CLASSES[step.status]}>{step.label}</span>
            </li>
          ))}
        </ol>

        {isComplete && <Banner variant="success" title={successMessage ?? "Account connected"} />}

        {error && <ErrorBanner title="Setup failed" error={error} />}
      </div>
    </Drawer>
  );
}

function StepStatusIcon({ status }: { status: JobStepStatus }) {
  switch (status) {
    case JobStepStatus.Running:
      return (
        <Icon name={IconName.SPARKLE} size={16} className="animate-pulse text-fg-brand-moderate" />
      );
    case JobStepStatus.Completed:
      return <Icon name={IconName.CHECK} size={16} className="text-fg-success-moderate" />;
    case JobStepStatus.Failed:
      return <Icon name={IconName.CLOSE} size={16} className="text-fg-danger-medium" />;
    case JobStepStatus.Pending:
      return <Icon name={IconName.CIRCLE} size={16} className="text-fg-moderate" />;
    default:
      return null;
  }
}
