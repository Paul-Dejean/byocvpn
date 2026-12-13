import { ButtonHTMLAttributes, ReactNode } from "react";
import { Spinner } from "./Spinner";

export type ButtonVariant =
  | "primary"
  | "secondary"
  | "outline"
  | "ghost"
  | "danger"
  | "danger-outline"
  | "danger-ghost";
export type ButtonSize = "sm" | "md" | "lg";

interface ButtonProps extends ButtonHTMLAttributes<HTMLButtonElement> {
  variant?: ButtonVariant;
  size?: ButtonSize;
  loading?: boolean;
  active?: boolean;
  icon?: ReactNode;
  trailingIcon?: ReactNode;
  iconOnly?: boolean;
  children: ReactNode;
}

const VARIANT_CLASSES: Record<ButtonVariant, string> = {
  primary:
    "bg-bg-brand-bolder text-fg-on-brand hover:bg-bg-brand-strong active:bg-bg-brand-strongest disabled:bg-bg-disabled disabled:text-fg-disabled",
  secondary:
    "bg-bg-faint text-fg-lighter hover:bg-bg-light active:bg-bg-moderate disabled:bg-bg-disabled disabled:text-fg-disabled",
  outline:
    "border border-bd-bolder bg-transparent text-fg-lighter hover:bg-bg-lighter focus-visible:bg-bg-light active:bg-bg-faint disabled:border-bd-disabled disabled:text-fg-disabled",
  ghost:
    "bg-transparent text-fg-lighter hover:bg-bg-lighter focus-visible:bg-bg-medium active:bg-bg-faint disabled:text-fg-disabled",
  danger:
    "bg-bg-danger-bolder text-fg-on-brand hover:bg-bg-danger-strong focus-visible:shadow-focus-danger active:bg-bg-danger-strongest disabled:bg-bg-disabled disabled:text-fg-disabled",
  "danger-outline":
    "border border-bd-bolder bg-transparent text-fg-danger-medium hover:bg-bg-danger-faint focus-visible:bg-bg-light focus-visible:shadow-focus-danger active:bg-bg-danger-lighter disabled:border-bd-disabled disabled:text-fg-disabled",
  "danger-ghost":
    "bg-transparent text-fg-danger-medium hover:bg-bg-danger-lighter focus-visible:bg-bg-danger-faint active:bg-bg-danger-faint disabled:text-fg-disabled",
};

const ACTIVE_CLASSES = "border-bd-brand-strong bg-bg-brand-light hover:bg-bg-brand-light";

const SIZE_CLASSES: Record<ButtonSize, string> = {
  sm: "h-6 gap-0.5 rounded-md px-1.5 text-caption font-medium",
  md: "h-7 gap-0.5 rounded-md px-2 text-body-sm font-medium",
  lg: "h-8 gap-1 rounded-lg px-3 text-body-sm font-medium",
};

const ICON_ONLY_SIZE_CLASSES: Record<ButtonSize, string> = {
  sm: "size-6 rounded-md",
  md: "size-7 rounded-md",
  lg: "size-8 rounded-lg",
};

const SPINNER_TONE: Record<ButtonVariant, "on-brand" | "current"> = {
  primary: "on-brand",
  danger: "on-brand",
  secondary: "current",
  outline: "current",
  ghost: "current",
  "danger-outline": "current",
  "danger-ghost": "current",
};

export function Button({
  variant = "primary",
  size = "md",
  loading = false,
  active = false,
  icon,
  trailingIcon,
  iconOnly = false,
  disabled,
  className = "",
  children,
  ...buttonProps
}: ButtonProps) {
  const sizeClasses = iconOnly ? ICON_ONLY_SIZE_CLASSES[size] : SIZE_CLASSES[size];

  return (
    <button
      type="button"
      disabled={disabled || loading}
      aria-pressed={active || undefined}
      className={`inline-flex shrink-0 items-center justify-center whitespace-nowrap transition-colors disabled:pointer-events-none disabled:[&_svg]:text-icon-disabled ${VARIANT_CLASSES[variant]} ${active ? ACTIVE_CLASSES : ""} ${sizeClasses} ${className}`}
      {...buttonProps}
    >
      {loading ? <Spinner size="sm" tone={SPINNER_TONE[variant]} /> : icon}
      {iconOnly ? (
        <span className="sr-only">{children}</span>
      ) : (
        <span className="pr-1 pl-0.5">{children}</span>
      )}
      {!loading && trailingIcon}
    </button>
  );
}
