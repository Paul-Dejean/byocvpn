import { CloudProviderName, ProviderCredentials } from "../../types";

export enum CredentialFieldKind {
  Text = "text",
  Secret = "secret",
  File = "file",
}

export interface CredentialFieldDefinition {
  key: string;
  label: string;
  kind: CredentialFieldKind;
  placeholder?: string;
  mono?: boolean;
  accept?: string;
  fileErrorMessage?: string;
}

export type CredentialFormValues = Record<string, string>;

export const CREDENTIAL_FIELDS: Record<CloudProviderName, CredentialFieldDefinition[]> = {
  [CloudProviderName.Aws]: [
    {
      key: "accessKeyId",
      label: "Access key ID",
      kind: CredentialFieldKind.Text,
      placeholder: "AKIAIOSFODNN7EXAMPLE",
      mono: true,
    },
    { key: "secretAccessKey", label: "Secret access key", kind: CredentialFieldKind.Secret },
  ],
  [CloudProviderName.Oracle]: [
    {
      key: "tenancyOcid",
      label: "Tenancy OCID",
      kind: CredentialFieldKind.Text,
      placeholder: "ocid1.tenancy.oc1..aaaa…",
      mono: true,
    },
    {
      key: "userOcid",
      label: "User OCID",
      kind: CredentialFieldKind.Text,
      placeholder: "ocid1.user.oc1..aaaa…",
      mono: true,
    },
    {
      key: "fingerprint",
      label: "Key fingerprint",
      kind: CredentialFieldKind.Text,
      placeholder: "12:34:56:78:9a:bc:de:f0:…",
      mono: true,
    },
    {
      key: "region",
      label: "Home region",
      kind: CredentialFieldKind.Text,
      placeholder: "eu-frankfurt-1",
      mono: true,
    },
    {
      key: "privateKeyPem",
      label: "Private key (.pem)",
      kind: CredentialFieldKind.File,
      accept: ".pem",
      placeholder: "-----BEGIN RSA PRIVATE KEY-----",
      fileErrorMessage: "Not a valid private key. Choose a .pem file.",
    },
  ],
  [CloudProviderName.Gcp]: [
    {
      key: "projectId",
      label: "Project ID",
      kind: CredentialFieldKind.Text,
      placeholder: "my-project-123456",
      mono: true,
    },
    {
      key: "serviceAccountJson",
      label: "Service account key (.json)",
      kind: CredentialFieldKind.File,
      accept: ".json,application/json",
      placeholder: '{"type":"service_account","project_id":"…"}',
      fileErrorMessage: "Not a valid service account key. Choose a .json file.",
    },
  ],
  [CloudProviderName.Azure]: [
    {
      key: "subscriptionId",
      label: "Subscription ID",
      kind: CredentialFieldKind.Text,
      placeholder: "00000000-0000-0000-0000-000000000000",
      mono: true,
    },
    {
      key: "tenantId",
      label: "Tenant ID",
      kind: CredentialFieldKind.Text,
      placeholder: "00000000-0000-0000-0000-000000000000",
      mono: true,
    },
    {
      key: "applicationId",
      label: "Application ID",
      kind: CredentialFieldKind.Text,
      placeholder: "00000000-0000-0000-0000-000000000000",
      mono: true,
    },
    { key: "secretValue", label: "Client secret", kind: CredentialFieldKind.Secret },
  ],
};

export function buildEmptyFormValues(provider: CloudProviderName): CredentialFormValues {
  return Object.fromEntries(CREDENTIAL_FIELDS[provider].map((field) => [field.key, ""]));
}

export function buildFormValuesFromCredentials(
  credentials: ProviderCredentials,
): CredentialFormValues {
  const values = buildEmptyFormValues(credentials.provider);
  for (const field of CREDENTIAL_FIELDS[credentials.provider]) {
    const existingValue = readCredentialValue(credentials, field.key);
    values[field.key] =
      field.kind === CredentialFieldKind.Secret || field.kind === CredentialFieldKind.File
        ? ""
        : existingValue;
  }
  return values;
}

export function listConfiguredSecretKeys(credentials: ProviderCredentials): string[] {
  return CREDENTIAL_FIELDS[credentials.provider]
    .filter((field) => field.kind !== CredentialFieldKind.Text)
    .filter((field) => readCredentialValue(credentials, field.key).length > 0)
    .map((field) => field.key);
}

export function isCredentialFormValid(
  provider: CloudProviderName,
  values: CredentialFormValues,
  configuredSecretKeys: string[],
): boolean {
  return CREDENTIAL_FIELDS[provider].every((field) => {
    const hasValue = (values[field.key] ?? "").trim().length > 0;
    return hasValue || configuredSecretKeys.includes(field.key);
  });
}

export function buildProviderCredentialsFromForm(
  provider: CloudProviderName,
  values: CredentialFormValues,
  existingCredentials: ProviderCredentials | null,
): ProviderCredentials {
  const trimmed = Object.fromEntries(
    CREDENTIAL_FIELDS[provider].map((field) => [
      field.key,
      resolveFieldValue(field, values, existingCredentials),
    ]),
  );
  switch (provider) {
    case CloudProviderName.Aws:
      return {
        provider,
        accessKeyId: trimmed.accessKeyId ?? "",
        secretAccessKey: trimmed.secretAccessKey ?? "",
      };
    case CloudProviderName.Oracle:
      return {
        provider,
        tenancyOcid: trimmed.tenancyOcid ?? "",
        userOcid: trimmed.userOcid ?? "",
        fingerprint: trimmed.fingerprint ?? "",
        privateKeyPem: trimmed.privateKeyPem ?? "",
        region: trimmed.region ?? "",
      };
    case CloudProviderName.Gcp:
      return {
        provider,
        projectId: trimmed.projectId ?? "",
        serviceAccountJson: trimmed.serviceAccountJson ?? "",
      };
    case CloudProviderName.Azure:
      return {
        provider,
        subscriptionId: trimmed.subscriptionId ?? "",
        tenantId: trimmed.tenantId ?? "",
        applicationId: trimmed.applicationId ?? "",
        secretValue: trimmed.secretValue ?? "",
      };
    default:
      throw new Error("Unsupported cloud provider");
  }
}

function resolveFieldValue(
  field: CredentialFieldDefinition,
  values: CredentialFormValues,
  existingCredentials: ProviderCredentials | null,
): string {
  const enteredValue = (values[field.key] ?? "").trim();
  if (enteredValue.length > 0 || existingCredentials === null) {
    return enteredValue;
  }
  if (field.kind === CredentialFieldKind.File || field.kind === CredentialFieldKind.Secret) {
    return readCredentialValue(existingCredentials, field.key);
  }
  return enteredValue;
}

function readCredentialValue(credentials: ProviderCredentials, key: string): string {
  const record: Record<string, unknown> = credentials;
  const value = record[key];
  return typeof value === "string" ? value : "";
}
