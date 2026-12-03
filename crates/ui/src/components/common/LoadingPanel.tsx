import { Spinner } from "../primitives/Spinner";
import { Panel } from "./Panel";

interface LoadingPanelProps {
  message: string;
}

export function LoadingPanel({ message }: LoadingPanelProps) {
  return (
    <Panel className="h-full items-center justify-center gap-3 bg-grid">
      <Spinner size="md" />
      <p className="text-body-sm text-fg-moderate">{message}</p>
    </Panel>
  );
}
