import { ButtonHTMLAttributes, ReactNode } from "react";

interface CardProps extends ButtonHTMLAttributes<HTMLButtonElement> {
  logo: ReactNode;
  label: ReactNode;
}

export function Card({ logo, label, className = "", ...buttonProps }: CardProps) {
  return (
    <button
      type="button"
      className={`flex w-[126px] flex-col items-start gap-2 rounded-lg border border-bd-moderate bg-bg-strong p-4 text-left transition-colors hover:border-bd-bolder hover:bg-bg-bolder active:border-bd-moderate active:bg-bg-bolder disabled:pointer-events-none disabled:text-fg-disabled ${className}`}
      {...buttonProps}
    >
      <span className="flex size-6 items-center justify-center">{logo}</span>
      <span className="w-full truncate text-caption font-medium text-fg-lighter">{label}</span>
    </button>
  );
}
