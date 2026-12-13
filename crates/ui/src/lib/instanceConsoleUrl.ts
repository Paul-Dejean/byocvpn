import { CloudProviderName, Instance } from "../types";

export function buildInstanceConsoleUrl(
  instance: Instance,
  accountId: string | null,
): string | null {
  switch (instance.provider) {
    case CloudProviderName.Aws:
      return `https://${instance.region}.console.aws.amazon.com/ec2/home?region=${instance.region}#InstanceDetails:instanceId=${instance.id}`;
    case CloudProviderName.Oracle:
      return `https://cloud.oracle.com/compute/instances/${instance.id}?region=${instance.region}`;
    case CloudProviderName.Gcp:
      return buildGcpConsoleUrl(instance.id, accountId);
    case CloudProviderName.Azure:
      return buildAzureConsoleUrl(instance.id, accountId);
    default:
      return null;
  }
}

function buildGcpConsoleUrl(instanceId: string, projectId: string | null): string | null {
  const [zone, instanceName] = instanceId.split("/");
  if (!projectId || !zone || !instanceName) {
    return null;
  }
  return `https://console.cloud.google.com/compute/instancesDetail/zones/${zone}/instances/${instanceName}?project=${projectId}`;
}

function buildAzureConsoleUrl(instanceId: string, subscriptionId: string | null): string | null {
  const [resourceGroup, virtualMachineName] = instanceId.split("/");
  if (!subscriptionId || !resourceGroup || !virtualMachineName) {
    return null;
  }
  return `https://portal.azure.com/#resource/subscriptions/${subscriptionId}/resourceGroups/${resourceGroup}/providers/Microsoft.Compute/virtualMachines/${virtualMachineName}/overview`;
}
