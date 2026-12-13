import { AppError, CloudProviderName } from "../types";

export const SIMULATE_POLICY_ACTION = "iam:SimulatePrincipalPolicy";

export function isPermissionCheckUnavailable(
  provider: CloudProviderName,
  error: AppError | null,
): boolean {
  return (
    provider === CloudProviderName.Aws &&
    error !== null &&
    error.operation === SIMULATE_POLICY_ACTION
  );
}
