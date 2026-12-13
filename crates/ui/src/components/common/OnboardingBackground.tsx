import backgroundImageUrl from "../../assets/onboarding-background.png";

const BACKGROUND_HEIGHT = 425;
const IMAGE_WIDTH = 1439;
const IMAGE_HEIGHT = 446;

export function OnboardingBackground() {
  return (
    <div
      aria-hidden="true"
      className="pointer-events-none absolute inset-x-0 bottom-0 -scale-x-100 bg-bottom bg-no-repeat opacity-22 mix-blend-screen"
      style={{
        height: BACKGROUND_HEIGHT,
        backgroundImage: `url(${backgroundImageUrl})`,
        backgroundSize: `${IMAGE_WIDTH}px ${IMAGE_HEIGHT}px`,
      }}
    />
  );
}
