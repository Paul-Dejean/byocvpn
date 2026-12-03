import { ReactNode, useEffect, useRef, useState } from "react";

export type PopoverAlign = "start" | "end";
export type PopoverBorder = "lighter" | "moderate";

interface PopoverProps {
  trigger: ReactNode;
  align?: PopoverAlign;
  border?: PopoverBorder;
  width?: number | undefined;
  className?: string;
  children: (close: () => void) => ReactNode;
}

const ALIGN_CLASSES: Record<PopoverAlign, string> = {
  start: "left-0",
  end: "right-0",
};

const BORDER_CLASSES: Record<PopoverBorder, string> = {
  lighter: "border-bd-lighter",
  moderate: "border-bd-moderate",
};

export function Popover({
  trigger,
  align = "end",
  border = "lighter",
  width,
  className = "",
  children,
}: PopoverProps) {
  const [isOpen, setIsOpen] = useState(false);
  const containerRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (!isOpen) {
      return undefined;
    }
    function handlePointerDown(event: PointerEvent) {
      const target = event.target;
      if (
        containerRef.current &&
        target instanceof Node &&
        !containerRef.current.contains(target)
      ) {
        setIsOpen(false);
      }
    }
    function handleKeyDown(event: KeyboardEvent) {
      if (event.key === "Escape") {
        event.stopPropagation();
        setIsOpen(false);
      }
    }
    document.addEventListener("pointerdown", handlePointerDown);
    document.addEventListener("keydown", handleKeyDown);
    return () => {
      document.removeEventListener("pointerdown", handlePointerDown);
      document.removeEventListener("keydown", handleKeyDown);
    };
  }, [isOpen]);

  const close = () => setIsOpen(false);
  const toggle = () => setIsOpen((previous) => !previous);

  return (
    <div ref={containerRef} className={`relative inline-flex ${className}`}>
      <div aria-expanded={isOpen} className="group/popover contents" onClick={toggle}>
        {trigger}
      </div>
      {isOpen && (
        <div
          className={`absolute top-full z-30 mt-1 rounded-lg border bg-bg-medium p-1 shadow-popover ${BORDER_CLASSES[border]} ${ALIGN_CLASSES[align]}`}
          style={width === undefined ? undefined : { width }}
        >
          {children(close)}
        </div>
      )}
    </div>
  );
}
