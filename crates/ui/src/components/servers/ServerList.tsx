import { SpawnJobStatus } from "../../types";
import { DeploymentStatus } from "../../contexts/DeploymentsContext";
import { ServersPageState } from "../../hooks/useServersPage";
import { summarizeSpawnJobSteps } from "../../lib/deploymentSteps";
import { DeploymentRow } from "./DeploymentRow";
import { ServerGroup } from "./ServerGroup";
import { ServerRow } from "./ServerRow";

interface ServerListProps {
  serversPage: ServersPageState;
}

export function ServerList({ serversPage }: ServerListProps) {
  const {
    activeDeployments,
    untrackedSpawnJobs,
    filteredInstances,
    connectedInstance,
    isConnecting,
    terminatingInstanceId,
    onConnect,
    onTerminate,
    onDismissDeployment,
    onDismissSpawnJob,
  } = serversPage;

  const deployingCount = activeDeployments.length + untrackedSpawnJobs.length;

  return (
    <>
      {deployingCount > 0 && (
        <ServerGroup title="Deploying" count={deployingCount}>
          {activeDeployments.map((deployment) => (
            <DeploymentRow
              key={deployment.id}
              provider={deployment.provider}
              region={deployment.region.name}
              capacityMode={deployment.capacityMode}
              steps={deployment.steps}
              hasFailed={deployment.status === DeploymentStatus.FAILED}
              error={deployment.error}
              onDismiss={() => onDismissDeployment(deployment.id, deployment.jobId)}
            />
          ))}
          {untrackedSpawnJobs.map((spawnJob) => (
            <DeploymentRow
              key={spawnJob.jobId}
              provider={spawnJob.provider}
              region={spawnJob.region}
              capacityMode={spawnJob.capacityMode}
              steps={summarizeSpawnJobSteps(spawnJob)}
              hasFailed={spawnJob.status === SpawnJobStatus.Failed}
              error={spawnJob.error}
              onDismiss={() => onDismissSpawnJob(spawnJob.jobId)}
            />
          ))}
        </ServerGroup>
      )}
      {filteredInstances.length > 0 && (
        <ServerGroup title="Running" count={filteredInstances.length}>
          {filteredInstances.map((instance) => (
            <ServerRow
              key={instance.id}
              instance={instance}
              isConnected={connectedInstance?.instanceId === instance.id}
              isConnecting={isConnecting}
              isTerminating={terminatingInstanceId === instance.id}
              onConnect={onConnect}
              onTerminate={onTerminate}
            />
          ))}
        </ServerGroup>
      )}
    </>
  );
}
