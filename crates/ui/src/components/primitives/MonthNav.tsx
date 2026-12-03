import { ChevronLeft, ChevronRight } from "lucide-react";
import { IconButton } from "./IconButton";

interface MonthNavProps {
  label: string;
  canGoPrevious: boolean;
  canGoNext: boolean;
  onPrevious: () => void;
  onNext: () => void;
}

export function MonthNav({ label, canGoPrevious, canGoNext, onPrevious, onNext }: MonthNavProps) {
  return (
    <div className="flex h-[30px] items-center gap-1 rounded-md border border-bd-moderate p-0.5">
      <IconButton
        size="sm"
        onClick={onPrevious}
        disabled={!canGoPrevious}
        aria-label="Previous month"
      >
        <ChevronLeft size={16} />
      </IconButton>
      <span className="min-w-18 px-1 text-center text-body-sm font-medium text-fg-lighter">
        {label}
      </span>
      <IconButton size="sm" onClick={onNext} disabled={!canGoNext} aria-label="Next month">
        <ChevronRight size={16} />
      </IconButton>
    </div>
  );
}
