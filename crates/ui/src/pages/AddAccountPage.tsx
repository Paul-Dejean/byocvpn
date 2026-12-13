import { useState } from "react";
import { Icon } from "../components/primitives/Icon";
import { IconName } from "../types/icons";
import { AccountSetupModal } from "../components/accounts/AccountSetupModal";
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
import { useAccountSetup } from "../hooks/useAccountSetup";
import { CloudProviderName } from "../types";
import { AccountSetupStage } from "../types/accountSetup";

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
  const { setupState, setUpAccount, resetSetup } = useAccountSetup();
  const isSettingUp = setupState.stage === AccountSetupStage.SETTING_UP;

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
    await setUpAccount(buildProviderCredentialsFromForm(selectedProvider, formValues, null));
  }

  function handleSetupDone() {
    if (!selectedProvider) {
      return;
    }
    resetSetup();
    onAccountAdded(selectedProvider);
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
          <Button variant="ghost" size="md" onClick={onNavigateBack} disabled={isSettingUp}>
            Cancel
          </Button>
          <Button
            variant="primary"
            size="md"
            onClick={handleConnect}
            disabled={!isFormValid || isSettingUp}
          >
            Connect
          </Button>
        </footer>
      )}

      {selectedProvider && (
        <AccountSetupModal
          provider={selectedProvider}
          setupState={setupState}
          onDone={handleSetupDone}
          onBack={resetSetup}
        />
      )}
    </div>
  );
}
