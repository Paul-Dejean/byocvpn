import { useState } from "react";
import { openUrl } from "@tauri-apps/plugin-opener";
import { CloudProviderName, ProviderCredentials } from "../../types";
import { PROVIDER_SETUP_GUIDES } from "../../constants/providerSetup";
import { useCredentials } from "../../hooks/useCredentials";
import { useProviderCredentials } from "../../hooks/useProviderCredentials";
import {
  buildEmptyFormValues,
  buildFormValuesFromCredentials,
  buildProviderCredentialsFromForm,
  CredentialFormValues,
  isCredentialFormValid,
  listConfiguredSecretKeys,
} from "../accounts/credentialFields";
import { CredentialsFields } from "../accounts/CredentialsFields";
import { ErrorBanner } from "../common/ErrorBanner";
import { Button } from "../primitives/Button";
import { Link } from "../primitives/Link";
import { Modal, ModalFooter, ModalHeader } from "../primitives/Modal";
import { Spinner } from "../primitives/Spinner";

interface EditCredentialsModalProps {
  provider: CloudProviderName | null;
  onClose: () => void;
  onSaved: (provider: CloudProviderName) => void;
}

export function EditCredentialsModal({ provider, onClose, onSaved }: EditCredentialsModalProps) {
  const { credentials, isPending } = useProviderCredentials(provider);

  if (!provider) {
    return null;
  }

  const guide = PROVIDER_SETUP_GUIDES[provider];

  return (
    <Modal isOpen onClose={onClose}>
      <ModalHeader
        title={`Edit ${guide.displayName} credentials`}
        subtitle="Update the access key ByocVPN uses for this account."
      />
      {isPending ? (
        <div className="flex justify-center py-6">
          <Spinner size="md" />
        </div>
      ) : (
        <EditCredentialsForm
          key={provider}
          provider={provider}
          existingCredentials={credentials}
          consoleUrl={guide.consoleUrl}
          onClose={onClose}
          onSaved={onSaved}
        />
      )}
    </Modal>
  );
}

interface EditCredentialsFormProps {
  provider: CloudProviderName;
  existingCredentials: ProviderCredentials | null;
  consoleUrl: string;
  onClose: () => void;
  onSaved: (provider: CloudProviderName) => void;
}

function EditCredentialsForm({
  provider,
  existingCredentials,
  consoleUrl,
  onClose,
  onSaved,
}: EditCredentialsFormProps) {
  const { isSaving, error, saveCredentials, clearError } = useCredentials();
  const [values, setValues] = useState<CredentialFormValues>(() =>
    existingCredentials
      ? buildFormValuesFromCredentials(existingCredentials)
      : buildEmptyFormValues(provider),
  );
  const configuredSecretKeys = existingCredentials
    ? listConfiguredSecretKeys(existingCredentials)
    : [];
  const isFormValid = isCredentialFormValid(provider, values, configuredSecretKeys);

  function handleClose() {
    clearError();
    onClose();
  }

  async function handleSave() {
    const saved = await saveCredentials(
      buildProviderCredentialsFromForm(provider, values, existingCredentials),
    );
    if (saved) {
      onSaved(provider);
    }
  }

  return (
    <>
      <div className="flex min-h-0 flex-1 flex-col gap-4 overflow-y-auto">
        <CredentialsFields
          provider={provider}
          values={values}
          configuredSecretKeys={configuredSecretKeys}
          onChange={setValues}
        />
        {error && <ErrorBanner error={error} />}
      </div>
      <ModalFooter
        leading={
          <Link size="sm" external onClick={() => void openUrl(consoleUrl)}>
            How to create an access key
          </Link>
        }
      >
        <Button variant="secondary" size="md" onClick={handleClose}>
          Cancel
        </Button>
        <Button
          variant="primary"
          size="md"
          onClick={handleSave}
          loading={isSaving}
          disabled={!isFormValid}
        >
          Save
        </Button>
      </ModalFooter>
    </>
  );
}
