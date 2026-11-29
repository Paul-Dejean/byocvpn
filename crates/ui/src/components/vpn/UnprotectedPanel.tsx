import { ShieldOff } from "lucide-react";
import { useLockdown } from "../../hooks/useLockdown";
import { useNetworkLocation } from "../../hooks/useNetworkLocation";
import { FlagIcon } from "../FlagIcon";
import { Banner } from "../primitives/Banner";
import { Spinner } from "../primitives/Spinner";
import { IpAddressesCard } from "./IpAddressesCard";
import { StatusHero } from "./StatusHero";

interface UnprotectedPanelProps {
  hasServers: boolean;
}

export function UnprotectedPanel({ hasServers }: UnprotectedPanelProps) {
  const { location, isLoading } = useNetworkLocation(false);
  const { lockdownStatus } = useLockdown();
  const hasLocation = location !== null && (location.country || location.city);

  return (
    <div className="flex h-full flex-col gap-3">
      <StatusHero
        tone="unprotected"
        icon={<ShieldOff size={48} strokeWidth={1.5} className="text-fg-danger-moderate" />}
        title="Unprotected"
      >
        <p className="max-w-65 text-body-sm text-fg-medium">
          {hasServers
            ? "Anyone can see what you browse. Connect to a server to go private."
            : "Your connection is exposed. Add a server to stay private."}
        </p>
      </StatusHero>

      {lockdownStatus?.enabled && (
        <Banner variant="warning" title="Lockdown is on">
          Other apps are offline until you connect. ByocVPN can still start and reach servers.
        </Banner>
      )}

      <section className="flex flex-col gap-1 rounded-lg bg-bg-medium p-4">
        <span className="text-caption text-fg-medium">Current location</span>
        {isLoading ? (
          <Spinner size="w-4 h-4" color="border-bd-strong" />
        ) : hasLocation && location ? (
          <span className="flex items-center gap-2 text-body-sm text-fg-lighter">
            <FlagIcon countryCode={location.countryCode} />
            {location.country}
            {location.city ? `, ${location.city}` : ""}
          </span>
        ) : (
          <span className="text-body-sm text-fg-moderate">Unavailable</span>
        )}
      </section>

      <IpAddressesCard ipV4={location?.publicIpV4 ?? null} ipV6={location?.publicIpV6 ?? null} />
    </div>
  );
}
