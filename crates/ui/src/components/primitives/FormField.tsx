import { ReactNode } from "react";
import { Input } from "./Input";
import { TextArea } from "./TextArea";

interface FormFieldProps {
  label: string;
  value: string;
  onChange: (value: string) => void;
  hint?: string;
  error?: string;
  type?: "text" | "password" | "number";
  mono?: boolean;
  multiline?: boolean;
  placeholder?: string;
  rows?: number;
  disabled?: boolean;
  trailing?: ReactNode;
}

export function FormField({
  label,
  value,
  onChange,
  hint,
  error,
  type = "text",
  mono = false,
  multiline = false,
  placeholder,
  rows = 4,
  disabled = false,
  trailing,
}: FormFieldProps) {
  const resolvedPlaceholder = placeholder ?? hint;
  const showsHint = hint !== undefined && placeholder !== undefined;

  return (
    <div className="flex flex-col gap-1.5">
      <div className="flex items-center justify-between gap-3">
        <label
          className={`text-body-sm font-medium ${disabled ? "text-fg-disabled" : "text-fg-medium"}`}
        >
          {label}
        </label>
        {trailing}
      </div>
      {multiline ? (
        <TextArea
          value={value}
          onChange={onChange}
          placeholder={resolvedPlaceholder}
          rows={rows}
          mono={mono}
          disabled={disabled}
          destructive={error !== undefined}
        />
      ) : (
        <Input
          type={type}
          value={value}
          onChange={onChange}
          placeholder={resolvedPlaceholder}
          mono={mono}
          disabled={disabled}
          destructive={error !== undefined}
        />
      )}
      {error ? (
        <p className="text-caption text-fg-danger-medium">{error}</p>
      ) : (
        showsHint && (
          <p className={`text-caption ${disabled ? "text-fg-disabled" : "text-fg-medium"}`}>
            {hint}
          </p>
        )
      )}
    </div>
  );
}
