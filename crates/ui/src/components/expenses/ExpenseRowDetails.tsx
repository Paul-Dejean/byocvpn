import { PROVIDER_METADATA } from "../../constants/providers";
import { getRegionInfo } from "../../constants/regionInfo";
import { formatBytes } from "../../lib/bytes";
import { getCountryName } from "../../lib/countryName";
import { formatCompactDate, formatCompactUptime } from "../../lib/time";
import { LedgerEntryWithCost } from "../../types/ledger";
import { CostLine, CostTotalLine } from "./CostLine";
import { formatRate } from "./formatCost";

interface ExpenseRowDetailsProps {
  entry: LedgerEntryWithCost;
}

export function ExpenseRowDetails({ entry }: ExpenseRowDetailsProps) {
  const cloud = PROVIDER_METADATA[entry.provider].shortLabel;
  const pricing = entry.pricing ?? null;
  const uptime = formatCompactUptime(entry.uptimeHours);
  const regionInfo = getRegionInfo(entry.provider, entry.region);
  const countryName = getCountryName(regionInfo.countryCode) || regionInfo.city;
  const endLabel = entry.terminatedAt === null ? "now" : formatCompactDate(entry.terminatedAt);
  const sentGb = entry.bytesSent / 1024 ** 3;

  if (entry.isPricingUnknown) {
    return (
      <div className="flex flex-col gap-1 py-1">
        <p className="text-body-sm text-fg-moderate">Pricing unavailable</p>
        <p className="text-caption text-fg-moderate">
          {formatCompactDate(entry.launchedAt)} → {endLabel} · {countryName} · {entry.region}
        </p>
      </div>
    );
  }

  return (
    <div className="flex flex-col gap-1">
      {pricing?.hourlyRate !== null && pricing?.hourlyRate !== undefined && (
        <CostLine
          label={`Server · ${entry.instanceType}`}
          tooltip={`The virtual machine running your VPN. ${cloud} bills it per hour while it runs.`}
          detail={`${uptime} × ${formatRate(pricing.hourlyRate)}/hr`}
          amount={entry.computeCost}
        />
      )}
      {pricing?.ipHourlyRate !== null && pricing?.ipHourlyRate !== undefined && (
        <CostLine
          label="Public IP address"
          tooltip={`${cloud} charges ${formatRate(pricing.ipHourlyRate)}/hr for each public IPv4 address attached to your server.`}
          detail={`${uptime} × ${formatRate(pricing.ipHourlyRate)}/hr`}
          amount={entry.ipCost}
          isDimmed={entry.ipCost === 0}
        />
      )}
      {pricing?.storageRatePerGbMonth !== null && pricing?.storageRatePerGbMonth !== undefined && (
        <CostLine
          label={`Storage · ${entry.storageGb} GB`}
          tooltip="The disk attached to your server, billed per GB per month for the time it exists."
          detail={`${entry.storageGb} GB × ${formatRate(pricing.storageRatePerGbMonth)}/GB·month`}
          amount={entry.storageCost}
        />
      )}
      {pricing?.egressRatePerGb !== null && pricing?.egressRatePerGb !== undefined && (
        <CostLine
          label="Outbound traffic"
          tooltip={`Data sent from your server to the internet, billed by ${cloud} per GB.`}
          detail={`${formatBytes(entry.bytesSent)} × ${formatRate(pricing.egressRatePerGb)}/GB`}
          amount={entry.egressCost}
          isDimmed={sentGb === 0 || entry.egressCost === 0}
        />
      )}
      <CostTotalLine
        label="Server total"
        amount={entry.estimatedCost}
        caption={`${formatCompactDate(entry.launchedAt)} → ${endLabel} · ${countryName} · ${entry.region}`}
      />
    </div>
  );
}
