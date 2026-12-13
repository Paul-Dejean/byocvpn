import { ReactNode } from "react";

export type StatusCardSpacing = "sm" | "md";

interface StatusCardProps {
  title?: string;
  columns?: 1 | 2;
  spacing?: StatusCardSpacing;
  children: ReactNode;
}

const COLUMN_CLASSES: Record<1 | 2, string> = {
  1: "flex flex-col",
  2: "grid grid-cols-2",
};

const SPACING_CLASSES: Record<StatusCardSpacing, string> = {
  sm: "gap-2",
  md: "gap-3",
};

export function StatusCard({ title, columns = 1, spacing = "md", children }: StatusCardProps) {
  return (
    <section className={`flex flex-col rounded-lg bg-bg-light p-4 ${SPACING_CLASSES[spacing]}`}>
      {title && <h3 className="text-body-sm text-fg-lighter">{title}</h3>}
      <div className={`${COLUMN_CLASSES[columns]} ${SPACING_CLASSES[spacing]}`}>{children}</div>
    </section>
  );
}
