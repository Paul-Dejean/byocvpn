import { ReactNode } from "react";

export type TooltipPlacement = "top" | "bottom";

interface TooltipProps {
  title?: string;
  content: ReactNode;
  placement?: TooltipPlacement;
  className?: string;
  children: ReactNode;
}

const PLACEMENT_CLASSES: Record<TooltipPlacement, string> = {
  top: "bottom-full mb-2",
  bottom: "top-full mt-2",
};

export function Tooltip({
  title,
  content,
  placement = "top",
  className = "",
  children,
}: TooltipProps) {
  const hasSupportingText = title !== undefined;

  return (
    <span className={`group/tooltip relative inline-flex ${className}`}>
      {children}
      <span
        role="tooltip"
        className={`pointer-events-none absolute left-1/2 z-40 -translate-x-1/2 rounded-lg border border-bg-faint bg-bg-light text-left text-caption opacity-0 shadow-popover transition-opacity group-focus-within/tooltip:opacity-100 group-hover/tooltip:opacity-100 ${
          hasSupportingText ? "flex w-80 flex-col gap-2 p-3" : "w-max max-w-80 px-3 py-2"
        } ${PLACEMENT_CLASSES[placement]}`}
      >
        {hasSupportingText ? (
          <>
            <span className="block font-semibold text-fg-lighter">{title}</span>
            <span className="block font-medium text-fg-medium">{content}</span>
          </>
        ) : (
          <span className="block font-semibold text-fg-lighter">{content}</span>
        )}
      </span>
    </span>
  );
}
