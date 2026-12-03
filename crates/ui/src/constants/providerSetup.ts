import { CloudProviderName } from "../types";

export interface ProviderPolicy {
  filename: string;
  language: string;
  content: string;
}

export interface ProviderSetupGuide {
  displayName: string;
  connectDescription: string;
  consoleUrl: string;
  consoleLabel: string;
  createKeyTitle: string;
  createKeyDescription: string;
  createKeySteps: string[];
  detailsTitle: string;
  detailsDescription: string;
  policyLocation: string;
}

export const PROVIDER_POLICIES: Record<CloudProviderName, ProviderPolicy> = {
  [CloudProviderName.Aws]: {
    filename: "byocvpn-aws-policy.json",
    language: "json",
    content: JSON.stringify(
      {
        Version: "2012-10-17",
        Statement: [
          {
            Effect: "Allow",
            Action: [
              "ec2:RunInstances",
              "ec2:TerminateInstances",
              "ec2:DescribeInstances",
              "ec2:CreateVpc",
              "ec2:DeleteVpc",
              "ec2:DescribeVpcs",
              "ec2:CreateSubnet",
              "ec2:DeleteSubnet",
              "ec2:DescribeSubnets",
              "ec2:ModifySubnetAttribute",
              "ec2:CreateSecurityGroup",
              "ec2:DeleteSecurityGroup",
              "ec2:DescribeSecurityGroups",
              "ec2:AuthorizeSecurityGroupIngress",
              "ec2:RevokeSecurityGroupIngress",
              "ec2:CreateTags",
              "ec2:DescribeAvailabilityZones",
              "ec2:CreateInternetGateway",
              "ec2:DeleteInternetGateway",
              "ec2:AttachInternetGateway",
              "ec2:DetachInternetGateway",
              "ec2:DescribeInternetGateways",
              "ec2:CreateRoute",
              "ec2:DeleteRoute",
              "ec2:DescribeRouteTables",
              "ec2:DescribeRegions",
              "ssm:GetParameter",
              "pricing:GetProducts",
            ],
            Resource: "*",
          },
          {
            Effect: "Allow",
            Action: "iam:SimulatePrincipalPolicy",
            Resource: "arn:aws:iam::*:user/${aws:username}",
          },
        ],
      },
      null,
      2,
    ),
  },
  [CloudProviderName.Oracle]: {
    filename: "byocvpn-oci-policy.txt",
    language: "text",
    content: [
      "Allow group byocvpn-group to manage instance-family in tenancy",
      "Allow group byocvpn-group to manage virtual-cloud-networks in tenancy",
      "Allow group byocvpn-group to manage internet-gateways in tenancy",
      "Allow group byocvpn-group to manage route-tables in tenancy",
      "Allow group byocvpn-group to manage security-lists in tenancy",
      "Allow group byocvpn-group to manage subnets in tenancy",
      "Allow group byocvpn-group to manage virtual-network-interfaces in tenancy",
      "Allow group byocvpn-group to manage region-subscriptions in tenancy",
      "Allow group byocvpn-group to inspect compartments in tenancy",
      "Allow group byocvpn-group to inspect tenancies in tenancy",
      "Allow group byocvpn-group to inspect images in tenancy",
      "Allow group byocvpn-group to inspect regions in tenancy",
    ].join("\n"),
  },
  [CloudProviderName.Gcp]: {
    filename: "byocvpn-gcp-role.yaml",
    language: "yaml",
    content: [
      "title: ByocVPN",
      "description: Minimum permissions required by ByocVPN",
      "stage: GA",
      "includedPermissions:",
      "- compute.disks.create",
      "- compute.disks.delete",
      "- compute.firewalls.create",
      "- compute.firewalls.delete",
      "- compute.firewalls.get",
      "- compute.firewalls.update",
      "- compute.globalOperations.get",
      "- compute.images.get",
      "- compute.instances.create",
      "- compute.instances.delete",
      "- compute.instances.get",
      "- compute.instances.list",
      "- compute.instances.setLabels",
      "- compute.instances.setMetadata",
      "- compute.instances.setTags",
      "- compute.networks.create",
      "- compute.networks.delete",
      "- compute.networks.get",
      "- compute.networks.updatePolicy",
      "- compute.regionOperations.get",
      "- compute.regions.list",
      "- compute.subnetworks.create",
      "- compute.subnetworks.delete",
      "- compute.subnetworks.get",
      "- compute.subnetworks.list",
      "- compute.subnetworks.update",
      "- compute.subnetworks.use",
      "- compute.subnetworks.useExternalIp",
      "- compute.zoneOperations.get",
      "- serviceusage.operations.get",
      "- serviceusage.services.enable",
      "- serviceusage.services.get",
    ].join("\n"),
  },
  [CloudProviderName.Azure]: {
    filename: "byocvpn-azure-role.json",
    language: "json",
    content: JSON.stringify(
      {
        properties: {
          roleName: "ByocVPN",
          description: "Minimum permissions required by ByocVPN",
          permissions: [
            {
              actions: [
                "Microsoft.Authorization/permissions/read",
                "Microsoft.Compute/register/action",
                "Microsoft.Compute/locations/operations/read",
                "Microsoft.Compute/skus/read",
                "Microsoft.Compute/virtualMachines/read",
                "Microsoft.Compute/virtualMachines/write",
                "Microsoft.Compute/virtualMachines/delete",
                "Microsoft.Network/register/action",
                "Microsoft.Network/locations/operations/read",
                "Microsoft.Network/locations/operationResults/read",
                "Microsoft.Network/networkInterfaces/join/action",
                "Microsoft.Network/networkInterfaces/read",
                "Microsoft.Network/networkInterfaces/write",
                "Microsoft.Network/networkInterfaces/delete",
                "Microsoft.Network/networkSecurityGroups/join/action",
                "Microsoft.Network/networkSecurityGroups/read",
                "Microsoft.Network/networkSecurityGroups/write",
                "Microsoft.Network/networkSecurityGroups/delete",
                "Microsoft.Network/publicIPAddresses/join/action",
                "Microsoft.Network/publicIPAddresses/read",
                "Microsoft.Network/publicIPAddresses/write",
                "Microsoft.Network/publicIPAddresses/delete",
                "Microsoft.Network/virtualNetworks/read",
                "Microsoft.Network/virtualNetworks/write",
                "Microsoft.Network/virtualNetworks/delete",
                "Microsoft.Network/virtualNetworks/subnets/join/action",
                "Microsoft.Network/virtualNetworks/subnets/read",
                "Microsoft.Network/virtualNetworks/subnets/write",
                "Microsoft.Network/virtualNetworks/subnets/delete",
                "Microsoft.Resources/register/action",
                "Microsoft.Resources/subscriptions/locations/read",
                "Microsoft.Resources/subscriptions/providers/read",
                "Microsoft.Resources/subscriptions/resourceGroups/read",
                "Microsoft.Resources/subscriptions/resourceGroups/write",
                "Microsoft.Resources/subscriptions/resourceGroups/delete",
              ],
              notActions: [],
              dataActions: [],
              notDataActions: [],
            },
          ],
          assignableScopes: ["/subscriptions/YOUR_SUBSCRIPTION_ID"],
        },
      },
      null,
      2,
    ),
  },
};

export const PROVIDER_SETUP_GUIDES: Record<CloudProviderName, ProviderSetupGuide> = {
  [CloudProviderName.Aws]: {
    displayName: "AWS",
    connectDescription: "Deploy servers on your AWS account",
    consoleUrl: "https://console.aws.amazon.com/iam/home#/users",
    consoleLabel: "Open AWS Console",
    createKeyTitle: "Create an access key in AWS",
    createKeyDescription: "You'll need it to let ByocVPN deploy servers in your account.",
    createKeySteps: [
      "Open the AWS Console, then IAM → Users → Create user (e.g. byocvpn).",
      "Attach the AmazonEC2FullAccess and AmazonSSMReadOnlyAccess policies, or create a policy from the JSON below for least privilege.",
      "Open the user, go to Security credentials → Create access key → Application running outside AWS.",
      "Copy the Access key ID and the Secret access key. The secret is only shown once.",
    ],
    detailsTitle: "Enter your access key",
    detailsDescription: "Paste both values from the AWS Console.",
    policyLocation: "IAM → Policies",
  },
  [CloudProviderName.Oracle]: {
    displayName: "Oracle Cloud",
    connectDescription: "Deploy servers on your Oracle Cloud tenancy",
    consoleUrl: "https://cloud.oracle.com/identity/domains/my-profile/api-keys",
    consoleLabel: "Open OCI Console",
    createKeyTitle: "Create an API key in OCI",
    createKeyDescription: "You'll need it to let ByocVPN deploy servers in your tenancy.",
    createKeySteps: [
      "Open the OCI Console, then Profile → My profile → API keys.",
      "Click Add API key, choose Generate API key pair and download the private key (.pem).",
      "Click Add. Keep the Configuration file preview open for the next step.",
    ],
    detailsTitle: "Enter your API key details",
    detailsDescription: "Copy each value from the Configuration file preview in OCI.",
    policyLocation: "Identity & Domains → Policies",
  },
  [CloudProviderName.Gcp]: {
    displayName: "Google Cloud",
    connectDescription: "Connect a Google Cloud project to deploy servers",
    consoleUrl: "https://console.cloud.google.com/iam-admin/serviceaccounts",
    consoleLabel: "Open Google Cloud Console",
    createKeyTitle: "Create a service account in Google Cloud",
    createKeyDescription: "You'll need its key to let ByocVPN deploy servers in your project.",
    createKeySteps: [
      "Open the Google Cloud Console, select a project and note its Project ID.",
      "Go to IAM & Admin → Service Accounts → Create service account (e.g. byocvpn).",
      "Grant it the Compute Admin and Service Usage Admin roles, or a custom role built from the YAML below.",
      "Open the service account, then Keys → Add key → Create new key → JSON. The key file downloads automatically.",
    ],
    detailsTitle: "Add your service account key",
    detailsDescription: "Upload the JSON key file. The project ID is read from it.",
    policyLocation: "IAM & Admin → Roles",
  },
  [CloudProviderName.Azure]: {
    displayName: "Microsoft Azure",
    connectDescription: "Deploy servers on your Azure subscription",
    consoleUrl: "https://portal.azure.com/#view/Microsoft_AAD_RegisteredApps/ApplicationsListBlade",
    consoleLabel: "Open Azure Portal",
    createKeyTitle: "Register an app in Azure",
    createKeyDescription:
      "You'll need its credentials to let ByocVPN deploy servers in your subscription.",
    createKeySteps: [
      "Open the Azure Portal, then Microsoft Entra ID → App registrations → New registration.",
      "Note the Application (client) ID and the Directory (tenant) ID on the overview page.",
      "Go to Certificates & secrets → New client secret and copy the secret value right away.",
      "Open Subscriptions → your subscription → Access control (IAM) and assign the Contributor role, or the custom ByocVPN role from the JSON below, to the app.",
    ],
    detailsTitle: "Enter your app registration details",
    detailsDescription: "Copy each value from the Azure Portal.",
    policyLocation: "Subscriptions → Access control (IAM)",
  },
};
