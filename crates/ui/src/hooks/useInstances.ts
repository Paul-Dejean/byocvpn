import { useState } from "react";
import { useQuery, useQueryClient } from "@tanstack/react-query";
import { Channel } from "@tauri-apps/api/core";
import { toast } from "react-hot-toast";
import { SpawnInstanceEvent, commands } from "../bindings";
import {
  AppError,
  CapacityMode,
  CloudProviderName,
  Instance,
  InstanceState,
  SpawnJob,
} from "../types";
import { Result } from "../lib/result";
import { getRegionInfo } from "../constants/regionInfo";
import { getCountryName } from "../lib/countryName";
import { summarizeError } from "../lib/describeError";
import { instancesQueryOptions } from "../queries/instances";
import { spawnJobsQueryOptions } from "../queries/spawnJobs";

const SpawnEventKind = {
  Started: "STARTED",
  Progress: "PROGRESS",
  InstanceLaunched: "INSTANCE_LAUNCHED",
  Complete: "COMPLETE",
  Failed: "FAILED",
} as const satisfies Record<string, SpawnInstanceEvent["kind"]>;

export type SpawnEventListener = (event: SpawnInstanceEvent) => void;

function describeServer(instance: Instance): string {
  const regionInfo = getRegionInfo(instance.provider, instance.region);
  const countryName = getCountryName(regionInfo.countryCode);
  return countryName ? `${countryName} server` : "Server";
}

export function useInstances() {
  const queryClient = useQueryClient();
  const [terminatingInstanceId, setTerminatingInstanceId] = useState<string | null>(null);

  const { data: fetchedInstances = [], isLoading, isFetching } = useQuery(instancesQueryOptions);

  const { data: spawnJobs = [] } = useQuery(spawnJobsQueryOptions);

  const instances = [...fetchedInstances].toSorted(compareByDeploymentProgress);

  const pendingSpawnJobs = spawnJobs.filter(
    (spawnJob) =>
      !spawnJob.instanceId || !instances.some((instance) => instance.id === spawnJob.instanceId),
  );

  async function refetchInstances(): Promise<void> {
    await queryClient.invalidateQueries({
      queryKey: instancesQueryOptions.queryKey,
    });
  }

  function refetchSpawnJobs() {
    void queryClient.invalidateQueries({
      queryKey: spawnJobsQueryOptions.queryKey,
    });
  }

  function applySpawnEvent(event: SpawnInstanceEvent) {
    switch (event.kind) {
      case SpawnEventKind.Started:
        queryClient.setQueryData(spawnJobsQueryOptions.queryKey, (previous = []) => [
          ...previous.filter((job) => job.jobId !== event.job.jobId),
          event.job,
        ]);
        return;

      case SpawnEventKind.Progress:
        queryClient.setQueryData(spawnJobsQueryOptions.queryKey, (previous = []) =>
          previous.map((job) => ({
            ...job,
            steps: job.steps.map((step) =>
              step.id === event.stepId
                ? { ...step, status: event.status, error: event.error }
                : step,
            ),
          })),
        );
        return;

      case SpawnEventKind.InstanceLaunched:
        refetchSpawnJobs();
        void refetchInstances();
        return;

      case SpawnEventKind.Complete:
        refetchSpawnJobs();
        void refetchInstances();
        toast.success(`${describeServer(event.instance)} is up and running.`);
        return;

      case SpawnEventKind.Failed:
        refetchSpawnJobs();
        toast.error(`Server deployment failed: ${summarizeError(event.error)}`);
        return;
    }
  }

  async function startSpawnJob(
    region: string,
    provider: CloudProviderName,
    capacityMode: CapacityMode,
    onSpawnEvent?: SpawnEventListener,
  ): Promise<SpawnJob | null> {
    let resolveStartedJob!: (job: SpawnJob) => void;
    const startedJob = new Promise<SpawnJob>((resolve) => {
      resolveStartedJob = resolve;
    });

    const onEvent = new Channel<SpawnInstanceEvent>((event) => {
      if (event.kind === SpawnEventKind.Started) {
        resolveStartedJob(event.job);
      }
      applySpawnEvent(event);
      onSpawnEvent?.(event);
    });

    const result = await commands.spawnInstance(region, provider, capacityMode, onEvent);
    if (result.status === "error") {
      toast.error(summarizeError(result.error));
      return null;
    }
    return await startedJob;
  }

  async function dismissSpawnJob(jobId: string): Promise<void> {
    const result = await commands.dismissSpawnJob(jobId);
    if (result.status === "error") {
      toast.error(summarizeError(result.error));
      return;
    }
    await queryClient.invalidateQueries({
      queryKey: spawnJobsQueryOptions.queryKey,
    });
  }

  async function terminateInstance(
    instanceId: string,
    region: string,
    provider: CloudProviderName,
  ): Promise<Result<string, AppError>> {
    setTerminatingInstanceId(instanceId);
    const result = await commands.terminateInstance(instanceId, region, provider);
    if (result.status === "error") {
      setTerminatingInstanceId(null);
      toast.error(summarizeError(result.error));
      return result;
    }
    queryClient.setQueryData(instancesQueryOptions.queryKey, (previous = []) =>
      previous.filter((instance) => instance.id !== instanceId),
    );
    setTerminatingInstanceId(null);
    toast.success("Server terminated successfully!");
    void refetchInstances();
    return result;
  }

  return {
    instances,
    spawnJobs,
    pendingSpawnJobs,
    isLoading,
    isRefreshing: isFetching && !isLoading,
    terminatingInstanceId,
    startSpawnJob,
    dismissSpawnJob,
    terminateInstance,
    refetchInstances,
  };
}

function compareByDeploymentProgress(first: Instance, second: Instance) {
  const firstRank = first.state === InstanceState.Installing ? 0 : 1;
  const secondRank = second.state === InstanceState.Installing ? 0 : 1;
  return firstRank - secondRank;
}
