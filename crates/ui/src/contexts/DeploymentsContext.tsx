import { createContext, ReactNode, useContext, useState } from "react";
import { useQueryClient } from "@tanstack/react-query";
import { showWarningToast } from "../lib/toast";
import { SpawnInstanceEvent } from "../bindings";
import {
  AppError,
  CapacityMode,
  CloudProviderName,
  Instance,
  JobStepState,
  JobStepStatus,
  Region,
} from "../types";
import { toAppError } from "../lib/appError";
import { useInstances } from "../hooks/useInstances";
import { enableRegion, isRegionEnabled } from "../lib/enableRegion";
import { buildDeploymentSteps } from "../lib/deploymentSteps";

export enum DeploymentStatus {
  RUNNING = "RUNNING",
  COMPLETE = "COMPLETE",
  FAILED = "FAILED",
}

export interface Deployment {
  id: string;
  provider: CloudProviderName;
  region: Region;
  capacityMode: CapacityMode;
  status: DeploymentStatus;
  steps: JobStepState[];
  error: AppError | null;
  jobId: string | null;
  instance: Instance | null;
}

interface DeploymentsContextValue {
  deployments: Deployment[];
  startDeployment: (
    provider: CloudProviderName,
    region: Region,
    capacityMode: CapacityMode,
  ) => string;
  dismissDeployment: (deploymentId: string) => void;
}

const DeploymentsContext = createContext<DeploymentsContextValue | null>(null);

interface DeploymentsProviderProps {
  children: ReactNode;
}

export function DeploymentsProvider({ children }: DeploymentsProviderProps) {
  const queryClient = useQueryClient();
  const { startSpawnJob } = useInstances();
  const [deploymentsById, setDeploymentsById] = useState<Record<string, Deployment>>({});

  function updateDeployment(deploymentId: string, update: (deployment: Deployment) => Deployment) {
    setDeploymentsById((previous) => {
      const existing = previous[deploymentId];
      if (!existing) {
        return previous;
      }
      return { ...previous, [deploymentId]: update(existing) };
    });
  }

  function failDeployment(deploymentId: string, error: unknown) {
    updateDeployment(deploymentId, (deployment) => ({
      ...deployment,
      status: DeploymentStatus.FAILED,
      error: toAppError(error),
      steps: deployment.steps.map((step) =>
        step.status === JobStepStatus.Running ? { ...step, status: JobStepStatus.Failed } : step,
      ),
    }));
  }

  function applySpawnEvent(
    deploymentId: string,
    requestedCapacityMode: CapacityMode,
    event: SpawnInstanceEvent,
  ) {
    switch (event.kind) {
      case "STARTED":
        updateDeployment(deploymentId, (deployment) => ({
          ...deployment,
          jobId: event.job.jobId,
        }));
        return;
      case "INSTANCE_LAUNCHED": {
        const launchedCapacityMode = event.instance.capacityMode ?? CapacityMode.OnDemand;
        if (
          requestedCapacityMode === CapacityMode.Spot &&
          launchedCapacityMode !== CapacityMode.Spot
        ) {
          showWarningToast("No spot server could be launched, so a regular one was deployed.");
        }
        updateDeployment(deploymentId, (deployment) => ({
          ...deployment,
          capacityMode: launchedCapacityMode,
          steps: buildDeploymentSteps(JobStepStatus.Completed, JobStepStatus.Running),
        }));
        return;
      }
      case "COMPLETE":
        updateDeployment(deploymentId, (deployment) => ({
          ...deployment,
          status: DeploymentStatus.COMPLETE,
          instance: event.instance,
          steps: buildDeploymentSteps(JobStepStatus.Completed, JobStepStatus.Completed),
        }));
        return;
      case "FAILED":
        failDeployment(deploymentId, event.error);
        return;
      case "PROGRESS":
        return;
    }
  }

  async function runDeployment(
    deploymentId: string,
    provider: CloudProviderName,
    region: Region,
    capacityMode: CapacityMode,
  ) {
    try {
      const needsEnabling = !(await isRegionEnabled(queryClient, provider, region.name));
      if (needsEnabling) {
        await enableRegion(queryClient, provider, region, () => {});
      }
    } catch (enableError) {
      failDeployment(deploymentId, enableError);
      return;
    }

    const spawnJob = await startSpawnJob(region.name, provider, capacityMode, (event) =>
      applySpawnEvent(deploymentId, capacityMode, event),
    );
    if (!spawnJob) {
      failDeployment(deploymentId, "Failed to start the deployment.");
    }
  }

  function startDeployment(
    provider: CloudProviderName,
    region: Region,
    capacityMode: CapacityMode,
  ): string {
    const deploymentId = `${provider}-${region.name}-${Date.now()}`;
    setDeploymentsById((previous) => ({
      ...previous,
      [deploymentId]: {
        id: deploymentId,
        provider,
        region,
        capacityMode,
        status: DeploymentStatus.RUNNING,
        steps: buildDeploymentSteps(JobStepStatus.Running, JobStepStatus.Pending),
        error: null,
        jobId: null,
        instance: null,
      },
    }));
    void runDeployment(deploymentId, provider, region, capacityMode);
    return deploymentId;
  }

  function dismissDeployment(deploymentId: string) {
    setDeploymentsById((previous) => {
      const next = { ...previous };
      delete next[deploymentId];
      return next;
    });
  }

  return (
    <DeploymentsContext.Provider
      value={{
        deployments: Object.values(deploymentsById),
        startDeployment,
        dismissDeployment,
      }}
    >
      {children}
    </DeploymentsContext.Provider>
  );
}

export function useDeployments(): DeploymentsContextValue {
  const context = useContext(DeploymentsContext);
  if (!context) {
    throw new Error("useDeployments must be used within DeploymentsProvider");
  }
  return context;
}
