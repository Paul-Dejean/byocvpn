import { Channel, InvokeArgs } from "@tauri-apps/api/core";
import { emit } from "@tauri-apps/api/event";
import { mockIPC, mockWindows } from "@tauri-apps/api/mocks";
import {
  CapacityMode,
  CloudProviderName,
  ConnectedInstance,
  InstanceInfo,
  ProviderCredentials,
  ProviderIdentity,
  ProvisionAccountEvent,
  SpawnInstanceEvent,
  SpawnJobState,
  UiPreferences,
  VpnStatus,
} from "../bindings";
import {
  PREVIEW_CONFIGURED_PROVIDERS,
  PREVIEW_PRICING,
  PREVIEW_REGIONS,
  PREVIEW_SPAWN_STEPS,
  buildPreviewInstance,
  buildPreviewInstances,
  buildPreviewLedger,
} from "./browserPreviewData";

const VPN_STATUS_EVENT = "vpn-status";
const METRICS_INTERVAL_MILLISECONDS = 1000;
const SPAWN_STEP_INTERVAL_MILLISECONDS = 1500;
const PROVISION_DURATION_MILLISECONDS = 2500;

const DISCONNECTED_STATUS: VpnStatus = {
  state: "disconnected",
  instance: null,
  metrics: null,
  connectedAt: null,
  connectionError: null,
};

let instances = buildPreviewInstances();
const ledger = buildPreviewLedger(instances);
const spawnJobs = new Map<string, SpawnJobState>();
let uiPreferences: UiPreferences = {
  favoriteRegions: {},
  lastDeployProvider: null,
  spotPreferred: false,
  disconnectReminderDismissalCount: 0,
  updateCheckEnabled: true,
  dismissedUpdateVersion: null,
};
let vpnStatus: VpnStatus = DISCONNECTED_STATUS;
let metricsTimer: number | null = null;

export function installBrowserPreviewMocks() {
  mockWindows("main");
  mockIPC(handlePreviewCommand, { shouldMockEvents: true });
  console.info("[preview] Tauri backend is mocked with sample data.");
}

function handlePreviewCommand(command: string, args?: InvokeArgs): unknown {
  const commandArgs = readArgumentRecord(args);

  switch (command) {
    case "get_credentials":
      return buildPreviewCredentials(readProviderArgument(commandArgs));
    case "get_provider_identity":
      return buildPreviewIdentity(readProviderArgument(commandArgs));
    case "has_profile":
      return true;
    case "list_instances":
      return instances;
    case "list_active_spawn_jobs":
      return Array.from(spawnJobs.values());
    case "dismiss_spawn_job":
      spawnJobs.delete(readStringArgument(commandArgs, "jobId"));
      return null;
    case "spawn_instance":
      return simulateSpawn(
        readProviderArgument(commandArgs),
        readStringArgument(commandArgs, "region"),
        readCapacityModeArgument(commandArgs),
        readSpawnEventChannel(commandArgs),
      );
    case "provision_account":
      return simulateProvisioning(
        readProviderArgument(commandArgs),
        readProvisionEventChannel(commandArgs),
      );
    case "terminate_instance":
      instances = instances.filter((instance) => instance.id !== commandArgs.instanceId);
      return `Instance ${String(commandArgs.instanceId)} terminated successfully.`;
    case "connect":
      return connectPreviewVpn(commandArgs);
    case "disconnect":
      return disconnectPreviewVpn();
    case "get_vpn_status":
      return vpnStatus;
    case "get_regions":
      return PREVIEW_REGIONS;
    case "get_instance_pricing":
      return PREVIEW_PRICING;
    case "get_ledger":
      return ledger;
    case "get_notification_settings":
      return {
        notificationEnabled: true,
        notificationThresholdMinutes: 120,
        notificationUnit: "hours",
      };
    case "get_auto_terminate_settings":
      return {
        autoTerminateEnabled: false,
        autoTerminateThresholdMinutes: 30,
        autoTerminateUnit: "minutes",
      };
    case "get_lockdown_status":
      return { enabled: false, control: "app" };
    case "set_lockdown":
    case "open_system_vpn_settings":
      return null;
    case "verify_permissions":
      return [
        { permission: "ec2:RunInstances", granted: true },
        { permission: "ec2:TerminateInstances", granted: true },
      ];
    case "get_enabled_regions":
      return PREVIEW_REGIONS.map((region) => region.name);
    case "get_ui_preferences":
      return uiPreferences;
    case "save_ui_preferences":
      uiPreferences = readUiPreferencesArgument(commandArgs);
      return null;
    case "request_notification_permission":
      return true;
    default:
      return null;
  }
}

function buildPreviewCredentials(provider: CloudProviderName): ProviderCredentials | null {
  if (!PREVIEW_CONFIGURED_PROVIDERS.includes(provider)) {
    return null;
  }
  if (provider === "AWS") {
    return {
      provider: "AWS",
      accessKeyId: "AKIAPREVIEWEXAMPLE",
      secretAccessKey: "preview-secret-access-key",
    };
  }
  return {
    provider: "ORACLE",
    tenancyOcid: "ocid1.tenancy.oc1..preview",
    userOcid: "ocid1.user.oc1..preview",
    fingerprint: "12:34:56:78:90:ab:cd:ef",
    privateKeyPem: "-----BEGIN PRIVATE KEY-----",
    region: "us-ashburn-1",
  };
}

function buildPreviewIdentity(provider: CloudProviderName): ProviderIdentity | null {
  if (!PREVIEW_CONFIGURED_PROVIDERS.includes(provider)) {
    return null;
  }
  return {
    accountId:
      provider === "AWS"
        ? "123456789012"
        : "ocid1.tenancy.oc1..aaaaaaaabwqv3z7h4xk2mnp5r6s8t9u0v1w2x3y4z5a6b7c8d9e0f1g2h3",
    verifiedAt: new Date(Date.now() - 2 * 60 * 1000).toISOString(),
  };
}

function connectPreviewVpn(commandArgs: Record<string, unknown>): string {
  const connectedInstance: ConnectedInstance = {
    instanceId: readStringArgument(commandArgs, "instanceId"),
    region: readStringArgument(commandArgs, "region"),
    provider: readProviderArgument(commandArgs),
    publicIpV4: readOptionalStringArgument(commandArgs, "publicIpV4"),
    publicIpV6: readOptionalStringArgument(commandArgs, "publicIpV6"),
  };
  vpnStatus = {
    state: "connected",
    instance: connectedInstance,
    metrics: {
      bytesSent: 0,
      bytesReceived: 0,
      packetsSent: 0,
      packetsReceived: 0,
      uploadRate: 0,
      downloadRate: 0,
    },
    connectedAt: Math.floor(Date.now() / 1000),
    connectionError: null,
  };
  void emit(VPN_STATUS_EVENT, vpnStatus);
  startMetricsTimer();
  return `Connected to instance ${connectedInstance.instanceId} successfully.`;
}

function disconnectPreviewVpn(): string {
  if (metricsTimer !== null) {
    window.clearInterval(metricsTimer);
    metricsTimer = null;
  }
  vpnStatus = DISCONNECTED_STATUS;
  void emit(VPN_STATUS_EVENT, vpnStatus);
  return "Disconnected successfully.";
}

function startMetricsTimer() {
  if (metricsTimer !== null) {
    window.clearInterval(metricsTimer);
  }
  metricsTimer = window.setInterval(() => {
    if (!vpnStatus.metrics) {
      return;
    }
    const downloadRate = 180_000 + Math.round(Math.random() * 400_000);
    const uploadRate = 20_000 + Math.round(Math.random() * 60_000);
    vpnStatus = {
      ...vpnStatus,
      metrics: {
        ...vpnStatus.metrics,
        bytesReceived: vpnStatus.metrics.bytesReceived + downloadRate,
        bytesSent: vpnStatus.metrics.bytesSent + uploadRate,
        downloadRate,
        uploadRate,
      },
    };
    void emit(VPN_STATUS_EVENT, vpnStatus);
  }, METRICS_INTERVAL_MILLISECONDS);
}

function simulateProvisioning(
  provider: CloudProviderName,
  channel: Channel<ProvisionAccountEvent>,
): null {
  const sendEvent = channel.onmessage;
  sendEvent({ kind: "STARTED", jobId: `provision-${provider}-${Date.now()}`, steps: [] });
  window.setTimeout(
    () => sendEvent({ kind: "COMPLETE", provider }),
    PROVISION_DURATION_MILLISECONDS,
  );
  return null;
}

function simulateSpawn(
  provider: CloudProviderName,
  region: string,
  capacityMode: CapacityMode,
  channel: Channel<SpawnInstanceEvent>,
): null {
  const job: SpawnJobState = {
    jobId: `${provider}-${Date.now()}`,
    region,
    provider,
    capacityMode,
    instanceId: null,
    status: "RUNNING",
    error: null,
    steps: PREVIEW_SPAWN_STEPS.map((step) => ({
      id: step.id,
      label: step.label,
      status: "PENDING",
      error: null,
    })),
  };
  spawnJobs.set(job.jobId, job);
  const sendEvent = channel.onmessage;
  sendEvent({ kind: "STARTED", job });

  let completedStepCount = 0;
  const timer = window.setInterval(() => {
    const currentJob = spawnJobs.get(job.jobId);
    if (!currentJob) {
      window.clearInterval(timer);
      return;
    }
    const completedStep = currentJob.steps[completedStepCount];
    if (!completedStep) {
      window.clearInterval(timer);
      return;
    }
    completedStep.status = "COMPLETED";
    sendEvent({ kind: "PROGRESS", stepId: completedStep.id, status: "COMPLETED", error: null });
    completedStepCount += 1;

    const nextStep = currentJob.steps[completedStepCount];
    if (nextStep) {
      nextStep.status = "RUNNING";
      sendEvent({ kind: "PROGRESS", stepId: nextStep.id, status: "RUNNING", error: null });
      return;
    }

    window.clearInterval(timer);
    const instance: InstanceInfo = buildPreviewInstance(provider, region, job.jobId, capacityMode);
    instances = [...instances, instance];
    spawnJobs.delete(job.jobId);
    sendEvent({ kind: "COMPLETE", instance });
  }, SPAWN_STEP_INTERVAL_MILLISECONDS);

  return null;
}

function readArgumentRecord(args?: InvokeArgs): Record<string, unknown> {
  if (!args || Array.isArray(args) || args instanceof ArrayBuffer || args instanceof Uint8Array) {
    return {};
  }
  return args;
}

function readStringArgument(commandArguments: Record<string, unknown>, key: string): string {
  const value = commandArguments[key];
  if (typeof value !== "string") {
    throw new Error(`[preview] expected a string argument for ${key}`);
  }
  return value;
}

function readOptionalStringArgument(
  commandArguments: Record<string, unknown>,
  key: string,
): string | null {
  const value = commandArguments[key];
  return typeof value === "string" ? value : null;
}

function readUiPreferencesArgument(commandArguments: Record<string, unknown>): UiPreferences {
  const value = commandArguments.preferences;
  if (isUiPreferences(value)) {
    return value;
  }
  throw new Error("[preview] expected a UI preferences argument");
}

function isUiPreferences(value: unknown): value is UiPreferences {
  return (
    typeof value === "object" &&
    value !== null &&
    "favoriteRegions" in value &&
    "updateCheckEnabled" in value
  );
}

function readProviderArgument(commandArguments: Record<string, unknown>): CloudProviderName {
  const value = commandArguments.provider;
  if (value === "AWS" || value === "ORACLE" || value === "GCP" || value === "AZURE") {
    return value;
  }
  throw new Error("[preview] expected a cloud provider argument");
}

function readCapacityModeArgument(commandArguments: Record<string, unknown>): CapacityMode {
  const value = commandArguments.capacityMode;
  if (value === "ON_DEMAND" || value === "SPOT") {
    return value;
  }
  throw new Error("[preview] expected a capacity mode argument");
}

function readSpawnEventChannel(
  commandArguments: Record<string, unknown>,
): Channel<SpawnInstanceEvent> {
  const value = commandArguments.onEvent;
  if (isSpawnEventChannel(value)) {
    return value;
  }
  throw new Error("[preview] expected a spawn event channel argument");
}

function readProvisionEventChannel(
  commandArguments: Record<string, unknown>,
): Channel<ProvisionAccountEvent> {
  const value = commandArguments.onEvent;
  if (isProvisionEventChannel(value)) {
    return value;
  }
  throw new Error("[preview] expected a provision event channel argument");
}

function isProvisionEventChannel(value: unknown): value is Channel<ProvisionAccountEvent> {
  return value instanceof Channel;
}

function isSpawnEventChannel(value: unknown): value is Channel<SpawnInstanceEvent> {
  return value instanceof Channel;
}
