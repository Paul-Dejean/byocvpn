import { ReactNode } from "react";
import { Icon } from "./Icon";
import { IconName } from "../../types/icons";
import { Menu, MenuItem } from "./Menu";
import { Popover } from "./Popover";

export interface SelectOption<Value extends string> {
  value: Value;
  label: string;
  icon?: ReactNode;
}

interface SelectProps<Value extends string> {
  value: Value | null;
  options: SelectOption<Value>[];
  onChange: (value: Value) => void;
  placeholder?: string;
  disabled?: boolean;
  ariaLabel: string;
  width?: number;
  menuWidth?: number;
  className?: string;
}

const TRIGGER_CLASSES =
  "flex h-8 w-full items-center justify-between gap-2 rounded-lg border border-bd-moderate bg-bg-bolder px-2 text-left text-body-sm font-medium text-fg-lighter transition-[border-color,box-shadow] group-aria-expanded/popover:border-bd-bolder hover:border-bd-bolder focus-visible:shadow-focus disabled:cursor-not-allowed disabled:border-bd-disabled disabled:bg-bg-disabled disabled:text-fg-disabled disabled:[&_svg]:text-icon-disabled";

export function Select<Value extends string>({
  value,
  options,
  onChange,
  placeholder = "Select",
  disabled = false,
  ariaLabel,
  width,
  menuWidth,
  className = "",
}: SelectProps<Value>) {
  const selectedOption = options.find((option) => option.value === value);

  return (
    <Popover
      align="end"
      border="moderate"
      width={menuWidth ?? width}
      className={className}
      trigger={
        <button
          type="button"
          aria-label={ariaLabel}
          aria-haspopup="listbox"
          disabled={disabled}
          style={width === undefined ? undefined : { width }}
          className={TRIGGER_CLASSES}
        >
          <span className="flex min-w-0 flex-1 items-center gap-2">
            {selectedOption?.icon}
            <span className={`truncate ${selectedOption ? "" : "font-normal text-fg-moderate"}`}>
              {selectedOption?.label ?? placeholder}
            </span>
          </span>
          <Icon name={IconName.ANGLE_DOWN} size={16} className="shrink-0 text-icon-moderate" />
        </button>
      }
    >
      {(close) => (
        <Menu>
          {options.map((option) => (
            <MenuItem
              key={option.value}
              role="option"
              icon={option.icon}
              aria-selected={option.value === value}
              trailing={
                option.value === value ? (
                  <Icon name={IconName.CHECK} size={16} className="text-icon-brand-medium" />
                ) : undefined
              }
              onClick={() => {
                onChange(option.value);
                close();
              }}
            >
              {option.label}
            </MenuItem>
          ))}
        </Menu>
      )}
    </Popover>
  );
}
