import { useQuery } from "@tanstack/react-query";
import { CloudProviderName } from "../../types";
import { PROVIDER_ORDER } from "../../constants/providers";
import { PROVIDER_SETUP_GUIDES } from "../../constants/providerSetup";
import { configuredProvidersQueryOptions } from "../../queries/configuredProviders";
import { Button } from "../primitives/Button";
import { Spinner } from "../primitives/Spinner";
import { ProviderListRow } from "./ProviderListRow";

interface ProviderChooserProps {
  onSelectProvider: (provider: CloudProviderName) => void;
}

export function ProviderChooser({ onSelectProvider }: ProviderChooserProps) {
  const { data: configuredProviders, isPending } = useQuery(configuredProvidersQueryOptions);
  const availableProviders = PROVIDER_ORDER.filter(
    (provider) => !(configuredProviders ?? []).includes(provider),
  );

  if (isPending) {
    return (
      <div className="flex justify-center py-8">
        <Spinner size="md" />
      </div>
    );
  }

  if (availableProviders.length === 0) {
    return (
      <p className="text-body-sm text-fg-moderate">
        Every supported cloud provider is already connected.
      </p>
    );
  }

  return (
    <div className="divide-y divide-bd-medium rounded-lg bg-bg-light">
      {availableProviders.map((provider) => (
        <ProviderListRow
          key={provider}
          provider={provider}
          description={PROVIDER_SETUP_GUIDES[provider].connectDescription}
          trailing={
            <Button variant="secondary" size="sm" onClick={() => onSelectProvider(provider)}>
              Connect
            </Button>
          }
        />
      ))}
    </div>
  );
}
