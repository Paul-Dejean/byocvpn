export type ProgressTone = "brand" | "success" | "warning" | "danger";
export type ProgressSize = "sm" | "md";

interface ProgressBarProps {
  value: number;
  tone?: ProgressTone;
  size?: ProgressSize;
  ariaLabel: string;
}

const TONE_CLASSES: Record<ProgressTone, string> = {
  brand: "bg-bg-brand-moderate",
  success: "bg-fg-success-moderate",
  warning: "bg-fg-warning-medium",
  danger: "bg-fg-danger-medium",
};

const TRACK_CLASSES: Record<ProgressSize, string> = {
  sm: "h-1 bg-bg-lighter",
  md: "h-1.5 bg-bg-faint",
};

export function ProgressBar({ value, tone = "brand", size = "sm", ariaLabel }: ProgressBarProps) {
  const clampedValue = Math.min(1, Math.max(0, value));
  const fillClasses = tone === "brand" && size === "md" ? "bg-bg-brand-bolder" : TONE_CLASSES[tone];

  return (
    <div
      role="progressbar"
      aria-label={ariaLabel}
      aria-valuemin={0}
      aria-valuemax={100}
      aria-valuenow={Math.round(clampedValue * 100)}
      className={`w-full overflow-hidden rounded-full ${TRACK_CLASSES[size]}`}
    >
      <div
        className={`h-full rounded-full transition-[width] duration-300 ${fillClasses}`}
        style={{ width: `${clampedValue * 100}%` }}
      />
    </div>
  );
}
