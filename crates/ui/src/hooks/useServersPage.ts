import { useState } from "react";
import { useQuery } from "@tanstack/react-query";
import { Instance, InstanceState, SpawnJobStatus } from "../types";
import { useInstances } from "./useInstances";
import { useVpnConnectionContext } from "../contexts/VpnConnectionContext";
import { DeploymentStatus, useDeployments } from "../contexts/DeploymentsContext";
import { describeServerLocation } from "../lib/serverLocation";
import { PROVIDER_METADATA } from "../constants/providers";
import { configuredProvidersQueryOptions } from "../queries/configuredProviders";

export function useServersPage() {
  const [isDeployModalOpen, setIsDeployModalOpen] = useState(false);
  const [searchQuery, setSearchQuery] = useState("");

  const { data: configuredProviders = [] } = useQuery(configuredProvidersQueryOptions);
  const {
    instances,
    pendingSpawnJobs,
    isLoading,
    terminatingInstanceId,
    terminateInstance,
    dismissSpawnJob,
  } = useInstances();
  const { deployments, dismissDeployment } = useDeployments();

  const {
    vpnStatus,
    isConnecting,
    isDisconnecting,
    isDaemonRunning,
    error: vpnError,
    connectToVpn,
    reconnectToVpn,
    disconnectFromVpn,
    clearError,
  } = useVpnConnectionContext();

  const activeDeployments = deployments.filter(
    (deployment) => deployment.status !== DeploymentStatus.COMPLETE,
  );
  const trackedJobIds = new Set(
    activeDeployments
      .map((deployment) => deployment.jobId)
      .filter((jobId): jobId is string => jobId !== null),
  );
  const untrackedSpawnJobs = pendingSpawnJobs.filter(
    (spawnJob) => !trackedJobIds.has(spawnJob.jobId),
  );
  const visibleInstances = instances.filter(
    (instance) => instance.spawnId === null || !trackedJobIds.has(instance.spawnId),
  );
  const filteredInstances = visibleInstances.filter((instance) =>
    matchesSearch(instance, searchQuery),
  );

  const connectedInstance = vpnStatus.state === "connected" ? vpnStatus.instance : null;
  const isBlocked = vpnStatus.state === "blocked";
  const hasServers =
    visibleInstances.length > 0 || untrackedSpawnJobs.length > 0 || activeDeployments.length > 0;
  const isDeploying =
    untrackedSpawnJobs.some((spawnJob) => spawnJob.status !== SpawnJobStatus.Failed) ||
    activeDeployments.some((deployment) => deployment.status !== DeploymentStatus.FAILED);
  const firstRunningInstance =
    visibleInstances.find((instance) => instance.state === InstanceState.Running) ?? null;

  async function onConnect(instance: Instance) {
    clearError();
    await connectToVpn(instance);
  }

  async function onTerminate(instance: Instance) {
    clearError();
    if (connectedInstance?.instanceId === instance.id) {
      const didDisconnect = await disconnectFromVpn();
      if (!didDisconnect) {
        return;
      }
    }
    await terminateInstance(instance.id, instance.region, instance.provider);
  }

  function onDismissDeployment(deploymentId: string, jobId: string | null) {
    if (jobId) {
      void dismissSpawnJob(jobId);
    }
    dismissDeployment(deploymentId);
  }

  return {
    configuredProviders,
    isDeployModalOpen,
    openDeployModal: () => setIsDeployModalOpen(true),
    closeDeployModal: () => setIsDeployModalOpen(false),
    searchQuery,
    setSearchQuery,
    instanceCount: instances.length,
    activeDeployments,
    untrackedSpawnJobs,
    visibleInstances,
    filteredInstances,
    connectedInstance,
    firstRunningInstance,
    isBlocked,
    hasServers,
    isDeploying,
    isLoading,
    terminatingInstanceId,
    vpnStatus,
    vpnError,
    isConnecting,
    isDisconnecting,
    isDaemonRunning,
    onConnect,
    onTerminate,
    onReconnect: reconnectToVpn,
    onDisconnect: disconnectFromVpn,
    onDismissDeployment,
    onDismissSpawnJob: dismissSpawnJob,
  };
}

export type ServersPageState = ReturnType<typeof useServersPage>;

function matchesSearch(instance: Instance, searchQuery: string): boolean {
  const query = searchQuery.trim().toLowerCase();
  if (query.length === 0) {
    return true;
  }
  const location = describeServerLocation(instance.provider, instance.region);
  const haystack = [
    location.countryName,
    location.city,
    instance.region,
    PROVIDER_METADATA[instance.provider].shortLabel,
    PROVIDER_METADATA[instance.provider].label,
  ];
  return haystack.some((candidate) => candidate.toLowerCase().includes(query));
}
