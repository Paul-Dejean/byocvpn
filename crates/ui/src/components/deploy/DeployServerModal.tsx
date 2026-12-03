import { useState } from "react";
import { X } from "lucide-react";
import { CloudProviderName, Region } from "../../types";
import { PROVIDER_METADATA } from "../../constants/providers";
import { useDeployments } from "../../contexts/DeploymentsContext";
import { useLastDeployProvider } from "../../hooks/useLastDeployProvider";
import { useSpotPreference } from "../../hooks/useSpotPreference";
import { Button } from "../primitives/Button";
import { IconButton } from "../primitives/IconButton";
import { SearchInput } from "../primitives/Input";
import { Link } from "../primitives/Link";
import { Modal, ModalHeader } from "../primitives/Modal";
import { Select, SelectOption } from "../primitives/Select";
import { Spinner } from "../primitives/Spinner";
import { RegionList } from "../regions/RegionList";

const MODAL_WIDTH = 624;
const PROVIDER_SELECT_WIDTH = 216;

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
    (candidate) => ({ value: candidate, label: PROVIDER_METADATA[candidate].shortLabel }),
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
    <Modal isOpen={isOpen} onClose={handleClose} width={MODAL_WIDTH} className="h-156">
      <ModalHeader
        title="Select servers"
        subtitle={`Pick a location to deploy your server on ${providerLabel}.`}
        action={
          <IconButton size="sm" onClick={handleClose} aria-label="Close">
            <X size={16} />
          </IconButton>
        }
      />

      <div className="flex items-center gap-2">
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

      <div className="flex items-center justify-between">
        <span className="text-body-sm text-fg-lighter">
          {selectedRegion ? "1 selected" : "0 selected"}
        </span>
        <Link size="sm" onClick={() => setSelectedRegion(null)} disabled={selectedRegion === null}>
          Clear
        </Link>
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

      <footer className="flex items-center justify-between gap-4 border-t border-bd-moderate pt-4">
        <p className="text-caption text-fg-moderate">
          Billed by {providerLabel} while the server runs. The ledger tracks the exact cost.
        </p>
        <Button variant="primary" size="md" onClick={onDeploy} disabled={selectedRegion === null}>
          Deploy
        </Button>
      </footer>
    </Modal>
  );
}
