import { ReactNode } from "react";
import { IconTile } from "./IconTile";

interface EmptyStateProps {
  icon: ReactNode;
  title: string;
  description: ReactNode;
  action?: ReactNode;
  className?: string;
}

export function EmptyState({ icon, title, description, action, className = "" }: EmptyStateProps) {
  return (
    <div className={`flex w-70 flex-col items-center gap-4 text-center ${className}`}>
      <IconTile>{icon}</IconTile>
      <div className="flex flex-col gap-2">
        <h2 className="text-body-sm font-semibold text-fg-lighter">{title}</h2>
        <p className="text-caption text-fg-medium">{description}</p>
      </div>
      {action}
    </div>
  );
}
