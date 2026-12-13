export type PanelFieldValueStyle = "medium" | "numeric" | "caption";

interface PanelFieldProps {
  label: string;
  value: string;
  valueStyle?: PanelFieldValueStyle;
  wrap?: boolean;
}

const VALUE_CLASSES: Record<PanelFieldValueStyle, string> = {
  medium: "text-body-sm font-medium",
  numeric: "text-body-sm text-numeric",
  caption: "text-caption",
};

export function PanelField({ label, value, valueStyle = "medium", wrap = false }: PanelFieldProps) {
  return (
    <div className="flex min-w-0 flex-col gap-0.5">
      <span className="text-caption font-medium text-fg-medium">{label}</span>
      <span
        className={`text-fg-lighter ${VALUE_CLASSES[valueStyle]} ${wrap ? "break-all" : "truncate"}`}
        title={value}
      >
        {value}
      </span>
    </div>
  );
}
