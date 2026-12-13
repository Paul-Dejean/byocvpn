export type SpinnerSize = "sm" | "md" | "lg";
export type SpinnerTone = "brand" | "current" | "on-brand";

interface SpinnerProps {
  size?: SpinnerSize;
  tone?: SpinnerTone;
  diameter?: number;
}

const SIZE_CLASSES: Record<SpinnerSize, string> = {
  sm: "size-3 border-2",
  md: "size-4 border-2",
  lg: "size-6 border-[3px]",
};

const TONE_CLASSES: Record<SpinnerTone, string> = {
  brand: "border-bd-moderate border-t-fg-brand-moderate",
  current: "border-current/25 border-t-current",
  "on-brand": "border-fg-on-brand/30 border-t-fg-on-brand",
};

export function Spinner({ size = "sm", tone = "brand", diameter }: SpinnerProps) {
  return (
    <div
      role="status"
      aria-label="Loading"
      style={diameter === undefined ? undefined : { width: diameter, height: diameter }}
      className={`shrink-0 animate-spin rounded-full ${SIZE_CLASSES[size]} ${TONE_CLASSES[tone]}`}
    />
  );
}
