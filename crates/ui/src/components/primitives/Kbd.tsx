import { ReactNode } from "react";

interface KbdProps {
  children: ReactNode;
}

export function Kbd({ children }: KbdProps) {
  return (
    <kbd className="inline-flex h-5 min-w-8 items-center justify-center rounded-sm bg-bg-lighter px-1.5 font-sans text-caption font-medium text-fg-medium">
      {children}
    </kbd>
  );
}
