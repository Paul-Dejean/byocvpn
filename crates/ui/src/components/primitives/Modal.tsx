import { ReactNode, useEffect } from "react";
import { useIsMobileLayout } from "../../hooks/useIsMobileLayout";
import { MobileSheet } from "./MobileSheet";

export const MODAL_WIDTH_DEFAULT = 440;

interface ModalProps {
  isOpen: boolean;
  onClose: () => void;
  width?: number;
  className?: string;
  children: ReactNode;
}

export function Modal({
  isOpen,
  onClose,
  width = MODAL_WIDTH_DEFAULT,
  className = "",
  children,
}: ModalProps) {
  const isMobileLayout = useIsMobileLayout();

  useEffect(() => {
    if (!isOpen) {
      return undefined;
    }
    function handleKeyDown(event: KeyboardEvent) {
      if (event.key === "Escape") {
        onClose();
      }
    }
    window.addEventListener("keydown", handleKeyDown);
    return () => window.removeEventListener("keydown", handleKeyDown);
  }, [isOpen, onClose]);

  if (isMobileLayout) {
    return (
      <MobileSheet isOpen={isOpen} onClose={onClose} isFullHeight>
        {children}
      </MobileSheet>
    );
  }

  if (!isOpen) {
    return null;
  }

  return (
    <div
      className="absolute inset-0 z-40 flex items-center justify-center bg-overlay/70 backdrop-blur-xs"
      onClick={onClose}
    >
      <div
        role="dialog"
        aria-modal="true"
        onClick={(event) => event.stopPropagation()}
        style={{ width }}
        className={`flex max-h-[calc(100%-48px)] max-w-[calc(100%-48px)] flex-col gap-6 overflow-hidden rounded-2xl bg-bg-moderate p-5 ${className}`}
      >
        {children}
      </div>
    </div>
  );
}

interface ModalHeaderProps {
  title: ReactNode;
  subtitle?: ReactNode;
  action?: ReactNode;
}

export function ModalHeader({ title, subtitle, action }: ModalHeaderProps) {
  return (
    <header className="flex shrink-0 items-start justify-between gap-4">
      <div className="flex min-w-0 flex-col gap-1.5">
        <h2 className="text-body-sm font-medium text-fg-lighter">{title}</h2>
        {subtitle && <p className="text-body-sm text-fg-medium">{subtitle}</p>}
      </div>
      {action}
    </header>
  );
}

interface ModalFooterProps {
  leading?: ReactNode;
  children: ReactNode;
}

export function ModalFooter({ leading, children }: ModalFooterProps) {
  return (
    <footer className="flex shrink-0 items-center justify-between gap-3">
      <div className="flex items-center gap-3">{leading}</div>
      <div className="flex items-center gap-2">{children}</div>
    </footer>
  );
}
