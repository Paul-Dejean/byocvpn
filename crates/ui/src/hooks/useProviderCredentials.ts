import { queryOptions, useQuery } from "@tanstack/react-query";
import { CloudProviderName, ProviderCredentials } from "../types";
import { loadCredentials } from "./useCredentials";

export const PROVIDER_CREDENTIALS_QUERY_KEY = "provider-credentials";

export function providerCredentialsQueryOptions(provider: CloudProviderName) {
  return queryOptions({
    queryKey: [PROVIDER_CREDENTIALS_QUERY_KEY, provider],
    queryFn: (): Promise<ProviderCredentials | null> => loadCredentials(provider),
    staleTime: 30_000,
  });
}

export function useProviderCredentials(provider: CloudProviderName | null, enabled = true) {
  const { data, isPending } = useQuery({
    ...providerCredentialsQueryOptions(provider ?? CloudProviderName.Aws),
    enabled: provider !== null && enabled,
  });
  return { credentials: data ?? null, isPending };
}
