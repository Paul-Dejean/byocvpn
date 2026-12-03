import { ReactNode } from "react";

interface StatCardProps {
  label: string;
  value?: ReactNode;
  caption?: ReactNode;
  action?: ReactNode;
  children?: ReactNode;
}

export function StatCard({ label, value, caption, action, children }: StatCardProps) {
  return (
    <section className="flex min-h-[110px] flex-col justify-between gap-3 rounded-lg bg-bg-light px-4 py-3">
      <div className="flex items-start justify-between gap-3">
        <h3 className="text-caption text-fg-lighter">{label}</h3>
        {action}
      </div>
      {value !== undefined && (
        <p className="text-body font-medium text-fg-lighter text-numeric">{value}</p>
      )}
      {children}
      {caption !== undefined && <p className="text-caption text-fg-moderate">{caption}</p>}
    </section>
  );
}
