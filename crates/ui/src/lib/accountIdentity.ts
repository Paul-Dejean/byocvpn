import { ProviderIdentity } from "../bindings";
import { CloudProviderName } from "../types";
import { formatRelativeTime } from "./time";

const AWS_ACCOUNT_ID_GROUP_SIZE = 4;
const OCID_SUFFIX_LENGTH = 16;

export function describeAccountIdentity(
  provider: CloudProviderName,
  identity: ProviderIdentity,
): string {
  return `${describeAccount(provider, identity.accountId)} · Last synced ${formatRelativeTime(identity.verifiedAt)}`;
}

function describeAccount(provider: CloudProviderName, accountId: string): string {
  switch (provider) {
    case CloudProviderName.Aws:
      return `Account ${groupDigits(accountId)}`;
    case CloudProviderName.Azure:
      return `Subscription ${accountId}`;
    case CloudProviderName.Gcp:
      return `Project ${accountId}`;
    case CloudProviderName.Oracle:
      return `Tenancy ${shortenOcid(accountId)}`;
    default:
      return accountId;
  }
}

function groupDigits(accountId: string): string {
  const groups = accountId.match(new RegExp(`.{1,${AWS_ACCOUNT_ID_GROUP_SIZE}}`, "g"));
  return groups ? groups.join(" ") : accountId;
}

function shortenOcid(ocid: string): string {
  if (ocid.length <= OCID_SUFFIX_LENGTH) {
    return ocid;
  }
  return `…${ocid.slice(-OCID_SUFFIX_LENGTH)}`;
}
