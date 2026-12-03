import { ReactNode } from "react";

interface SectionLabelProps {
  children: ReactNode;
  count?: ReactNode;
  action?: ReactNode;
}

export function SectionLabel({ children, count, action }: SectionLabelProps) {
  return (
    <div className="flex h-6 items-center justify-between gap-3">
      <h2 className="text-caption font-medium tracking-wide text-fg-medium uppercase">
        {children}
        {count !== undefined && <span className="text-fg-moderate"> [{count}]</span>}
      </h2>
      {action}
    </div>
  );
}
