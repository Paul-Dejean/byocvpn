import { ReactNode } from "react";
import { CloudProviderName } from "../../types";
import { PROVIDER_SETUP_GUIDES } from "../../constants/providerSetup";
import { ProviderLogo } from "../providers/ProviderLogo";

interface ProviderListRowProps {
  provider: CloudProviderName;
  description: ReactNode;
  badge?: ReactNode;
  trailing: ReactNode;
}

export function ProviderListRow({ provider, description, badge, trailing }: ProviderListRowProps) {
  return (
    <div className="flex min-h-16 items-center gap-3 px-4 py-3">
      <ProviderLogo provider={provider} />
      <div className="flex min-w-0 flex-1 flex-col gap-1">
        <div className="flex items-center gap-2">
          <span className="text-body-sm font-medium text-fg-lighter">
            {PROVIDER_SETUP_GUIDES[provider].displayName}
          </span>
          {badge}
        </div>
        <span className="truncate text-caption text-fg-medium">{description}</span>
      </div>
      <div className="flex shrink-0 items-center gap-2">{trailing}</div>
    </div>
  );
}
