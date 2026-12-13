interface StepNumberProps {
  number: number;
  isActive?: boolean;
}

export function StepNumber({ number, isActive = false }: StepNumberProps) {
  return (
    <span
      className={`flex size-6.5 shrink-0 items-center justify-center ${
        isActive ? "rounded-lg border border-bd-moderate p-0.5" : ""
      }`}
    >
      <span
        className={`flex size-full items-center justify-center rounded-md border border-bd-medium bg-bg-medium text-body-sm font-medium ${
          isActive ? "text-fg-lighter" : "text-fg-medium"
        }`}
      >
        {number}
      </span>
    </span>
  );
}
