import { ReactNode } from "react";
import { Icon } from "./Icon";
import { IconName } from "../../types/icons";

export type BannerVariant = "brand" | "neutral" | "success" | "warning" | "danger";

interface BannerProps {
  variant?: BannerVariant;
  title?: ReactNode;
  icon?: ReactNode;
  action?: ReactNode;
  onDismiss?: (() => void) | undefined;
  children?: ReactNode;
  className?: string | undefined;
}

const VARIANT_CLASSES: Record<BannerVariant, string> = {
  brand: "bg-bg-brand-strongest text-fg-brand-strong",
  neutral: "bg-bg-moderate text-fg-medium",
  success: "bg-bg-success-strong text-fg-success-bolder",
  warning: "bg-bg-warning-strongest text-fg-warning-bolder",
  danger: "bg-bg-danger-strongest text-fg-danger-bolder",
};

const ICON_CLASSES: Record<BannerVariant, string> = {
  brand: "text-icon-brand-strong",
  neutral: "text-icon-lighter",
  success: "text-icon-success-bolder",
  warning: "text-icon-warning-bolder",
  danger: "text-icon-danger-bolder",
};

export function Banner({
  variant = "neutral",
  title,
  icon,
  action,
  onDismiss,
  children,
  className = "",
}: BannerProps) {
  return (
    <div
      role={variant === "danger" ? "alert" : "status"}
      className={`flex items-start gap-2 rounded-lg p-3 text-body-sm ${VARIANT_CLASSES[variant]} ${className}`}
    >
      <span className={`flex h-5 shrink-0 items-center ${ICON_CLASSES[variant]}`}>
        {icon ?? <DefaultIcon variant={variant} />}
      </span>
      <div className="flex min-w-0 flex-1 flex-col gap-0.5 py-0 leading-5">
        {title && <p className="font-medium">{title}</p>}
        {children && <div className="wrap-break-word">{children}</div>}
      </div>
      {action}
      {onDismiss && (
        <button
          type="button"
          onClick={onDismiss}
          aria-label="Dismiss"
          className="flex size-5 shrink-0 items-center justify-center rounded-xs text-icon-moderate transition-colors hover:text-icon-lighter"
        >
          <Icon name={IconName.CLOSE} size={20} />
        </button>
      )}
    </div>
  );
}

function DefaultIcon({ variant }: { variant: BannerVariant }) {
  if (variant === "brand") {
    return <Icon name={IconName.SPARKLE} size={20} />;
  }
  if (variant === "success") {
    return <Icon name={IconName.CHECK_CIRCLE} size={20} />;
  }
  if (variant === "warning") {
    return <Icon name={IconName.EXCLAMATION_TRIANGLE} size={20} />;
  }
  if (variant === "danger") {
    return <Icon name={IconName.EXCLAMATION_CIRCLE} size={20} />;
  }
  return <Icon name={IconName.INFO_CIRCLE} size={20} />;
}
