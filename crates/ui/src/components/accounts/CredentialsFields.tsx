import { CloudProviderName } from "../../types";
import { readProjectIdFromServiceAccountJson } from "../../lib/serviceAccountJson";
import { FormField } from "../primitives/FormField";
import {
  CREDENTIAL_FIELDS,
  CredentialFieldDefinition,
  CredentialFieldKind,
  CredentialFormValues,
} from "./credentialFields";
import { FileDropzone } from "./FileDropzone";

interface CredentialsFieldsProps {
  provider: CloudProviderName;
  values: CredentialFormValues;
  configuredSecretKeys: string[];
  onChange: (values: CredentialFormValues) => void;
}

const GCP_PROJECT_ID_KEY = "projectId";
const GCP_SERVICE_ACCOUNT_KEY = "serviceAccountJson";

export function CredentialsFields({
  provider,
  values,
  configuredSecretKeys,
  onChange,
}: CredentialsFieldsProps) {
  function setValue(key: string, value: string) {
    onChange({ ...values, [key]: value });
  }

  function handleFileLoaded(field: CredentialFieldDefinition, content: string) {
    if (provider !== CloudProviderName.Gcp || field.key !== GCP_SERVICE_ACCOUNT_KEY) {
      return;
    }
    const parsedProjectId = readProjectIdFromServiceAccountJson(content);
    if (parsedProjectId && !(values[GCP_PROJECT_ID_KEY] ?? "").trim()) {
      onChange({ ...values, [field.key]: content, [GCP_PROJECT_ID_KEY]: parsedProjectId });
    }
  }

  return (
    <div className="flex flex-col gap-4">
      {CREDENTIAL_FIELDS[provider].map((field) => {
        const isConfigured = configuredSecretKeys.includes(field.key);
        if (field.kind === CredentialFieldKind.File) {
          return (
            <FileDropzone
              key={field.key}
              label={field.label}
              accept={field.accept ?? ""}
              value={values[field.key] ?? ""}
              onChange={(content) => setValue(field.key, content)}
              onFileLoaded={(content) => handleFileLoaded(field, content)}
              pastePlaceholder={field.placeholder}
              errorMessage={field.fileErrorMessage}
              alreadyConfigured={isConfigured}
            />
          );
        }
        const type = field.kind === CredentialFieldKind.Secret ? "password" : "text";
        if (isConfigured) {
          return (
            <FormField
              key={field.key}
              label={field.label}
              type={type}
              mono={field.mono ?? false}
              value={values[field.key] ?? ""}
              onChange={(value) => setValue(field.key, value)}
              placeholder="••••••••••••••••"
              hint="Leave blank to keep your current key. Stays on this device."
            />
          );
        }
        return (
          <FormField
            key={field.key}
            label={field.label}
            type={type}
            mono={field.mono ?? false}
            value={values[field.key] ?? ""}
            onChange={(value) => setValue(field.key, value)}
            placeholder={field.placeholder ?? ""}
          />
        );
      })}
    </div>
  );
}
