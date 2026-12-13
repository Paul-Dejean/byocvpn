import { ReactNode } from "react";
import { Circle, CircleCheck, Sparkles } from "lucide-react";

export type StepItemStatus = "todo" | "in-progress" | "done";

interface StepItemProps {
  status: StepItemStatus;
  children: ReactNode;
}

const TEXT_CLASSES: Record<StepItemStatus, string> = {
  todo: "text-fg-medium",
  "in-progress": "text-fg-lighter",
  done: "text-fg-lighter",
};

export function StepItem({ status, children }: StepItemProps) {
  return (
    <li className={`flex items-center gap-2 text-body-sm ${TEXT_CLASSES[status]}`}>
      <span className="flex size-4 shrink-0 items-center justify-center">
        <StepItemIcon status={status} />
      </span>
      <span className="min-w-0 flex-1">{children}</span>
    </li>
  );
}

function StepItemIcon({ status }: { status: StepItemStatus }) {
  if (status === "done") {
    return <CircleCheck size={16} className="text-icon-brand-medium" />;
  }
  if (status === "in-progress") {
    return <Sparkles size={16} className="animate-pulse text-icon-brand-medium" />;
  }
  return <Circle size={16} className="text-icon-brand-medium" />;
}
