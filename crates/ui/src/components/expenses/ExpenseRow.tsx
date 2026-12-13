import { useState } from "react";
import { Icon } from "../primitives/Icon";
import { IconName } from "../../types/icons";
import { PROVIDER_METADATA } from "../../constants/providers";
import { getRegionInfo } from "../../constants/regionInfo";
import { formatCompactDate, formatCompactUptime } from "../../lib/time";
import { LedgerEntryWithCost } from "../../types/ledger";
import { FlagIcon } from "../FlagIcon";
import { IconButton } from "../primitives/IconButton";
import { ProviderIcon } from "../providers/ProviderIcon";
import { ExpenseRowDetails } from "./ExpenseRowDetails";
import { formatCost } from "./formatCost";

export const EXPENSE_COLUMN_COUNT = 7;

interface ExpenseRowProps {
  entry: LedgerEntryWithCost;
}

export function ExpenseRow({ entry }: ExpenseRowProps) {
  const [isExpanded, setIsExpanded] = useState(false);
  const regionInfo = getRegionInfo(entry.provider, entry.region);
  const isRunning = entry.terminatedAt === null;

  return (
    <>
      <tr
        onClick={() => setIsExpanded((previous) => !previous)}
        className={`h-11.5 cursor-pointer text-body-sm whitespace-nowrap [&>td]:transition-colors hover:[&>td]:bg-bg-lighter ${isExpanded ? "[&>td]:border-b-0! [&>td]:bg-bg-moderate" : "[&>td]:bg-bg-strong"}`}
      >
        <td className="pl-3">
          <IconButton
            size="sm"
            aria-label={isExpanded ? "Hide cost details" : "Show cost details"}
            aria-expanded={isExpanded}
            onClick={(event) => {
              event.stopPropagation();
              setIsExpanded((previous) => !previous);
            }}
          >
            <Icon
              name={IconName.ANGLE_RIGHT}
              size={16}
              className={`transition-transform ${isExpanded ? "rotate-90" : ""}`}
            />
          </IconButton>
        </td>
        <td className="pr-4">
          <span className="flex min-w-0 items-center gap-1.5 font-medium text-fg-lighter">
            <FlagIcon countryCode={regionInfo.countryCode} round size={16} />
            <span className="truncate">{regionInfo.city || entry.region}</span>
          </span>
        </td>
        <td className={`px-4 ${isRunning ? "text-fg-lighter" : "text-fg-moderate"}`}>
          {isRunning ? "Running" : "Stopped"}
        </td>
        <td className="px-4">
          <span className="flex items-center gap-1 text-fg-medium">
            <ProviderIcon provider={entry.provider} className="size-4" />
            {PROVIDER_METADATA[entry.provider].shortLabel}
          </span>
        </td>
        <td className="px-4 text-fg-medium text-numeric">{formatCompactDate(entry.launchedAt)}</td>
        <td className="px-4 text-fg-medium text-numeric">
          {formatCompactUptime(entry.uptimeHours)}
        </td>
        <td className="px-4 text-right text-fg-lighter text-numeric">
          {entry.isPricingUnknown ? (
            <span className="text-fg-moderate">—</span>
          ) : (
            formatCost(entry.estimatedCost)
          )}
        </td>
      </tr>
      {isExpanded && (
        <tr>
          <td colSpan={EXPENSE_COLUMN_COUNT} className="bg-bg-moderate pt-2 pr-4 pb-4 pl-10">
            <ExpenseRowDetails entry={entry} />
          </td>
        </tr>
      )}
    </>
  );
}
