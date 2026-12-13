import { ReactNode } from "react";

export type TooltipPlacement = "top" | "bottom";
export type TooltipAlign = "start" | "center" | "end";

interface TooltipProps {
  title?: string;
  content: ReactNode;
  placement?: TooltipPlacement;
  align?: TooltipAlign;
  className?: string;
  children: ReactNode;
}

const PLACEMENT_CLASSES: Record<TooltipPlacement, string> = {
  top: "bottom-full mb-2",
  bottom: "top-full mt-2",
};

const ARROW_CLASSES: Record<TooltipPlacement, string> = {
  top: "top-full",
  bottom: "bottom-full rotate-180",
};

const BUBBLE_ALIGN_CLASSES: Record<TooltipAlign, string> = {
  start: "left-1/2 -translate-x-5",
  center: "left-1/2 -translate-x-1/2",
  end: "right-1/2 translate-x-5",
};

const ARROW_ALIGN_CLASSES: Record<TooltipAlign, string> = {
  start: "left-3",
  center: "left-1/2 -translate-x-1/2",
  end: "right-3",
};

export function Tooltip({
  title,
  content,
  placement = "top",
  align = "center",
  className = "",
  children,
}: TooltipProps) {
  const hasSupportingText = title !== undefined;

  return (
    <span className={`group/tooltip relative inline-flex ${className}`}>
      {children}
      <span
        role="tooltip"
        className={`pointer-events-none absolute z-40 rounded-lg border border-bg-faint bg-bg-light text-left text-caption opacity-0 shadow-popover transition-opacity group-focus-within/tooltip:opacity-100 group-hover/tooltip:opacity-100 ${
          hasSupportingText ? "flex w-80 flex-col gap-1 p-3" : "w-max max-w-80 px-3 py-2"
        } ${PLACEMENT_CLASSES[placement]} ${BUBBLE_ALIGN_CLASSES[align]}`}
      >
        {hasSupportingText ? (
          <>
            <span className="block font-semibold text-fg-lighter">{title}</span>
            <span className="block font-medium text-fg-medium">{content}</span>
          </>
        ) : (
          <span className="block font-semibold text-fg-lighter">{content}</span>
        )}
        <span
          aria-hidden="true"
          className={`absolute h-1.5 w-4 overflow-hidden ${ARROW_CLASSES[placement]} ${ARROW_ALIGN_CLASSES[align]}`}
        >
          <span className="absolute -top-1.5 left-1/2 size-3 -translate-x-1/2 rotate-45 border border-bg-faint bg-bg-light" />
        </span>
      </span>
    </span>
  );
}
