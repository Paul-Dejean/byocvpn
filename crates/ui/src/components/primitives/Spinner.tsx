export type SpinnerSize = "sm" | "md" | "lg";
export type SpinnerTone = "brand" | "current" | "on-brand";

interface SpinnerProps {
  size?: SpinnerSize;
  tone?: SpinnerTone;
}

const SIZE_CLASSES: Record<SpinnerSize, string> = {
  sm: "size-3 border-2",
  md: "size-4 border-2",
  lg: "size-6 border-[3px]",
};

const TONE_CLASSES: Record<SpinnerTone, string> = {
  brand: "border-bd-moderate border-t-icon-brand-medium",
  current: "border-current/25 border-t-current",
  "on-brand": "border-fg-on-brand/30 border-t-fg-on-brand",
};

export function Spinner({ size = "sm", tone = "brand" }: SpinnerProps) {
  return (
    <div
      role="status"
      aria-label="Loading"
      className={`shrink-0 animate-spin rounded-full ${SIZE_CLASSES[size]} ${TONE_CLASSES[tone]}`}
    />
  );
}
