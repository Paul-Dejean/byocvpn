import { ReactNode } from "react";

interface RadioProps {
  name: string;
  value: string;
  checked: boolean;
  onChange: (value: string) => void;
  label?: ReactNode;
  disabled?: boolean;
  ariaLabel?: string;
}

export function Radio({
  name,
  value,
  checked,
  onChange,
  label,
  disabled = false,
  ariaLabel,
}: RadioProps) {
  return (
    <label
      className={`flex items-center gap-2 ${disabled ? "cursor-not-allowed" : "cursor-pointer"}`}
    >
      <span className="relative flex h-5 shrink-0 items-center">
        <input
          type="radio"
          name={name}
          value={value}
          checked={checked}
          disabled={disabled}
          aria-label={ariaLabel}
          onChange={() => onChange(value)}
          className="peer sr-only"
        />
        <span
          aria-hidden="true"
          className={`flex size-4 items-center justify-center rounded-full border transition-colors peer-focus-visible:shadow-focus peer-disabled:bg-bg-disabled ${
            checked
              ? "border-transparent bg-bg-brand-bolder hover:bg-bg-brand-strong"
              : "border-bd-moderate bg-bg-bolder peer-focus-visible:bg-bg-strong peer-disabled:border-bd-disabled hover:border-bd-bolder hover:bg-bg-light"
          }`}
        >
          {checked && (
            <span
              className={`size-1.5 rounded-full ${disabled ? "bg-fg-disabled" : "bg-fg-lighter"}`}
            />
          )}
        </span>
      </span>
      {label && (
        <span className={`text-body-sm ${disabled ? "text-fg-disabled" : "text-fg-lighter"}`}>
          {label}
        </span>
      )}
    </label>
  );
}
