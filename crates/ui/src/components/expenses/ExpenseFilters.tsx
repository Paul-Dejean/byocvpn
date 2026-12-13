import { useState } from "react";
import { Icon } from "../primitives/Icon";
import { IconName } from "../../types/icons";
import {
  EMPTY_FILTER_SELECTION,
  ExpenseFilterOptions,
  ExpenseFilterSelection,
  ExpenseStatus,
} from "../../hooks/useExpenseFilters";
import { Button } from "../primitives/Button";
import { Checkbox } from "../primitives/Checkbox";
import { Link } from "../primitives/Link";
import { Popover } from "../primitives/Popover";

interface ExpenseFiltersProps {
  selection: ExpenseFilterSelection;
  options: ExpenseFilterOptions;
  isActive: boolean;
  onApply: (selection: ExpenseFilterSelection) => void;
}

interface FilterPanelProps {
  selection: ExpenseFilterSelection;
  options: ExpenseFilterOptions;
  onApply: (selection: ExpenseFilterSelection) => void;
  onClose: () => void;
}

interface FilterGroupProps {
  label: string;
  values: string[];
  selectedValues: string[];
  labels?: Record<string, string>;
  onToggle: (value: string) => void;
}

const STATUS_LABELS: Record<string, string> = {
  [ExpenseStatus.Running]: "Running",
  [ExpenseStatus.Stopped]: "Stopped",
};

export function ExpenseFilters({ selection, options, isActive, onApply }: ExpenseFiltersProps) {
  return (
    <Popover
      align="end"
      width={256}
      trigger={
        <Button
          variant="outline"
          size="sm"
          icon={<Icon name={IconName.FILTER} size={14} />}
          className={
            isActive ? "border-bd-brand-strong bg-bg-brand-light text-fg-brand-moderate" : ""
          }
        >
          Filters
        </Button>
      }
    >
      {(close) => (
        <FilterPanel selection={selection} options={options} onApply={onApply} onClose={close} />
      )}
    </Popover>
  );
}

function FilterPanel({ selection, options, onApply, onClose }: FilterPanelProps) {
  const [draft, setDraft] = useState<ExpenseFilterSelection>(selection);

  return (
    <div className="flex flex-col gap-3 p-2">
      <div className="flex items-center justify-between">
        <span className="text-body-sm font-medium text-fg-lighter">Filters</span>
        <Link size="sm" tone="neutral" onClick={() => setDraft(EMPTY_FILTER_SELECTION)}>
          Reset
        </Link>
      </div>
      <FilterGroup
        label="Status"
        values={Object.values(ExpenseStatus)}
        selectedValues={draft.statuses}
        labels={STATUS_LABELS}
        onToggle={(status) => {
          if (!isExpenseStatus(status)) return;
          setDraft((previous) => ({
            ...previous,
            statuses: toggleValue(previous.statuses, status),
          }));
        }}
      />
      {options.locations.length > 0 && (
        <FilterGroup
          label="Location"
          values={options.locations}
          selectedValues={draft.locations}
          onToggle={(location) =>
            setDraft((previous) => ({
              ...previous,
              locations: toggleValue(previous.locations, location),
            }))
          }
        />
      )}
      {options.clouds.length > 0 && (
        <FilterGroup
          label="Cloud"
          values={options.clouds}
          selectedValues={draft.clouds}
          onToggle={(cloud) =>
            setDraft((previous) => ({ ...previous, clouds: toggleValue(previous.clouds, cloud) }))
          }
        />
      )}
      <div className="flex items-center justify-end gap-2 border-t border-bd-moderate pt-3">
        <Button variant="secondary" size="sm" onClick={onClose}>
          Cancel
        </Button>
        <Button
          variant="primary"
          size="sm"
          onClick={() => {
            onApply(draft);
            onClose();
          }}
        >
          Apply
        </Button>
      </div>
    </div>
  );
}

function FilterGroup({ label, values, selectedValues, labels, onToggle }: FilterGroupProps) {
  return (
    <div className="flex flex-col gap-1">
      <span className="text-caption text-fg-moderate">{label}</span>
      <div className="flex flex-col">
        {values.map((value) => (
          <div key={value} className="flex h-7 items-center">
            <Checkbox
              label={labels?.[value] ?? value}
              checked={selectedValues.includes(value)}
              onChange={() => onToggle(value)}
            />
          </div>
        ))}
      </div>
    </div>
  );
}

function toggleValue<Value extends string>(values: Value[], value: Value): Value[] {
  return values.includes(value)
    ? values.filter((existing) => existing !== value)
    : [...values, value];
}

function isExpenseStatus(value: string): value is ExpenseStatus {
  return Object.values<string>(ExpenseStatus).includes(value);
}
