import { CloudProviderName } from "../types";

interface ProviderMetadata {
  label: string;
  shortLabel: string;
  description: string;
  supportsSpot: boolean;
}

export const PROVIDER_ORDER: CloudProviderName[] = [
  CloudProviderName.Aws,
  CloudProviderName.Gcp,
  CloudProviderName.Azure,
  CloudProviderName.Oracle,
];

export const PROVIDER_METADATA: Record<CloudProviderName, ProviderMetadata> = {
  [CloudProviderName.Aws]: {
    label: "Amazon Web Services",
    shortLabel: "AWS",
    description: "Deploy on EC2 — available in 30+ regions worldwide",
    supportsSpot: true,
  },
  [CloudProviderName.Azure]: {
    label: "Microsoft Azure",
    shortLabel: "Azure",
    description: "Deploy on Azure Virtual Machines — available in 60+ regions worldwide",
    supportsSpot: true,
  },
  [CloudProviderName.Gcp]: {
    label: "Google Cloud Platform",
    shortLabel: "GCP",
    description:
      "Deploy on Compute Engine using a service account — available in 40+ regions worldwide",
    supportsSpot: true,
  },
  [CloudProviderName.Oracle]: {
    label: "Oracle Cloud Infrastructure",
    shortLabel: "Oracle",
    description: "Deploy on OCI Compute — includes an Always Free tier",
    supportsSpot: false,
  },
};
