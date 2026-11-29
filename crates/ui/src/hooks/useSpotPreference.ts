import { useQuery, useQueryClient } from "@tanstack/react-query";
import { PROVIDER_METADATA } from "../constants/providers";
import { uiPreferencesQueryOptions, updateUiPreferences } from "../queries/uiPreferences";
import { CapacityMode, CloudProviderName } from "../types";

export function useSpotPreference() {
  const queryClient = useQueryClient();
  const { data: preferences } = useQuery(uiPreferencesQueryOptions);
  const isSpotPreferred = preferences?.spotPreferred ?? false;

  function selectCapacityMode(provider: CloudProviderName): CapacityMode {
    return isSpotPreferred && PROVIDER_METADATA[provider].supportsSpot
      ? CapacityMode.Spot
      : CapacityMode.OnDemand;
  }

  async function toggleSpotPreferred(): Promise<void> {
    await updateUiPreferences(queryClient, { spotPreferred: !isSpotPreferred });
  }

  return { isSpotPreferred, selectCapacityMode, toggleSpotPreferred };
}
