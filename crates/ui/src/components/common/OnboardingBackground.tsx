import backgroundImageUrl from "../../assets/onboarding-background.png";

const BACKGROUND_HEIGHT = 425;
const IMAGE_WIDTH = 1439;
const IMAGE_HEIGHT = 446;
const GLOW_WIDTH = 2446;
const GLOW_HEIGHT = 324;
const GLOW_TOP = 249;
const GLOW_CENTER_OFFSET = 8;

export function OnboardingBackground() {
  return (
    <div
      aria-hidden="true"
      className="pointer-events-none absolute inset-x-0 bottom-0 overflow-hidden"
      style={{ height: BACKGROUND_HEIGHT }}
    >
      <div
        className="absolute left-1/2 rounded-full bg-white/2 mix-blend-overlay blur-[400px]"
        style={{
          top: GLOW_TOP,
          width: GLOW_WIDTH,
          height: GLOW_HEIGHT,
          marginLeft: GLOW_CENTER_OFFSET - GLOW_WIDTH / 2,
        }}
      />
      <div
        className="absolute inset-0 -scale-x-100 bg-bottom bg-no-repeat opacity-22 mix-blend-screen"
        style={{
          backgroundImage: `url(${backgroundImageUrl})`,
          backgroundSize: `${IMAGE_WIDTH}px ${IMAGE_HEIGHT}px`,
        }}
      />
    </div>
  );
}
