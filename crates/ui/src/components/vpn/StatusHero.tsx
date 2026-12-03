import { ReactNode } from "react";

export type StatusTone = "protected" | "unprotected" | "blocked";

interface StatusHeroProps {
  tone: StatusTone;
  icon: ReactNode;
  title: string;
  children?: ReactNode;
}

const ICON_BACKGROUND_CLASSES: Record<StatusTone, string> = {
  protected: "bg-bg-success-faint",
  unprotected: "bg-bg-danger-faint",
  blocked: "bg-bg-warning-faint",
};

export function StatusHero({ tone, icon, title, children }: StatusHeroProps) {
  return (
    <div className="flex flex-col items-center gap-6 px-2 pt-4 pb-2">
      <div
        className={`flex size-24 items-center justify-center rounded-full opacity-70 ${ICON_BACKGROUND_CLASSES[tone]}`}
      >
        {icon}
      </div>
      <div className="flex flex-col items-center gap-2 text-center">
        <h2 className="text-highlight font-semibold text-fg-lighter">{title}</h2>
        {children}
      </div>
    </div>
  );
}
