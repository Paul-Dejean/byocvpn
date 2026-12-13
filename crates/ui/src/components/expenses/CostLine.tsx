import { ReactNode } from "react";
import { Icon } from "../primitives/Icon";
import { IconName } from "../../types/icons";
import { Tooltip } from "../primitives/Tooltip";
import { formatCost } from "./formatCost";

interface CostLineProps {
  label: string;
  tooltip?: string;
  detail: string;
  amount: number;
  isDimmed?: boolean;
}

export function CostLine({ label, tooltip, detail, amount, isDimmed = false }: CostLineProps) {
  const labelClasses = isDimmed ? "text-fg-moderate" : "text-fg-medium";

  return (
    <div className="flex h-5 items-center gap-3 text-body-sm">
      <span className={`flex min-w-0 flex-1 items-center gap-0.5 ${labelClasses}`}>
        <span className="truncate">{label}</span>
        {tooltip && (
          <Tooltip content={tooltip}>
            <Icon
              name={IconName.INFO_CIRCLE}
              size={14}
              className="text-icon-moderate"
              aria-label={`About ${label}`}
            />
          </Tooltip>
        )}
      </span>
      <span className="w-60 shrink-0 truncate text-right text-fg-moderate text-numeric">
        {detail}
      </span>
      <span className={`w-18 shrink-0 text-right text-numeric ${labelClasses}`}>
        {formatCost(amount)}
      </span>
    </div>
  );
}

interface CostTotalLineProps {
  label: string;
  amount: number;
  caption?: ReactNode;
}

export function CostTotalLine({ label, amount, caption }: CostTotalLineProps) {
  return (
    <div className="flex flex-col gap-2 border-t border-bd-moderate pt-2">
      <div className="flex h-5 items-center justify-between gap-3 text-body-sm text-fg-lighter">
        <span>{label}</span>
        <span className="text-numeric">{formatCost(amount)}</span>
      </div>
      {caption && <p className="text-caption text-fg-moderate">{caption}</p>}
    </div>
  );
}
