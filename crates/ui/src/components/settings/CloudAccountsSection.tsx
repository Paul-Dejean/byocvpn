import { useState } from "react";
import { useQuery } from "@tanstack/react-query";
import { CloudProviderName, ProviderCredentials } from "../../types";
import { PROVIDER_ORDER } from "../../constants/providers";
import { useAccountSetup } from "../../hooks/useAccountSetup";
import { usePermissions } from "../../hooks/usePermissions";
import { configuredProvidersQueryOptions } from "../../queries/configuredProviders";
import { AccountSetupStage } from "../../types/accountSetup";
import { AccountSetupModal } from "../accounts/AccountSetupModal";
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

  const { setupState, setUpAccount, resetSetup } = useAccountSetup();
  const { permissions, isVerifying, error, verifyPermissions, clearPermissions } = usePermissions();

  function handleVerify(provider: CloudProviderName) {
    setVerifyingProvider(provider);
    void verifyPermissions(provider);
  }

  function handleCloseVerify() {
    setVerifyingProvider(null);
    clearPermissions();
  }

  function handleSaveCredentials(
    credentials: ProviderCredentials,
    previousCredentials: ProviderCredentials | null,
  ) {
    void setUpAccount(credentials, previousCredentials);
  }

  function handleCloseEdit() {
    if (setupState.stage === AccountSetupStage.IDLE) {
      setEditingProvider(null);
    }
  }

  function handleSetupDone() {
    resetSetup();
    setEditingProvider(null);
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
        onClose={handleCloseEdit}
        onSave={handleSaveCredentials}
      />
      {editingProvider && (
        <AccountSetupModal
          provider={editingProvider}
          setupState={setupState}
          onDone={handleSetupDone}
          onBack={resetSetup}
        />
      )}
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
    </>
  );
}
