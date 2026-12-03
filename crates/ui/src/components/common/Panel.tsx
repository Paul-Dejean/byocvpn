import { CSSProperties, ReactNode } from "react";

export type PanelPadding = "md" | "lg";

interface PanelProps {
  padding?: PanelPadding;
  className?: string;
  style?: CSSProperties;
  children: ReactNode;
}

const PADDING_CLASSES: Record<PanelPadding, string> = {
  md: "p-4",
  lg: "p-6",
};

export function Panel({ padding = "md", className = "", style, children }: PanelProps) {
  return (
    <section
      style={style}
      className={`flex min-h-0 flex-col rounded-xl bg-bg-moderate ${PADDING_CLASSES[padding]} ${className}`}
    >
      {children}
    </section>
  );
}

interface PanelHeaderProps {
  title: string;
  description: string;
  action?: ReactNode;
}

export function PanelHeader({ title, description, action }: PanelHeaderProps) {
  return (
    <header className="flex shrink-0 items-start justify-between gap-4">
      <div className="flex min-w-0 flex-col gap-1">
        <h1 className="text-body font-medium text-fg-lighter">{title}</h1>
        <p className="text-caption text-fg-moderate">{description}</p>
      </div>
      {action}
    </header>
  );
}
