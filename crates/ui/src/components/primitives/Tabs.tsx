import { ReactNode } from "react";

export interface TabOption<Value extends string> {
  value: Value;
  label: ReactNode;
  disabled?: boolean;
}

interface TabsProps<Value extends string> {
  value: Value;
  options: TabOption<Value>[];
  onChange: (value: Value) => void;
  ariaLabel: string;
}

export function Tabs<Value extends string>({
  value,
  options,
  onChange,
  ariaLabel,
}: TabsProps<Value>) {
  return (
    <div
      role="tablist"
      aria-label={ariaLabel}
      className="inline-flex items-center gap-1 rounded-lg border border-bd-moderate bg-bg-strong p-0.5"
    >
      {options.map((option) => (
        <TabItem
          key={option.value}
          selected={option.value === value}
          disabled={option.disabled ?? false}
          onClick={() => onChange(option.value)}
        >
          {option.label}
        </TabItem>
      ))}
    </div>
  );
}

interface TabItemProps {
  selected: boolean;
  disabled: boolean;
  onClick: () => void;
  children: ReactNode;
}

function TabItem({ selected, disabled, onClick, children }: TabItemProps) {
  return (
    <button
      type="button"
      role="tab"
      aria-selected={selected}
      disabled={disabled}
      onClick={onClick}
      className={`flex h-6 items-center gap-1.5 rounded-md px-2 text-body-sm font-medium whitespace-nowrap transition-colors disabled:pointer-events-none disabled:text-fg-disabled ${
        selected
          ? "bg-bg-lighter text-fg-lighter hover:bg-bg-faint"
          : "text-fg-medium hover:bg-bg-light hover:text-fg-lighter"
      }`}
    >
      {children}
    </button>
  );
}
