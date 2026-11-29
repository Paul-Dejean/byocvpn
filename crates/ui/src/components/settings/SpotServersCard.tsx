import { Zap } from "lucide-react";
import { PROVIDER_METADATA } from "../../constants/providers";
import { useSpotPreference } from "../../hooks/useSpotPreference";
import { CloudProviderName } from "../../types";
import { Toggle } from "../primitives/Toggle";
import { SettingsRow } from "./SettingsRow";

const PROVIDERS_WITHOUT_SPOT = Object.values(CloudProviderName)
  .filter((provider) => !PROVIDER_METADATA[provider].supportsSpot)
  .map((provider) => PROVIDER_METADATA[provider].shortLabel)
  .join(", ");

export function SpotServersCard() {
  const { isSpotPreferred, toggleSpotPreferred } = useSpotPreference();

  return (
    <SettingsRow
      icon={<Zap size={16} />}
      title="Prefer spot servers"
      description="Try cheaper spare capacity first, with a regular server as fallback"
      control={
        <Toggle
          checked={isSpotPreferred}
          onChange={() => void toggleSpotPreferred()}
          ariaLabel="Toggle spot servers"
        />
      }
    >
      <p className="text-caption text-fg-moderate">
        The provider can take a spot server back at any time, which ends the VPN session and deletes
        the server. If no spot server can be launched, a regular one is deployed instead. Not used
        on {PROVIDERS_WITHOUT_SPOT}, where servers are always regular.
      </p>
    </SettingsRow>
  );
}
