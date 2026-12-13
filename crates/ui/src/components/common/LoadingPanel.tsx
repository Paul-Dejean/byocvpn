import { Spinner } from "../primitives/Spinner";
import { OnboardingBackground } from "./OnboardingBackground";
import { Panel } from "./Panel";

interface LoadingPanelProps {
  message: string;
}

const SPINNER_DIAMETER = 20;

export function LoadingPanel({ message }: LoadingPanelProps) {
  return (
    <Panel className="relative h-full items-center justify-center overflow-hidden">
      <OnboardingBackground />
      <div className="relative flex flex-col items-center gap-3">
        <Spinner size="lg" diameter={SPINNER_DIAMETER} />
        <p className="text-caption text-fg-moderate">{message}</p>
      </div>
    </Panel>
  );
}
