import { CloudAccountsSection } from "../components/settings/CloudAccountsSection";
import { IdleServersRow } from "../components/settings/IdleServersRow";
import { KillSwitchRow } from "../components/settings/KillSwitchRow";
import { NotificationRows } from "../components/settings/NotificationRows";
import { SettingsSection } from "../components/settings/SettingsSection";
import { SpotServersRow } from "../components/settings/SpotServersRow";
import { ThemeRow } from "../components/settings/ThemeRow";
import { UpdateCheckRow } from "../components/settings/UpdateCheckRow";
import { isAndroid } from "../lib/platform";
import { CloudProviderName } from "../types";

interface SettingsPageProps {
  onNavigateToAddAccount: (provider: CloudProviderName | null) => void;
}

export function SettingsPage({ onNavigateToAddAccount }: SettingsPageProps) {
  return (
    <div className="flex h-full min-h-0 flex-col gap-4 rounded-xl bg-bg-moderate p-4 md:p-6">
      <header className="flex shrink-0 flex-col gap-0.5">
        <h1 className="text-body font-medium text-fg-lighter">Settings</h1>
        <p className="text-caption text-fg-moderate">
          Manage your cloud accounts and how ByocVPN behaves.
        </p>
      </header>

      <div className="flex min-h-0 flex-1 flex-col gap-6 overflow-y-auto pr-1">
        <CloudAccountsSection onNavigateToAddAccount={onNavigateToAddAccount} />

        <SettingsSection title="VPN">
          <KillSwitchRow />
        </SettingsSection>

        <SettingsSection title="Costs & servers">
          <IdleServersRow />
          <SpotServersRow />
        </SettingsSection>

        <SettingsSection title="Notifications">
          <NotificationRows />
        </SettingsSection>

        <SettingsSection title="Appearance">
          <ThemeRow />
        </SettingsSection>

        {!isAndroid() && (
          <SettingsSection title="Updates">
            <UpdateCheckRow />
          </SettingsSection>
        )}
      </div>
    </div>
  );
}
