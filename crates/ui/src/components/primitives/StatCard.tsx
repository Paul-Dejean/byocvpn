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
    <section className="flex min-h-27.5 flex-col justify-between gap-1 rounded-lg bg-bg-light px-4 py-3">
      <div className="flex flex-col gap-1.5">
        <div className="flex items-center justify-between gap-3">
          <h3 className="text-caption text-fg-lighter">{label}</h3>
          {action}
        </div>
        {value !== undefined && (
          <p className="text-body font-medium text-fg-lighter text-numeric">{value}</p>
        )}
      </div>
      {children}
      {caption !== undefined && <p className="text-caption text-fg-moderate">{caption}</p>}
    </section>
  );
}
