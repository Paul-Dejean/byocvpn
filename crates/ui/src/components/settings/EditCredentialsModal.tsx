import { useState } from "react";
import { openUrl } from "@tauri-apps/plugin-opener";
import { CloudProviderName, ProviderCredentials } from "../../types";
import { PROVIDER_SETUP_GUIDES } from "../../constants/providerSetup";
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
import { Button } from "../primitives/Button";
import { Link } from "../primitives/Link";
import { Modal, ModalFooter, ModalHeader } from "../primitives/Modal";
import { Spinner } from "../primitives/Spinner";

interface EditCredentialsModalProps {
  provider: CloudProviderName | null;
  onClose: () => void;
  onSave: (
    credentials: ProviderCredentials,
    previousCredentials: ProviderCredentials | null,
  ) => void;
}

export function EditCredentialsModal({ provider, onClose, onSave }: EditCredentialsModalProps) {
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
          onSave={onSave}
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
  onSave: (
    credentials: ProviderCredentials,
    previousCredentials: ProviderCredentials | null,
  ) => void;
}

function EditCredentialsForm({
  provider,
  existingCredentials,
  consoleUrl,
  onClose,
  onSave,
}: EditCredentialsFormProps) {
  const [values, setValues] = useState<CredentialFormValues>(() =>
    existingCredentials
      ? buildFormValuesFromCredentials(existingCredentials)
      : buildEmptyFormValues(provider),
  );
  const configuredSecretKeys = existingCredentials
    ? listConfiguredSecretKeys(existingCredentials)
    : [];
  const isFormValid = isCredentialFormValid(provider, values, configuredSecretKeys);

  function handleSave() {
    onSave(
      buildProviderCredentialsFromForm(provider, values, existingCredentials),
      existingCredentials,
    );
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
      </div>
      <ModalFooter
        leading={
          <Link size="sm" external onClick={() => void openUrl(consoleUrl)}>
            How to create an access key
          </Link>
        }
      >
        <Button variant="secondary" size="md" onClick={onClose}>
          Cancel
        </Button>
        <Button variant="primary" size="md" onClick={handleSave} disabled={!isFormValid}>
          Save
        </Button>
      </ModalFooter>
    </>
  );
}
