import { ButtonHTMLAttributes, ReactNode } from "react";

export type IconButtonVariant = "ghost" | "outline" | "secondary";
export type IconButtonAccent = "neutral" | "brand" | "danger" | "warning";
export type IconButtonSize = "sm" | "md" | "lg";

interface IconButtonProps extends ButtonHTMLAttributes<HTMLButtonElement> {
  variant?: IconButtonVariant;
  accent?: IconButtonAccent;
  size?: IconButtonSize;
  children: ReactNode;
}

const VARIANT_CLASSES: Record<IconButtonVariant, string> = {
  ghost: "bg-transparent hover:bg-bg-lighter active:bg-bg-faint",
  outline:
    "border border-bd-bolder bg-transparent hover:bg-bg-lighter active:bg-bg-faint disabled:border-bd-disabled disabled:bg-bg-disabled",
  secondary: "bg-bg-faint hover:bg-bg-light active:bg-bg-moderate disabled:bg-bg-disabled",
};

const ACCENT_CLASSES: Record<IconButtonAccent, string> = {
  neutral: "text-icon-medium hover:text-icon-lighter",
  brand: "text-icon-medium hover:text-fg-brand-moderate",
  danger: "text-icon-medium hover:text-fg-danger-medium",
  warning: "text-fg-warning-medium hover:text-fg-warning-medium",
};

const SIZE_CLASSES: Record<IconButtonSize, string> = {
  sm: "size-6 rounded-md",
  md: "size-7 rounded-md",
  lg: "size-8 rounded-lg",
};

export function IconButton({
  variant = "ghost",
  accent = "neutral",
  size = "md",
  className = "",
  children,
  ...buttonProps
}: IconButtonProps) {
  return (
    <button
      type="button"
      className={`inline-flex shrink-0 items-center justify-center transition-colors disabled:pointer-events-none disabled:text-fg-disabled ${VARIANT_CLASSES[variant]} ${ACCENT_CLASSES[accent]} ${SIZE_CLASSES[size]} ${className}`}
      {...buttonProps}
    >
      {children}
    </button>
  );
}
