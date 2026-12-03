import { ReactNode } from "react";
import { Info } from "lucide-react";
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
  const labelClasses = isDimmed ? "text-fg-faint" : "text-fg-medium";
  const amountClasses = isDimmed ? "text-fg-faint" : "text-fg-lighter";

  return (
    <div className="flex h-6 items-center gap-3 text-body-sm">
      <span className={`flex min-w-0 flex-1 items-center gap-1 ${labelClasses}`}>
        <span className="truncate">{label}</span>
        {tooltip && (
          <Tooltip content={tooltip}>
            <Info size={14} className="text-fg-moderate" aria-label={`About ${label}`} />
          </Tooltip>
        )}
      </span>
      <span className={`shrink-0 text-numeric ${isDimmed ? "text-fg-faint" : "text-fg-moderate"}`}>
        {detail}
      </span>
      <span className={`w-20 shrink-0 text-right font-medium text-numeric ${amountClasses}`}>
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
    <div className="flex flex-col gap-0.5 border-t border-bd-medium pt-2">
      <div className="flex h-6 items-center justify-between gap-3 text-body-sm font-medium text-fg-lighter">
        <span>{label}</span>
        <span className="text-numeric">{formatCost(amount)}</span>
      </div>
      {caption && <p className="text-caption text-fg-moderate">{caption}</p>}
    </div>
  );
}
