export type ProgressTone = "brand" | "success" | "warning" | "danger";

interface ProgressBarProps {
  value: number;
  tone?: ProgressTone;
  ariaLabel: string;
}

const TONE_CLASSES: Record<ProgressTone, string> = {
  brand: "bg-bg-brand-moderate",
  success: "bg-fg-success-moderate",
  warning: "bg-fg-warning-medium",
  danger: "bg-fg-danger-medium",
};

export function ProgressBar({ value, tone = "brand", ariaLabel }: ProgressBarProps) {
  const clampedValue = Math.min(1, Math.max(0, value));

  return (
    <div
      role="progressbar"
      aria-label={ariaLabel}
      aria-valuemin={0}
      aria-valuemax={100}
      aria-valuenow={Math.round(clampedValue * 100)}
      className="h-1 w-full overflow-hidden rounded-full bg-bg-lighter"
    >
      <div
        className={`h-full rounded-full transition-[width] duration-300 ${TONE_CLASSES[tone]}`}
        style={{ width: `${clampedValue * 100}%` }}
      />
    </div>
  );
}
