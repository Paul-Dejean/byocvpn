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

const ICON_OPACITY_CLASSES: Record<StatusTone, string> = {
  protected: "opacity-70",
  unprotected: "",
  blocked: "",
};

export function StatusHero({ tone, icon, title, children }: StatusHeroProps) {
  return (
    <div className="flex flex-col items-center gap-4 px-3 py-4">
      <div
        className={`flex size-24 items-center justify-center rounded-full ${ICON_BACKGROUND_CLASSES[tone]} ${ICON_OPACITY_CLASSES[tone]}`}
      >
        <div
          className={`flex size-17.5 items-center justify-center rounded-full ${ICON_BACKGROUND_CLASSES[tone]}`}
        >
          {icon}
        </div>
      </div>
      <div className="flex flex-col items-center gap-2 text-center">
        <h2 className="text-highlight font-semibold text-fg-lighter">{title}</h2>
        {children}
      </div>
    </div>
  );
}
