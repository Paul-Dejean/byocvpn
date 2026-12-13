import { useState } from "react";
import { Icon } from "../primitives/Icon";
import { IconName } from "../../types/icons";
import { getRegionInfo } from "../../constants/regionInfo";
import { formatCompactDate, formatCompactUptime } from "../../lib/time";
import { LedgerEntryWithCost } from "../../types/ledger";
import { FlagIcon } from "../FlagIcon";
import { Tag } from "../primitives/Tag";
import { ExpenseRowDetails } from "./ExpenseRowDetails";
import { formatCost } from "./formatCost";

interface InstanceCostCardProps {
  entry: LedgerEntryWithCost;
}

export function InstanceCostCard({ entry }: InstanceCostCardProps) {
  const [isExpanded, setIsExpanded] = useState(false);
  const regionInfo = getRegionInfo(entry.provider, entry.region);
  const isRunning = entry.terminatedAt === null;

  return (
    <div className="border-b border-bd-medium last:border-b-0">
      <button
        type="button"
        onClick={() => setIsExpanded((previous) => !previous)}
        aria-expanded={isExpanded}
        className="flex w-full items-center gap-3 px-4 py-3 text-left"
      >
        <FlagIcon countryCode={regionInfo.countryCode} round size={28} />
        <div className="flex min-w-0 flex-1 flex-col gap-0.5">
          <span className="flex min-w-0 items-center gap-2">
            <span className="truncate text-body-sm font-medium text-fg-lighter">
              {regionInfo.city || entry.region}
            </span>
            {isRunning && (
              <Tag tone="success" dot>
                Running
              </Tag>
            )}
          </span>
          <span className="truncate text-caption text-fg-moderate">
            {entry.instanceType} · {formatCompactDate(entry.launchedAt)} ·{" "}
            {formatCompactUptime(entry.uptimeHours)}
          </span>
        </div>
        <span className="text-body-sm font-medium text-fg-lighter text-numeric">
          {entry.isPricingUnknown ? "—" : formatCost(entry.estimatedCost)}
        </span>
        <Icon
          name={IconName.ANGLE_DOWN}
          size={16}
          className={`shrink-0 text-fg-moderate transition-transform ${isExpanded ? "rotate-180" : ""}`}
        />
      </button>
      {isExpanded && (
        <div className="bg-bg-light px-4 py-3">
          <ExpenseRowDetails entry={entry} />
        </div>
      )}
    </div>
  );
}
