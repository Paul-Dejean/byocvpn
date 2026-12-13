import { ButtonHTMLAttributes, ReactNode } from "react";

export type MenuItemTone = "neutral" | "danger";

interface MenuProps {
  children: ReactNode;
}

interface MenuItemProps extends ButtonHTMLAttributes<HTMLButtonElement> {
  icon?: ReactNode;
  trailing?: ReactNode;
  tone?: MenuItemTone;
  selected?: boolean;
  children: ReactNode;
}

const ICON_TONE_CLASSES: Record<MenuItemTone, string> = {
  neutral: "text-icon-medium",
  danger: "text-icon-danger-moderate",
};

const TONE_CLASSES: Record<MenuItemTone, string> = {
  neutral: "text-fg-lighter hover:bg-bg-light focus-visible:bg-bg-light",
  danger:
    "text-fg-danger-moderate hover:bg-bg-danger-faint focus-visible:bg-bg-danger-faint focus-visible:shadow-focus-danger",
};

export function Menu({ children }: MenuProps) {
  return (
    <div role="menu" className="flex flex-col gap-0.5">
      {children}
    </div>
  );
}

export function MenuItem({
  icon,
  trailing,
  tone = "neutral",
  selected = false,
  className = "",
  children,
  ...buttonProps
}: MenuItemProps) {
  return (
    <button
      type="button"
      role="menuitem"
      className={`flex h-8 w-full items-center gap-2 rounded-md px-2 py-1.5 text-left text-body-sm whitespace-nowrap transition-colors disabled:pointer-events-none disabled:text-fg-disabled ${TONE_CLASSES[tone]} ${selected ? "bg-bg-light" : ""} ${className}`}
      {...buttonProps}
    >
      {icon && (
        <span
          className={`flex size-4 shrink-0 items-center justify-center ${buttonProps.disabled ? "text-icon-disabled" : ICON_TONE_CLASSES[tone]}`}
        >
          {icon}
        </span>
      )}
      <span className="min-w-0 flex-1 truncate">{children}</span>
      {trailing && <span className="flex shrink-0 items-center text-fg-medium">{trailing}</span>}
    </button>
  );
}

export function MenuDivider() {
  return <div role="separator" className="my-1 border-t border-bd-medium" />;
}
