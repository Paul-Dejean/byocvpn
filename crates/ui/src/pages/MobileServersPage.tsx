import { Icon } from "../components/primitives/Icon";
import { IconName } from "../types/icons";
import { useServersPage } from "../hooks/useServersPage";
import { ServerList } from "../components/servers/ServerList";
import { EmptyServers } from "../components/servers/EmptyServers";
import { DeployServerModal } from "../components/deploy/DeployServerModal";
import { ProtectedStatusCard, UnprotectedStatusCard } from "../components/vpn/MobileStatusCards";
import { BlockedStatusCard } from "../components/vpn/BlockedStatusCard";
import { ErrorBanner } from "../components/common/ErrorBanner";
import { Button } from "../components/primitives/Button";
import { Spinner } from "../components/primitives/Spinner";

export function MobileServersPage() {
  const serversPage = useServersPage();
  const {
    configuredProviders,
    isDeployModalOpen,
    openDeployModal,
    closeDeployModal,
    instanceCount,
    connectedInstance,
    isBlocked,
    hasServers,
    isLoading,
    vpnStatus,
    vpnError,
    isConnecting,
    isDisconnecting,
    isDaemonRunning,
    onReconnect,
    onDisconnect,
  } = serversPage;

  return (
    <div className="flex h-full min-h-0 flex-col gap-4 overflow-y-auto">
      {isBlocked ? (
        <BlockedStatusCard
          droppedInstance={vpnStatus.instance}
          isReconnecting={isConnecting}
          isDisconnecting={isDisconnecting}
          onReconnect={() => void onReconnect()}
          onDisconnect={() => void onDisconnect()}
        />
      ) : connectedInstance ? (
        <ProtectedStatusCard
          connectedInstance={connectedInstance}
          metrics={vpnStatus.metrics}
          connectedAt={vpnStatus.connectedAt}
          isDisconnecting={isDisconnecting}
          isDaemonRunning={isDaemonRunning}
          onDisconnect={onDisconnect}
        />
      ) : (
        <UnprotectedStatusCard hasServers={hasServers} />
      )}

      {vpnError && <ErrorBanner error={vpnError} />}

      {isLoading && !hasServers ? (
        <div className="flex justify-center py-10">
          <Spinner size="md" />
        </div>
      ) : hasServers ? (
        <section className="flex flex-col gap-3">
          <header className="flex flex-col gap-1">
            <h1 className="text-body-sm font-medium text-fg-lighter">
              Active servers <span className="font-normal text-fg-medium">[{instanceCount}]</span>
            </h1>
            <p className="text-caption text-fg-medium">Terminate unused servers to stop charges.</p>
          </header>
          <ServerList serversPage={serversPage} />
          <Button
            variant="secondary"
            size="lg"
            onClick={openDeployModal}
            icon={<Icon name={IconName.PLUS} size={14} />}
            className="w-full"
          >
            Add server
          </Button>
        </section>
      ) : (
        <div className="flex py-6">
          <EmptyServers onDeploy={openDeployModal} />
        </div>
      )}

      <DeployServerModal
        isOpen={isDeployModalOpen}
        configuredProviders={configuredProviders}
        onClose={closeDeployModal}
      />
    </div>
  );
}
