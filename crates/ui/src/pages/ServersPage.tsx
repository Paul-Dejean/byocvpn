import { useServersPage } from "../hooks/useServersPage";
import { CloudProviderName } from "../types";
import { ServerList } from "../components/servers/ServerList";
import { EmptyServers } from "../components/servers/EmptyServers";
import { DeployServerModal } from "../components/deploy/DeployServerModal";
import { UnprotectedPanel } from "../components/vpn/UnprotectedPanel";
import { ProtectedPanel } from "../components/vpn/ProtectedPanel";
import { BlockedPanel } from "../components/vpn/BlockedPanel";
import { ErrorBanner } from "../components/common/ErrorBanner";
import { Panel, PanelHeader } from "../components/common/Panel";
import { Button } from "../components/primitives/Button";
import { SearchInput } from "../components/primitives/Input";
import { Spinner } from "../components/primitives/Spinner";

const STATUS_PANEL_WIDTH = 332;

interface ServersPageProps {
  firstConnectedProvider?: CloudProviderName | null;
}

export function ServersPage({ firstConnectedProvider = null }: ServersPageProps) {
  const serversPage = useServersPage();
  const {
    configuredProviders,
    isDeployModalOpen,
    openDeployModal,
    closeDeployModal,
    searchQuery,
    setSearchQuery,
    connectedInstance,
    firstRunningInstance,
    isBlocked,
    hasServers,
    isDeploying,
    isLoading,
    vpnStatus,
    vpnError,
    isConnecting,
    isDisconnecting,
    isDaemonRunning,
    onConnect,
    onReconnect,
    onDisconnect,
  } = serversPage;

  return (
    <div className="flex h-full min-h-0 gap-1">
      <Panel className="min-w-0 flex-1 gap-3">
        <PanelHeader
          className="py-1"
          title="Servers"
          description={
            hasServers
              ? "Servers running in your own cloud accounts."
              : "Servers you deploy will appear here."
          }
          action={
            hasServers ? (
              <Button variant="secondary" size="md" onClick={openDeployModal}>
                Deploy server
              </Button>
            ) : undefined
          }
        />

        <SearchInput
          value={searchQuery}
          onChange={setSearchQuery}
          placeholder="Search servers"
          aria-label="Search servers"
        />

        {vpnError && <ErrorBanner error={vpnError} />}

        {isLoading && !hasServers ? (
          <div className="flex flex-1 items-center justify-center">
            <Spinner size="md" />
          </div>
        ) : hasServers ? (
          <div className="flex min-h-0 flex-1 flex-col gap-3 overflow-y-auto">
            <ServerList serversPage={serversPage} />
          </div>
        ) : (
          <div className="flex flex-1 items-center justify-center">
            <EmptyServers onDeploy={openDeployModal} connectedProvider={firstConnectedProvider} />
          </div>
        )}
      </Panel>

      <Panel className="shrink-0 overflow-y-auto" style={{ width: STATUS_PANEL_WIDTH }}>
        {isBlocked ? (
          <BlockedPanel
            droppedInstance={vpnStatus.instance}
            isReconnecting={isConnecting}
            isDisconnecting={isDisconnecting}
            onReconnect={() => void onReconnect()}
            onDisconnect={() => void onDisconnect()}
          />
        ) : connectedInstance ? (
          <ProtectedPanel
            connectedInstance={connectedInstance}
            metrics={vpnStatus.metrics}
            connectedAt={vpnStatus.connectedAt}
            isDisconnecting={isDisconnecting}
            isDaemonRunning={isDaemonRunning}
            onDisconnect={() => void onDisconnect()}
          />
        ) : (
          <UnprotectedPanel
            hasServers={hasServers}
            isDeploying={isDeploying}
            runningInstance={firstRunningInstance}
            isConnecting={isConnecting}
            onConnect={(instance) => void onConnect(instance)}
          />
        )}
      </Panel>

      <DeployServerModal
        isOpen={isDeployModalOpen}
        configuredProviders={configuredProviders}
        onClose={closeDeployModal}
      />
    </div>
  );
}
