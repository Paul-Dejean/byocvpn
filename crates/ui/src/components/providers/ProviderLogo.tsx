import { CloudProviderName } from "../../types";
import { IconTile, IconTileSize } from "../primitives/IconTile";
import { ProviderIcon } from "./ProviderIcon";

interface ProviderLogoProps {
  provider: CloudProviderName;
  size?: IconTileSize;
}

const ICON_CLASSES: Record<IconTileSize, string> = {
  sm: "size-5",
  md: "size-7",
};

export function ProviderLogo({ provider, size = "sm" }: ProviderLogoProps) {
  return (
    <IconTile size={size}>
      <ProviderIcon provider={provider} className={ICON_CLASSES[size]} />
    </IconTile>
  );
}
