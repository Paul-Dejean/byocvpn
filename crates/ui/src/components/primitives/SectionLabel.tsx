import { ReactNode } from "react";

interface SectionLabelProps {
  children: ReactNode;
  count?: ReactNode;
  action?: ReactNode;
}

export function SectionLabel({ children, count, action }: SectionLabelProps) {
  return (
    <div className="flex h-12 items-center justify-between gap-3 pl-1">
      <h2 className="text-caption font-medium tracking-wide text-fg-medium uppercase">
        {children}
        {count !== undefined && <span> [{count}]</span>}
      </h2>
      {action}
    </div>
  );
}
