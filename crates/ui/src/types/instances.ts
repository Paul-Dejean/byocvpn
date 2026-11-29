import type {
  CapacityMode as CapacityModeBinding,
  InstanceInfo,
  InstanceState as InstanceStateBinding,
} from "../bindings";

export const CapacityMode = {
  OnDemand: "ON_DEMAND",
  Spot: "SPOT",
} as const satisfies Record<string, CapacityModeBinding>;

export type CapacityMode = CapacityModeBinding;

export const InstanceState = {
  Spawning: "SPAWNING",
  Installing: "INSTALLING",
  Error: "ERROR",
  Running: "RUNNING",
  Stopping: "STOPPING",
  Stopped: "STOPPED",
  Unknown: "UNKNOWN",
} as const satisfies Record<string, InstanceStateBinding>;

export type InstanceState = InstanceStateBinding;

export type Instance = InstanceInfo;
