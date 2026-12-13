interface ToggleProps {
  checked: boolean;
  onChange: () => void;
  ariaLabel: string;
  disabled?: boolean;
}

export function Toggle({ checked, onChange, ariaLabel, disabled = false }: ToggleProps) {
  const enabledKnobClasses = checked ? "bg-fg-lighter" : "bg-fg-medium";
  const knobClasses = disabled ? "bg-fg-disabled" : enabledKnobClasses;

  return (
    <button
      type="button"
      role="switch"
      aria-checked={checked}
      aria-label={ariaLabel}
      disabled={disabled}
      onClick={onChange}
      className={`inline-flex h-4 w-7 shrink-0 items-center rounded-full border p-px transition-colors disabled:pointer-events-none disabled:border-bd-disabled disabled:bg-bg-disabled ${
        checked
          ? "border-transparent bg-bg-brand-bolder hover:bg-bg-brand-strong"
          : "border-bd-moderate bg-bg-moderate hover:border-bd-bolder hover:bg-bg-lighter focus-visible:bg-bg-faint"
      }`}
    >
      <span
        className={`size-3 rounded-full transition-transform ${checked ? "translate-x-3" : "translate-x-0"} ${knobClasses}`}
      />
    </button>
  );
}
