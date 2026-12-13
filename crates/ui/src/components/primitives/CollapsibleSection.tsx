import { ReactNode } from "react";
import { Icon } from "./Icon";
import { IconName } from "../../types/icons";

interface CollapsibleSectionProps {
  title: string;
  subtitle?: string;
  icon?: ReactNode;
  isOpen: boolean;
  onToggle: () => void;
  children: ReactNode;
}

export function CollapsibleSection({
  title,
  subtitle,
  icon,
  isOpen,
  onToggle,
  children,
}: CollapsibleSectionProps) {
  return (
    <section className={`flex flex-col rounded-xl bg-bg-light ${isOpen ? "gap-1.5" : ""}`}>
      <button
        type="button"
        onClick={onToggle}
        aria-expanded={isOpen}
        className="flex w-full items-center gap-3 rounded-xl px-5 py-4 text-left transition-colors hover:bg-bg-lighter"
      >
        {icon && <span className="shrink-0 text-fg-medium">{icon}</span>}
        <span className="flex min-w-0 flex-1 flex-col gap-0.5">
          <span className="text-body-sm font-medium text-fg-lighter">{title}</span>
          {subtitle && <span className="text-caption text-fg-medium">{subtitle}</span>}
        </span>
        <Icon
          name={IconName.ANGLE_DOWN}
          size={16}
          className={`shrink-0 text-icon-medium transition-transform ${isOpen ? "rotate-180" : ""}`}
        />
      </button>
      <div hidden={!isOpen}>{children}</div>
    </section>
  );
}
