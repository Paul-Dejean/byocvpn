interface PanelFieldProps {
  label: string;
  value: string;
  wrap?: boolean;
}

export function PanelField({ label, value, wrap = false }: PanelFieldProps) {
  return (
    <div className="flex min-w-0 flex-col gap-0.5">
      <span className="text-caption text-fg-moderate">{label}</span>
      <span
        className={`text-body-sm text-fg-lighter text-numeric ${wrap ? "break-all" : "truncate"}`}
        title={value}
      >
        {value}
      </span>
    </div>
  );
}
