import { ReactNode } from "react";
import { Info } from "lucide-react";
import { Tooltip } from "../primitives/Tooltip";

interface SettingsRowProps {
  title: string;
  description: ReactNode;
  tooltip?: ReactNode;
  tooltipTitle?: string;
  control?: ReactNode;
  disabled?: boolean;
  children?: ReactNode;
}

export function SettingsRow({
  title,
  description,
  tooltip,
  tooltipTitle,
  control,
  disabled = false,
  children,
}: SettingsRowProps) {
  return (
    <div className="flex flex-col gap-3 px-4 py-3">
      <div className="flex min-h-10 items-center justify-between gap-4">
        <div className="flex min-w-0 flex-col gap-0.5">
          <div className="flex items-center gap-1.5">
            <h3 className={`text-body-sm ${disabled ? "text-fg-faint" : "text-fg-lighter"}`}>
              {title}
            </h3>
            {tooltip && (
              <Tooltip title={tooltipTitle ?? title} content={tooltip}>
                <Info size={14} className="text-fg-moderate" aria-label={`About ${title}`} />
              </Tooltip>
            )}
          </div>
          <p className={`text-caption ${disabled ? "text-fg-faint" : "text-fg-moderate"}`}>
            {description}
          </p>
        </div>
        {control && <div className="flex shrink-0 items-center">{control}</div>}
      </div>
      {children}
    </div>
  );
}
