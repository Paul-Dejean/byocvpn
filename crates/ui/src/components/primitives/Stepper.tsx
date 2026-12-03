interface StepperProps {
  stepCount: number;
  activeStep: number;
  ariaLabel: string;
}

export function Stepper({ stepCount, activeStep, ariaLabel }: StepperProps) {
  return (
    <div
      role="progressbar"
      aria-label={ariaLabel}
      aria-valuemin={1}
      aria-valuemax={stepCount}
      aria-valuenow={activeStep}
      className="flex items-center gap-2"
    >
      {Array.from({ length: stepCount }, (_, index) => (
        <span
          key={index}
          className={`h-1.5 w-[34px] rounded-full transition-colors ${
            index < activeStep ? "bg-bg-brand-bolder" : "bg-bg-faint"
          }`}
        />
      ))}
    </div>
  );
}
