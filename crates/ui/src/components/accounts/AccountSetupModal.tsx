import { ReactNode } from "react";
import { PROVIDER_SETUP_GUIDES } from "../../constants/providerSetup";
import { AccountSetupState } from "../../hooks/useAccountSetup";
import { SIMULATE_POLICY_ACTION } from "../../lib/permissions";
import { CloudProviderName } from "../../types";
import { AccountSetupStage } from "../../types/accountSetup";
import { IconName } from "../../types/icons";
import { ErrorBanner } from "../common/ErrorBanner";
import { Banner } from "../primitives/Banner";
import { Button } from "../primitives/Button";
import { Icon } from "../primitives/Icon";
import { Modal, ModalFooter, ModalHeader } from "../primitives/Modal";
import { Spinner } from "../primitives/Spinner";
import { CopyPolicyButton } from "./CopyPolicyButton";
import { PermissionsCard } from "./PermissionsCard";

interface AccountSetupModalProps {
  provider: CloudProviderName;
  setupState: AccountSetupState;
  onDone: () => void;
  onBack: () => void;
}

export function AccountSetupModal({
  provider,
  setupState,
  onDone,
  onBack,
}: AccountSetupModalProps) {
  const { stage } = setupState;
  if (stage === AccountSetupStage.IDLE) {
    return null;
  }

  const isConnected = stage === AccountSetupStage.CONNECTED;

  return (
    <Modal
      isOpen
      onClose={stage === AccountSetupStage.SETTING_UP ? ignoreClose : isConnected ? onDone : onBack}
    >
      <div data-testid="account-setup" data-state={stage} className="contents">
        {stage === AccountSetupStage.SETTING_UP ? (
          <SettingUpContent provider={provider} />
        ) : (
          <ResultContent
            provider={provider}
            setupState={setupState}
            onDone={onDone}
            onBack={onBack}
          />
        )}
      </div>
    </Modal>
  );
}

function ignoreClose() {}

function SettingUpContent({ provider }: { provider: CloudProviderName }) {
  const displayName = PROVIDER_SETUP_GUIDES[provider].displayName;

  return (
    <div className="flex flex-col items-center gap-4 py-6 text-center">
      <Spinner size="lg" />
      <div className="flex flex-col gap-1.5">
        <h2 className="text-body-sm font-medium text-fg-lighter">
          Setting up your {displayName} account
        </h2>
        <p className="text-body-sm text-fg-medium">
          Checking permissions and preparing your account. This can take a minute.
        </p>
      </div>
    </div>
  );
}

function ResultContent({ provider, setupState, onDone, onBack }: AccountSetupModalProps) {
  const displayName = PROVIDER_SETUP_GUIDES[provider].displayName;
  const { stage, permissions, isPermissionCheckSkipped, error } = setupState;
  const missingCount = permissions?.filter((status) => !status.granted).length ?? 0;

  if (stage === AccountSetupStage.CONNECTED) {
    return (
      <>
        <ModalHeader
          title={
            <ResultTitle
              icon={IconName.CHECK_CIRCLE}
              iconClassName="text-icon-success-medium"
              text={`${displayName} is connected`}
            />
          }
          subtitle={`Your ${displayName} account is ready to deploy servers.`}
        />
        <div className="flex min-h-0 flex-1 flex-col gap-6 overflow-y-auto">
          {isPermissionCheckSkipped && (
            <Banner variant="brand" title="Permissions not checked">
              Your access key cannot call {SIMULATE_POLICY_ACTION}, which ByocVPN uses to ask AWS
              what the key is allowed to do. Deployments work without it.
            </Banner>
          )}
          {permissions && permissions.length > 0 && <PermissionsCard permissions={permissions} />}
        </div>
        <ModalFooter>
          <Button variant="primary" size="md" onClick={onDone} data-testid="account-setup-done">
            Done
          </Button>
        </ModalFooter>
      </>
    );
  }

  if (stage === AccountSetupStage.MISSING_PERMISSIONS && permissions) {
    return (
      <>
        <ModalHeader
          title={
            <ResultTitle
              icon={IconName.EXCLAMATION_TRIANGLE}
              iconClassName="text-icon-warning-medium"
              text={`${displayName} needs more permissions`}
            />
          }
          subtitle="Nothing was set up in your account."
        />
        <div className="flex min-h-0 flex-1 flex-col gap-6 overflow-y-auto">
          <Banner variant="warning">
            {missingCount} {missingCount === 1 ? "permission" : "permissions"} missing. Add{" "}
            {missingCount === 1 ? "it" : "them"} to your key, then connect again.
          </Banner>
          <PermissionsCard permissions={permissions} />
        </div>
        <ModalFooter leading={<CopyPolicyButton provider={provider} />}>
          <Button variant="primary" size="md" onClick={onBack}>
            Back
          </Button>
        </ModalFooter>
      </>
    );
  }

  return (
    <>
      <ModalHeader
        title={
          <ResultTitle
            icon={IconName.EXCLAMATION_CIRCLE}
            iconClassName="text-icon-danger-medium"
            text={`Couldn't set up ${displayName}`}
          />
        }
        subtitle="Check your credentials, then connect again."
      />
      <div className="flex min-h-0 flex-1 flex-col gap-6 overflow-y-auto">
        {error && <ErrorBanner error={error} />}
      </div>
      <ModalFooter>
        <Button variant="primary" size="md" onClick={onBack}>
          Back
        </Button>
      </ModalFooter>
    </>
  );
}

interface ResultTitleProps {
  icon: IconName;
  iconClassName: string;
  text: ReactNode;
}

function ResultTitle({ icon, iconClassName, text }: ResultTitleProps) {
  return (
    <span className="flex items-center gap-2">
      <Icon name={icon} size={20} className={`shrink-0 ${iconClassName}`} />
      {text}
    </span>
  );
}
