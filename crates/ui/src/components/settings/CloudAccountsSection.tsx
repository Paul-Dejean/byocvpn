import { useState } from "react";
import { useQuery } from "@tanstack/react-query";
import { toast } from "react-hot-toast";
import { CloudProviderName } from "../../types";
import { PROVIDER_ORDER } from "../../constants/providers";
import { useAccounts } from "../../hooks/useAccounts";
import { usePermissions } from "../../hooks/usePermissions";
import { summarizeError } from "../../lib/describeError";
import { configuredProvidersQueryOptions } from "../../queries/configuredProviders";
import { JobProgressDrawer } from "../common/JobProgressDrawer";
import { CloudAccountRow } from "./CloudAccountRow";
import { DeleteCredentialsModal } from "./DeleteCredentialsModal";
import { EditCredentialsModal } from "./EditCredentialsModal";
import { SettingsSection } from "./SettingsSection";
import { VerifyPermissionsModal } from "./VerifyPermissionsModal";

interface CloudAccountsSectionProps {
  onNavigateToAddAccount: (provider: CloudProviderName) => void;
}

export function CloudAccountsSection({ onNavigateToAddAccount }: CloudAccountsSectionProps) {
  const { data: configuredProviders = [] } = useQuery(configuredProvidersQueryOptions);
  const [editingProvider, setEditingProvider] = useState<CloudProviderName | null>(null);
  const [deletingProvider, setDeletingProvider] = useState<CloudProviderName | null>(null);
  const [verifyingProvider, setVerifyingProvider] = useState<CloudProviderName | null>(null);

  const {
    activeProvisionJob,
    isProvisionComplete,
    provisionError,
    provisionAccount,
    resetProvisionState,
  } = useAccounts({
    onFailed: (error) => toast.error(`Account setup failed: ${summarizeError(error)}`),
  });
  const { permissions, isVerifying, error, verifyPermissions, clearPermissions } = usePermissions();

  function handleVerify(provider: CloudProviderName) {
    setVerifyingProvider(provider);
    void verifyPermissions(provider);
  }

  function handleCloseVerify() {
    setVerifyingProvider(null);
    clearPermissions();
  }

  function handleCredentialsSaved(provider: CloudProviderName) {
    setEditingProvider(null);
    void provisionAccount(provider);
  }

  return (
    <>
      <SettingsSection title="Cloud accounts">
        {PROVIDER_ORDER.map((provider) => (
          <CloudAccountRow
            key={provider}
            provider={provider}
            isConnected={configuredProviders.includes(provider)}
            canVerify={provider !== CloudProviderName.Oracle}
            onConnect={() => onNavigateToAddAccount(provider)}
            onVerify={() => handleVerify(provider)}
            onEdit={() => setEditingProvider(provider)}
            onDelete={() => setDeletingProvider(provider)}
          />
        ))}
      </SettingsSection>

      <EditCredentialsModal
        provider={editingProvider}
        onClose={() => setEditingProvider(null)}
        onSaved={handleCredentialsSaved}
      />
      <DeleteCredentialsModal
        provider={deletingProvider}
        onClose={() => setDeletingProvider(null)}
        onDeleted={() => setDeletingProvider(null)}
      />
      <VerifyPermissionsModal
        provider={verifyingProvider}
        permissions={permissions}
        isVerifying={isVerifying}
        error={error}
        onClose={handleCloseVerify}
        onRetry={() => {
          if (verifyingProvider) {
            void verifyPermissions(verifyingProvider);
          }
        }}
      />
      <JobProgressDrawer
        isOpen={activeProvisionJob !== null}
        onClose={resetProvisionState}
        provider={activeProvisionJob?.provider ?? CloudProviderName.Aws}
        steps={activeProvisionJob?.steps ?? []}
        isComplete={isProvisionComplete}
        error={provisionError}
      />
    </>
  );
}
