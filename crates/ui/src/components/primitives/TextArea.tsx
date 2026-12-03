import { TextareaHTMLAttributes } from "react";

interface TextAreaProps extends Omit<TextareaHTMLAttributes<HTMLTextAreaElement>, "onChange"> {
  value: string;
  onChange: (value: string) => void;
  destructive?: boolean;
  mono?: boolean;
}

const TEXT_AREA_CLASSES =
  "min-h-20 w-full resize-y rounded-lg border bg-bg-bolder p-2 text-body-sm text-fg-lighter outline-none transition-[border-color,box-shadow] placeholder:text-fg-moderate disabled:cursor-not-allowed disabled:border-bd-disabled disabled:bg-bg-disabled disabled:text-fg-disabled disabled:placeholder:text-fg-disabled";

const TEXT_AREA_BORDER_CLASSES =
  "border-bd-moderate hover:border-bd-bolder focus:border-bd-moderate focus:shadow-focus";

const TEXT_AREA_DESTRUCTIVE_BORDER_CLASSES =
  "border-bd-danger-strong hover:border-bd-danger-strong focus:border-bd-danger-strong focus:shadow-focus-danger";

export function TextArea({
  value,
  onChange,
  destructive = false,
  mono = false,
  className = "",
  ...textAreaProps
}: TextAreaProps) {
  return (
    <textarea
      value={value}
      onChange={(event) => onChange(event.target.value)}
      className={`${TEXT_AREA_CLASSES} ${destructive ? TEXT_AREA_DESTRUCTIVE_BORDER_CLASSES : TEXT_AREA_BORDER_CLASSES} ${mono ? "font-mono text-caption" : ""} ${className}`}
      {...textAreaProps}
    />
  );
}
