import { Cloud } from "lucide-react";
import { PROVIDER_ORDER } from "../../constants/providers";
import { PROVIDER_SETUP_GUIDES } from "../../constants/providerSetup";
import { CloudProviderName } from "../../types";
import { ProviderListRow } from "../accounts/ProviderListRow";
import { Panel } from "../common/Panel";
import { Button } from "../primitives/Button";
import { IconTile } from "../primitives/IconTile";

interface ConnectAccountPanelProps {
  onConnectProvider: (provider: CloudProviderName) => void;
}

export function ConnectAccountPanel({ onConnectProvider }: ConnectAccountPanelProps) {
  return (
    <Panel padding="lg" className="h-full items-center justify-center">
      <div className="flex w-110 flex-col items-center gap-6">
        <div className="flex flex-col items-center gap-4 text-center">
          <IconTile>
            <Cloud size={24} />
          </IconTile>
          <div className="flex flex-col gap-1.5">
            <h2 className="text-body font-semibold text-fg-lighter">Connect a cloud account</h2>
            <p className="text-caption text-fg-moderate">
              ByocVPN runs servers in your own cloud. Your credentials stay on this device.
            </p>
          </div>
        </div>

        <div className="w-full divide-y divide-bd-medium rounded-lg bg-bg-light">
          {PROVIDER_ORDER.map((provider) => (
            <ProviderListRow
              key={provider}
              provider={provider}
              description={PROVIDER_SETUP_GUIDES[provider].connectDescription}
              trailing={
                <Button
                  variant="secondary"
                  size="sm"
                  onClick={() => onConnectProvider(provider)}
                  aria-label={`Connect ${PROVIDER_SETUP_GUIDES[provider].displayName}`}
                >
                  Connect
                </Button>
              }
            />
          ))}
        </div>
      </div>
    </Panel>
  );
}
