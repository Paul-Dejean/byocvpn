import { useState } from "react";
import { Icon } from "../primitives/Icon";
import { IconName } from "../../types/icons";
import { CloudProviderName, Region } from "../../types";
import { PROVIDER_METADATA } from "../../constants/providers";
import { useDeployments } from "../../contexts/DeploymentsContext";
import { useLastDeployProvider } from "../../hooks/useLastDeployProvider";
import { useSpotPreference } from "../../hooks/useSpotPreference";
import { Button } from "../primitives/Button";
import { IconButton } from "../primitives/IconButton";
import { SearchInput } from "../primitives/Input";
import { Modal } from "../primitives/Modal";
import { Select, SelectOption } from "../primitives/Select";
import { Spinner } from "../primitives/Spinner";
import { ProviderIcon } from "../providers/ProviderIcon";
import { RegionList } from "../regions/RegionList";

const MODAL_WIDTH = 626;
const PROVIDER_SELECT_WIDTH = 220;

interface DeployServerModalProps {
  isOpen: boolean;
  configuredProviders: CloudProviderName[];
  onClose: () => void;
}

export function DeployServerModal({
  isOpen,
  configuredProviders,
  onClose,
}: DeployServerModalProps) {
  const { startDeployment } = useDeployments();
  const { provider, isLoading, selectProvider } = useLastDeployProvider(configuredProviders);
  const { selectCapacityMode } = useSpotPreference();
  const [searchQuery, setSearchQuery] = useState("");
  const [selectedRegion, setSelectedRegion] = useState<Region | null>(null);

  const providerOptions: SelectOption<CloudProviderName>[] = configuredProviders.map(
    (candidate) => ({
      value: candidate,
      label: PROVIDER_METADATA[candidate].shortLabel,
      icon: <ProviderIcon provider={candidate} className="size-4" />,
    }),
  );
  const providerLabel = provider ? PROVIDER_METADATA[provider].shortLabel : "your cloud";

  function onSelectProvider(nextProvider: CloudProviderName) {
    setSelectedRegion(null);
    void selectProvider(nextProvider);
  }

  function handleClose() {
    setSearchQuery("");
    setSelectedRegion(null);
    onClose();
  }

  function onDeploy() {
    if (!provider || !selectedRegion) {
      return;
    }
    startDeployment(provider, selectedRegion, selectCapacityMode(provider));
    handleClose();
  }

  return (
    <Modal
      isOpen={isOpen}
      onClose={handleClose}
      width={MODAL_WIDTH}
      spacing="list"
      className="h-[625px]"
    >
      <header className="flex shrink-0 items-start justify-between gap-3 px-2 py-1">
        <div className="flex min-w-0 flex-col gap-1">
          <h2 className="text-body-sm font-medium text-fg-lighter">Select servers</h2>
          <p className="text-caption text-fg-medium">
            Pick a location to deploy your server on {providerLabel}.
          </p>
        </div>
        <IconButton size="md" onClick={handleClose} aria-label="Close">
          <Icon name={IconName.CLOSE} size={16} className="text-icon-moderate" />
        </IconButton>
      </header>

      <div className="flex shrink-0 items-center gap-2 px-2">
        <SearchInput
          value={searchQuery}
          onChange={setSearchQuery}
          aria-label="Search regions"
          className="flex-1"
        />
        {provider && (
          <Select
            value={provider}
            options={providerOptions}
            onChange={onSelectProvider}
            ariaLabel="Cloud provider"
            width={PROVIDER_SELECT_WIDTH}
          />
        )}
      </div>

      {isLoading || provider === null ? (
        <div className="flex flex-1 items-center justify-center">
          <Spinner size="md" />
        </div>
      ) : (
        <RegionList
          key={provider}
          provider={provider}
          searchQuery={searchQuery}
          selectedRegion={selectedRegion}
          onSelectRegion={setSelectedRegion}
        />
      )}

      <footer className="flex shrink-0 items-center justify-between gap-3 border-t border-bd-medium px-2 pt-5">
        <p className="min-w-0 flex-1 text-caption text-fg-medium">
          Billed by {providerLabel} while the server runs. The ledger tracks the exact cost.
        </p>
        <Button variant="primary" size="md" onClick={onDeploy} disabled={selectedRegion === null}>
          Deploy
        </Button>
      </footer>
    </Modal>
  );
}
