import { InputHTMLAttributes, ReactNode } from "react";
import { Icon } from "./Icon";
import { IconName } from "../../types/icons";

interface InputProps extends Omit<InputHTMLAttributes<HTMLInputElement>, "onChange"> {
  value: string;
  onChange: (value: string) => void;
  leadingIcon?: ReactNode;
  destructive?: boolean;
  mono?: boolean;
  onClear?: () => void;
}

const INPUT_CLASSES =
  "h-8 w-full rounded-lg border bg-bg-bolder px-2 text-body-sm text-fg-lighter outline-none transition-[border-color,box-shadow] placeholder:text-fg-moderate disabled:cursor-not-allowed disabled:border-bd-disabled disabled:bg-bg-disabled disabled:text-fg-disabled disabled:placeholder:text-fg-disabled";

const INPUT_BORDER_CLASSES =
  "border-bd-moderate hover:border-bd-bolder focus:border-bd-moderate focus:shadow-focus";

const INPUT_DESTRUCTIVE_BORDER_CLASSES =
  "border-bd-danger-strong hover:border-bd-danger-strong focus:border-bd-danger-strong focus:shadow-focus-danger";

export function Input({
  value,
  onChange,
  leadingIcon,
  destructive = false,
  mono = false,
  onClear,
  className = "",
  ...inputProps
}: InputProps) {
  const paddingClasses = `${leadingIcon ? "pl-7.5" : ""} ${onClear ? "pr-8" : ""}`;
  const fontClasses = mono ? "font-mono text-caption" : "";
  const iconClasses = value.length > 0 ? "text-icon-medium" : "text-icon-moderate";

  return (
    <div className={`group/input relative flex items-center ${className}`}>
      {leadingIcon && (
        <span
          className={`pointer-events-none absolute left-2 flex items-center transition-colors group-focus-within/input:text-icon-medium group-hover/input:text-icon-medium group-has-disabled/input:text-icon-disabled ${iconClasses}`}
        >
          {leadingIcon}
        </span>
      )}
      <input
        value={value}
        onChange={(event) => onChange(event.target.value)}
        className={`${INPUT_CLASSES} ${destructive ? INPUT_DESTRUCTIVE_BORDER_CLASSES : INPUT_BORDER_CLASSES} ${paddingClasses} ${fontClasses}`}
        {...inputProps}
      />
      {onClear && value.length > 0 && (
        <button
          type="button"
          onClick={onClear}
          aria-label="Clear"
          className="absolute right-2 flex items-center text-icon-moderate transition-colors hover:text-icon-lighter"
        >
          <Icon name={IconName.CLOSE} size={14} />
        </button>
      )}
    </div>
  );
}

interface SearchInputProps extends Omit<InputProps, "leadingIcon" | "onClear"> {
  value: string;
  onChange: (value: string) => void;
}

export function SearchInput({
  value,
  onChange,
  placeholder = "Search",
  ...inputProps
}: SearchInputProps) {
  return (
    <Input
      type="search"
      value={value}
      onChange={onChange}
      placeholder={placeholder}
      leadingIcon={<Icon name={IconName.SEARCH} size={16} />}
      onClear={() => onChange("")}
      {...inputProps}
    />
  );
}
