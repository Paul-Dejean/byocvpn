import { Plus, Server } from "lucide-react";
import { PROVIDER_METADATA } from "../../constants/providers";
import { CloudProviderName } from "../../types";
import { Button } from "../primitives/Button";
import { EmptyState } from "../primitives/EmptyState";

interface EmptyServersProps {
  onDeploy: () => void;
  connectedProvider?: CloudProviderName | null;
}

export function EmptyServers({ onDeploy, connectedProvider = null }: EmptyServersProps) {
  const title = connectedProvider ? "Deploy your first server" : "No servers yet";
  const description = connectedProvider
    ? `${PROVIDER_METADATA[connectedProvider].shortLabel} is connected. Pick a location to deploy your first server.`
    : "Deploy a server in your own cloud account to start browsing privately.";

  return (
    <EmptyState
      icon={<Server size={24} />}
      title={title}
      description={description}
      action={
        <Button variant="primary" size="md" onClick={onDeploy} icon={<Plus size={16} />}>
          Deploy server
        </Button>
      }
    />
  );
}
