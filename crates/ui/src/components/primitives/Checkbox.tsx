import { ReactNode } from "react";
import { Icon } from "./Icon";
import { IconName } from "../../types/icons";

interface CheckboxProps {
  checked: boolean;
  onChange: (checked: boolean) => void;
  label?: ReactNode;
  description?: ReactNode;
  indeterminate?: boolean;
  disabled?: boolean;
  ariaLabel?: string;
}

export function Checkbox({
  checked,
  onChange,
  label,
  description,
  indeterminate = false,
  disabled = false,
  ariaLabel,
}: CheckboxProps) {
  const isFilled = checked || indeterminate;

  return (
    <label
      className={`flex items-start gap-2 ${disabled ? "cursor-not-allowed" : "cursor-pointer"}`}
    >
      <span className="relative flex h-5 shrink-0 items-center">
        <input
          type="checkbox"
          checked={checked}
          disabled={disabled}
          aria-label={ariaLabel}
          onChange={(event) => onChange(event.target.checked)}
          className="peer sr-only"
        />
        <span
          aria-hidden="true"
          className={`flex size-4 items-center justify-center rounded-sm border transition-colors peer-focus-visible:shadow-focus peer-disabled:bg-bg-disabled ${
            isFilled
              ? "border-transparent bg-bg-brand-bolder text-icon-lighter peer-disabled:text-icon-disabled hover:bg-bg-brand-strong"
              : "border-bd-medium bg-bg-bolder text-transparent peer-focus-visible:border-bd-moderate peer-focus-visible:bg-bg-strong peer-disabled:border-bd-disabled hover:border-bd-bolder"
          }`}
        >
          {indeterminate ? (
            <Icon name={IconName.MINUS} size={12} />
          ) : (
            <Icon name={IconName.CHECK} size={12} />
          )}
        </span>
      </span>
      {(label || description) && (
        <span className="flex min-w-0 flex-col gap-0.5">
          {label && (
            <span className={`text-body-sm ${disabled ? "text-fg-disabled" : "text-fg-lighter"}`}>
              {label}
            </span>
          )}
          {description && (
            <span className={`text-caption ${disabled ? "text-fg-disabled" : "text-fg-medium"}`}>
              {description}
            </span>
          )}
        </span>
      )}
    </label>
  );
}
