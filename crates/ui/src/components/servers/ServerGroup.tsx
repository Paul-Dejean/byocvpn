import { ReactNode } from "react";

interface ServerGroupProps {
  title: string;
  count: number;
  children: ReactNode;
}

export function ServerGroup({ title, count, children }: ServerGroupProps) {
  return (
    <section className="flex flex-col gap-3">
      <h2 className="flex h-6 items-center gap-1.5 px-1 text-caption font-medium text-fg-medium">
        <span>{title}</span>
        <span>[{count}]</span>
      </h2>
      <div className="flex flex-col gap-3">{children}</div>
    </section>
  );
}
