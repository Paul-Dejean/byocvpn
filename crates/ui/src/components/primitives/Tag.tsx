import { ReactNode } from "react";

export type TagTone = "neutral" | "brand" | "success" | "danger" | "warning";

interface TagProps {
  tone?: TagTone;
  dot?: boolean;
  icon?: ReactNode;
  children: ReactNode;
}

const TONE_CLASSES: Record<TagTone, string> = {
  neutral: "bg-bg-light text-fg-lighter",
  brand: "bg-bg-brand-light text-fg-brand-bolder",
  success: "bg-bg-success-faint text-fg-success-moderate",
  danger: "bg-bg-danger-faint text-fg-danger-medium",
  warning: "bg-bg-warning-faint text-fg-warning-medium",
};

export function Tag({ tone = "neutral", dot = false, icon, children }: TagProps) {
  return (
    <span
      className={`inline-flex h-5 shrink-0 items-center gap-1 rounded-full px-2 text-caption whitespace-nowrap ${TONE_CLASSES[tone]}`}
    >
      {dot && <span className="size-1.5 rounded-full bg-current" aria-hidden="true" />}
      {icon}
      {children}
    </span>
  );
}
