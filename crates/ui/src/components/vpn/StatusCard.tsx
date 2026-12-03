import { ReactNode } from "react";

interface StatusCardProps {
  title?: string;
  columns?: 1 | 2;
  children: ReactNode;
}

const COLUMN_CLASSES: Record<1 | 2, string> = {
  1: "flex flex-col gap-3",
  2: "grid grid-cols-2 gap-x-4 gap-y-3",
};

export function StatusCard({ title, columns = 1, children }: StatusCardProps) {
  return (
    <section className="flex flex-col gap-3 rounded-lg bg-bg-light p-4">
      {title && <h3 className="text-body-sm text-fg-lighter">{title}</h3>}
      <div className={COLUMN_CLASSES[columns]}>{children}</div>
    </section>
  );
}
