import { PanelField } from "./PanelField";
import { StatusCard } from "./StatusCard";

interface IpAddressesCardProps {
  ipV4: string | null;
  ipV6: string | null;
}

export function IpAddressesCard({ ipV4, ipV6 }: IpAddressesCardProps) {
  return (
    <StatusCard title="IP address" spacing="sm">
      <PanelField label="IPv4" value={ipV4 || "—"} valueStyle="caption" wrap />
      <PanelField label="IPv6" value={ipV6 || "—"} valueStyle="caption" wrap />
    </StatusCard>
  );
}
