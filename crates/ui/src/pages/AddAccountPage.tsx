import { useState } from "react";
import { Icon } from "../components/primitives/Icon";
import { IconName } from "../types/icons";
import { toast } from "react-hot-toast";
import { JobProgressDrawer } from "../components/common/JobProgressDrawer";
import { ConnectAccountForm } from "../components/accounts/ConnectAccountForm";
import { ProviderChooser } from "../components/accounts/ProviderChooser";
import {
  buildEmptyFormValues,
  buildProviderCredentialsFromForm,
  CredentialFormValues,
  isCredentialFormValid,
} from "../components/accounts/credentialFields";
import { Button } from "../components/primitives/Button";
import { IconButton } from "../components/primitives/IconButton";
import { ProviderLogo } from "../components/providers/ProviderLogo";
import { PROVIDER_SETUP_GUIDES } from "../constants/providerSetup";
import { useAccounts } from "../hooks/useAccounts";
import { useCredentials } from "../hooks/useCredentials";
import { summarizeError } from "../lib/describeError";
import { CloudProviderName } from "../types";

interface AddAccountPageProps {
  initialProvider?: CloudProviderName | null;
  onNavigateBack: () => void;
  onAccountAdded: (provider: CloudProviderName) => void;
}

export function AddAccountPage({
  initialProvider = null,
  onNavigateBack,
  onAccountAdded,
}: AddAccountPageProps) {
  const [selectedProvider, setSelectedProvider] = useState<CloudProviderName | null>(
    initialProvider,
  );
  const [formValues, setFormValues] = useState<CredentialFormValues>(() =>
    initialProvider ? buildEmptyFormValues(initialProvider) : {},
  );
  const { isSaving, saveCredentials } = useCredentials();
  const {
    activeProvisionJob,
    isProvisionComplete,
    provisionError,
    provisionAccount,
    resetProvisionState,
  } = useAccounts({
    onFailed: (error) => toast.error(`Account setup failed: ${summarizeError(error)}`),
  });

  function handleSelectProvider(provider: CloudProviderName) {
    setSelectedProvider(provider);
    setFormValues(buildEmptyFormValues(provider));
  }

  function handleBack() {
    if (selectedProvider && initialProvider === null) {
      setSelectedProvider(null);
      return;
    }
    onNavigateBack();
  }

  async function handleConnect() {
    if (!selectedProvider) {
      return;
    }
    const saved = await saveCredentials(
      buildProviderCredentialsFromForm(selectedProvider, formValues, null),
    );
    if (saved) {
      void provisionAccount(selectedProvider);
    }
  }

  function handleCloseProvisionDrawer() {
    const provisioningStarted = activeProvisionJob !== null;
    const hasNoSteps = (activeProvisionJob?.steps ?? []).length === 0;
    const provider = activeProvisionJob?.provider ?? selectedProvider;
    resetProvisionState();
    if (provisioningStarted && (isProvisionComplete || hasNoSteps) && provider) {
      onAccountAdded(provider);
    }
  }

  const isFormValid =
    selectedProvider !== null && isCredentialFormValid(selectedProvider, formValues, []);

  return (
    <div className="flex h-full min-h-0 flex-col gap-3 rounded-xl bg-bg-moderate p-4 md:p-5">
      <header className="flex shrink-0 items-center gap-3">
        <IconButton size="sm" onClick={handleBack} aria-label="Back">
          <Icon name={IconName.ARROW_LEFT} size={20} />
        </IconButton>
        {selectedProvider && <ProviderLogo provider={selectedProvider} />}
        <div className="flex min-w-0 flex-col gap-0.5">
          <h1 className="text-body-sm font-medium text-fg-lighter">
            {selectedProvider
              ? `Connect ${PROVIDER_SETUP_GUIDES[selectedProvider].displayName}`
              : "Connect a cloud account"}
          </h1>
          <p className="text-caption text-fg-medium">
            Your credentials stay on this device. We never store them.
          </p>
        </div>
      </header>

      <div className="min-h-0 flex-1 overflow-y-auto pt-3 pb-6">
        <div className="mx-auto w-full max-w-140">
          {selectedProvider ? (
            <ConnectAccountForm
              provider={selectedProvider}
              values={formValues}
              onChange={setFormValues}
            />
          ) : (
            <ProviderChooser onSelectProvider={handleSelectProvider} />
          )}
        </div>
      </div>

      {selectedProvider && (
        <footer className="flex shrink-0 items-center justify-end gap-2 border-t border-bd-lighter pt-5">
          <Button variant="ghost" size="md" onClick={onNavigateBack} disabled={isSaving}>
            Cancel
          </Button>
          <Button
            variant="primary"
            size="md"
            onClick={handleConnect}
            loading={isSaving}
            disabled={!isFormValid}
          >
            {isSaving ? "Verifying…" : "Connect"}
          </Button>
        </footer>
      )}

      <JobProgressDrawer
        isOpen={activeProvisionJob !== null}
        onClose={handleCloseProvisionDrawer}
        provider={activeProvisionJob?.provider ?? selectedProvider ?? CloudProviderName.Aws}
        steps={activeProvisionJob?.steps ?? []}
        isComplete={isProvisionComplete}
        error={provisionError}
      />
    </div>
  );
}
