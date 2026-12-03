import { useState } from "react";
import { ChevronRight } from "lucide-react";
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
        className="h-[46px] cursor-pointer border-t border-bd-medium bg-bg-moderate text-body-sm whitespace-nowrap transition-colors hover:bg-bg-light"
      >
        <td className="pl-2">
          <IconButton
            size="sm"
            aria-label={isExpanded ? "Hide cost details" : "Show cost details"}
            aria-expanded={isExpanded}
            onClick={(event) => {
              event.stopPropagation();
              setIsExpanded((previous) => !previous);
            }}
          >
            <ChevronRight
              size={16}
              className={`transition-transform ${isExpanded ? "rotate-90" : ""}`}
            />
          </IconButton>
        </td>
        <td className="pr-3">
          <span className="flex min-w-0 items-center gap-2 font-medium text-fg-lighter">
            <FlagIcon countryCode={regionInfo.countryCode} round size={20} />
            <span className="truncate">{regionInfo.city || entry.region}</span>
          </span>
        </td>
        <td className={`pr-3 ${isRunning ? "text-fg-lighter" : "text-fg-moderate"}`}>
          {isRunning ? "Running" : "Stopped"}
        </td>
        <td className="pr-3">
          <span className="flex items-center gap-1.5 text-fg-medium">
            <ProviderIcon provider={entry.provider} className="size-4" />
            {PROVIDER_METADATA[entry.provider].shortLabel}
          </span>
        </td>
        <td className="pr-3 text-fg-lighter text-numeric">{formatCompactDate(entry.launchedAt)}</td>
        <td className="pr-3 text-fg-lighter text-numeric">
          {formatCompactUptime(entry.uptimeHours)}
        </td>
        <td className="pr-4 text-right font-medium text-fg-lighter text-numeric">
          {entry.isPricingUnknown ? (
            <span className="font-normal text-fg-moderate">—</span>
          ) : (
            formatCost(entry.estimatedCost)
          )}
        </td>
      </tr>
      {isExpanded && (
        <tr className="bg-bg-moderate">
          <td colSpan={EXPENSE_COLUMN_COUNT} className="py-2 pr-4 pl-12">
            <ExpenseRowDetails entry={entry} />
          </td>
        </tr>
      )}
    </>
  );
}
