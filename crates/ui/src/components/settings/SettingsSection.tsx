import { ReactNode } from "react";

interface SettingsSectionProps {
  title: string;
  children: ReactNode;
}

export function SettingsSection({ title, children }: SettingsSectionProps) {
  return (
    <section className="flex flex-col gap-3">
      <h2 className="text-body font-medium text-fg-lighter">{title}</h2>
      <div className="divide-y divide-bd-medium rounded-lg bg-bg-light">{children}</div>
    </section>
  );
}
