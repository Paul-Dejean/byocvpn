import { ReactNode } from "react";

interface ServerGroupProps {
  title: string;
  count: number;
  children: ReactNode;
}

export function ServerGroup({ title, count, children }: ServerGroupProps) {
  return (
    <section className="flex flex-col gap-2">
      <h2 className="text-body-sm font-medium text-fg-lighter">
        {title} <span className="font-normal text-fg-moderate">[{count}]</span>
      </h2>
      <div className="flex flex-col gap-2">{children}</div>
    </section>
  );
}
