import { ReactNode } from "react";

interface NavItemProps {
  icon: ReactNode;
  label: string;
  value?: ReactNode;
  isActive: boolean;
  onClick: () => void;
}

export function NavItem({ icon, label, value, isActive, onClick }: NavItemProps) {
  return (
    <button
      type="button"
      aria-current={isActive ? "page" : undefined}
      onClick={onClick}
      className={`flex h-8 w-full items-center gap-2 rounded-lg py-1 pr-3 pl-2 text-body-sm text-fg-lighter transition-colors hover:bg-bg-light active:bg-bg-lighter ${
        isActive ? "bg-bg-light" : ""
      }`}
    >
      <span
        className={`flex size-4 shrink-0 items-center justify-center ${isActive ? "text-icon-lighter" : "text-icon-moderate"}`}
      >
        {icon}
      </span>
      <span className="min-w-0 flex-1 truncate text-left">{label}</span>
      {value !== undefined && (
        <span className="shrink-0 text-caption font-medium text-fg-moderate text-numeric">
          {value}
        </span>
      )}
    </button>
  );
}
