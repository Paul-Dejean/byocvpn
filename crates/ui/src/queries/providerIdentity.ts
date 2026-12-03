import { queryOptions } from "@tanstack/react-query";
import { ProviderIdentity, commands } from "../bindings";
import { AppErrorException } from "../lib/appError";
import { CloudProviderName } from "../types";

export const PROVIDER_IDENTITY_QUERY_KEY = "provider-identity";

export function providerIdentityQueryOptions(provider: CloudProviderName) {
  return queryOptions({
    queryKey: [PROVIDER_IDENTITY_QUERY_KEY, provider],
    queryFn: () => fetchProviderIdentity(provider),
    staleTime: 30_000,
  });
}

async function fetchProviderIdentity(
  provider: CloudProviderName,
): Promise<ProviderIdentity | null> {
  const result = await commands.getProviderIdentity(provider);
  if (result.status === "error") {
    throw new AppErrorException(result.error);
  }
  return result.data;
}
