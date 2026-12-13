import { useState } from "react";
import { Icon } from "../primitives/Icon";
import { IconName } from "../../types/icons";
import { AppError, CloudProviderName, Permissions } from "../../types";
import { PROVIDER_POLICIES, PROVIDER_SETUP_GUIDES } from "../../constants/providerSetup";
import { ErrorBanner } from "../common/ErrorBanner";
import { Banner } from "../primitives/Banner";
import { Button } from "../primitives/Button";
import { Modal, ModalFooter, ModalHeader } from "../primitives/Modal";
import { Spinner } from "../primitives/Spinner";

interface VerifyPermissionsModalProps {
  provider: CloudProviderName | null;
  permissions: Permissions | null;
  isVerifying: boolean;
  error: AppError | null;
  onClose: () => void;
  onRetry: () => void;
}

const SIMULATE_POLICY_ACTION = "iam:SimulatePrincipalPolicy";

export function VerifyPermissionsModal({
  provider,
  permissions,
  isVerifying,
  error,
  onClose,
  onRetry,
}: VerifyPermissionsModalProps) {
  const [copied, setCopied] = useState(false);

  if (!provider) {
    return null;
  }

  const displayName = PROVIDER_SETUP_GUIDES[provider].displayName;
  const policyContent = PROVIDER_POLICIES[provider].content;
  const missingCount = permissions?.filter((status) => !status.granted).length ?? 0;
  const allGranted = permissions !== null && missingCount === 0;
  const isMissingSimulatePermission =
    provider === CloudProviderName.Aws &&
    error !== null &&
    error.operation === SIMULATE_POLICY_ACTION;

  async function handleCopyPolicy() {
    await navigator.clipboard.writeText(policyContent);
    setCopied(true);
    setTimeout(() => setCopied(false), 2000);
  }

  return (
    <Modal isOpen onClose={onClose}>
      <ModalHeader
        title="Verify permissions"
        subtitle={
          allGranted
            ? `Your ${displayName} key can create and manage servers.`
            : `Check that your ${displayName} key can create and manage servers.`
        }
      />
      <div className="flex min-h-0 flex-1 flex-col gap-6 overflow-y-auto">
        {isVerifying ? (
          <div className="flex items-center gap-2 text-body-sm text-fg-medium">
            <Spinner size="sm" />
            Verifying permissions
          </div>
        ) : isMissingSimulatePermission ? (
          <Banner variant="brand" title="Verification needs one extra permission">
            Your access key cannot call {SIMULATE_POLICY_ACTION}, which ByocVPN uses to ask AWS what
            the key is allowed to do. Deployments work without it; copy the IAM policy below to add
            it.
          </Banner>
        ) : error ? (
          <ErrorBanner error={error} />
        ) : (
          permissions && (
            <>
              {missingCount > 0 && (
                <Banner variant="warning">
                  {missingCount} {missingCount === 1 ? "permission" : "permissions"} missing.
                  ByocVPN can't deploy servers until {missingCount === 1 ? "it's" : "they're"}{" "}
                  added.
                </Banner>
              )}
              <PermissionsCard permissions={permissions} />
            </>
          )
        )}
      </div>
      <ModalFooter
        leading={
          allGranted ? undefined : (
            <Button variant="ghost" size="md" onClick={handleCopyPolicy}>
              {copied ? "Copied" : "Copy IAM policy"}
            </Button>
          )
        }
      >
        {allGranted ? (
          <>
            <Button variant="secondary" size="md" onClick={onRetry} loading={isVerifying}>
              Verify again
            </Button>
            <Button variant="primary" size="md" onClick={onClose}>
              Done
            </Button>
          </>
        ) : (
          <>
            <Button variant="secondary" size="md" onClick={onClose}>
              Close
            </Button>
            <Button variant="primary" size="md" onClick={onRetry} loading={isVerifying}>
              Verify again
            </Button>
          </>
        )}
      </ModalFooter>
    </Modal>
  );
}

function PermissionsCard({ permissions }: { permissions: Permissions }) {
  const [isGrantedOpen, setIsGrantedOpen] = useState(false);
  const missing = permissions.filter((status) => !status.granted);
  const granted = permissions.filter((status) => status.granted);

  return (
    <div className="flex flex-col gap-1.5 rounded-lg bg-bg-light p-3">
      <div className="flex items-center justify-between">
        <span className="text-caption font-medium text-fg-medium">Permissions</span>
        <span className="text-caption text-fg-moderate">
          {granted.length} of {permissions.length} granted
        </span>
      </div>
      {missing.map((status) => (
        <div key={status.permission} className="flex items-center gap-2">
          <Icon name={IconName.TIMES} size={16} className="shrink-0 text-icon-danger-medium" />
          <span className="text-caption text-fg-danger-medium">{status.permission}</span>
        </div>
      ))}
      {granted.length > 0 && (
        <>
          <button
            type="button"
            onClick={() => setIsGrantedOpen((previous) => !previous)}
            aria-expanded={isGrantedOpen}
            className={`flex items-center gap-2 text-left ${
              missing.length > 0 ? "border-t border-bd-lighter pt-2" : ""
            }`}
          >
            <Icon name={IconName.CHECK} size={16} className="shrink-0 text-icon-success-medium" />
            <span className="flex-1 text-caption font-medium text-fg-medium">
              {granted.length} permissions granted
            </span>
            {isGrantedOpen ? (
              <Icon name={IconName.ANGLE_DOWN} size={16} className="shrink-0 text-icon-medium" />
            ) : (
              <Icon name={IconName.ANGLE_RIGHT} size={16} className="shrink-0 text-icon-medium" />
            )}
          </button>
          {isGrantedOpen && (
            <ul className="flex flex-col gap-1.5 pl-5">
              {granted.map((status) => (
                <li key={status.permission} className="flex items-center gap-2">
                  <Icon
                    name={IconName.CHECK}
                    size={16}
                    className="shrink-0 text-icon-success-medium"
                  />
                  <span className="text-caption text-fg-medium">{status.permission}</span>
                </li>
              ))}
            </ul>
          )}
        </>
      )}
    </div>
  );
}
