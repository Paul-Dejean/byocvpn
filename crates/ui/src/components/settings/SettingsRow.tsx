import { ReactNode } from "react";
import { Icon } from "../primitives/Icon";
import { IconName } from "../../types/icons";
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
      <div className="flex min-h-10 items-center justify-between gap-3">
        <div className="flex min-w-0 flex-col gap-1">
          <div className="flex items-center gap-1.5">
            <h3
              className={`text-body-sm font-medium ${disabled ? "text-fg-disabled" : "text-fg-lighter"}`}
            >
              {title}
            </h3>
            {tooltip && (
              <Tooltip title={tooltipTitle ?? title} content={tooltip} align="start">
                <Icon
                  name={IconName.INFO_CIRCLE}
                  size={14}
                  className="text-icon-moderate"
                  aria-label={`About ${title}`}
                />
              </Tooltip>
            )}
          </div>
          <p className={`text-caption ${disabled ? "text-fg-disabled" : "text-fg-medium"}`}>
            {description}
          </p>
        </div>
        {control && <div className="flex shrink-0 items-center">{control}</div>}
      </div>
      {children}
    </div>
  );
}
