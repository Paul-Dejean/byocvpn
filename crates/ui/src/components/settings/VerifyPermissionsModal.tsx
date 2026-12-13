import { AppError, CloudProviderName, Permissions } from "../../types";
import { PROVIDER_SETUP_GUIDES } from "../../constants/providerSetup";
import { isPermissionCheckUnavailable, SIMULATE_POLICY_ACTION } from "../../lib/permissions";
import { CopyPolicyButton } from "../accounts/CopyPolicyButton";
import { PermissionsCard } from "../accounts/PermissionsCard";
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

export function VerifyPermissionsModal({
  provider,
  permissions,
  isVerifying,
  error,
  onClose,
  onRetry,
}: VerifyPermissionsModalProps) {
  if (!provider) {
    return null;
  }

  const displayName = PROVIDER_SETUP_GUIDES[provider].displayName;
  const missingCount = permissions?.filter((status) => !status.granted).length ?? 0;
  const allGranted = permissions !== null && missingCount === 0;
  const isMissingSimulatePermission = isPermissionCheckUnavailable(provider, error);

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
      <ModalFooter leading={allGranted ? undefined : <CopyPolicyButton provider={provider} />}>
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
