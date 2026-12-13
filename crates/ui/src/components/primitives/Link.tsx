import { ButtonHTMLAttributes, ReactNode } from "react";
import { Icon } from "./Icon";
import { IconName } from "../../types/icons";

export type LinkTone = "brand" | "neutral" | "inherit";
export type LinkSize = "sm" | "md";

interface LinkProps extends ButtonHTMLAttributes<HTMLButtonElement> {
  tone?: LinkTone;
  size?: LinkSize;
  external?: boolean;
  children: ReactNode;
}

const TONE_CLASSES: Record<LinkTone, string> = {
  brand: "text-fg-brand-moderate hover:text-fg-brand-bolder",
  neutral: "text-fg-medium hover:text-fg-lighter",
  inherit: "text-inherit underline underline-offset-2 hover:no-underline",
};

const SIZE_CLASSES: Record<LinkSize, string> = {
  sm: "text-caption",
  md: "text-body-sm",
};

export function Link({
  tone = "brand",
  size = "md",
  external = false,
  className = "",
  children,
  ...buttonProps
}: LinkProps) {
  return (
    <button
      type="button"
      className={`inline-flex items-center gap-0.5 rounded-xs font-medium transition-colors disabled:pointer-events-none disabled:text-fg-disabled ${TONE_CLASSES[tone]} ${SIZE_CLASSES[size]} ${className}`}
      {...buttonProps}
    >
      {children}
      {external && <Icon name={IconName.ARROW_UP_RIGHT} size={size === "sm" ? 12 : 14} />}
    </button>
  );
}
