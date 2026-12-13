import backgroundImageUrl from "../../assets/onboarding-background.png";

const BACKGROUND_HEIGHT = 425;
const IMAGE_WIDTH = 1439;
const IMAGE_HEIGHT = 446;
const TEXTURE_OPACITY = 0.013;
const GLOW_WIDTH = 3246;
const GLOW_HEIGHT = 1124;
const GLOW_CENTER_TOP = 411;
const GLOW_CENTER_OFFSET = 8;
const GLOW_GRADIENT =
  "radial-gradient(closest-side, rgb(255 255 255 / 1%), rgb(255 255 255 / 0.5%) 50%, transparent)";

export function OnboardingBackground() {
  return (
    <div
      aria-hidden="true"
      className="pointer-events-none absolute inset-x-0 bottom-0 overflow-hidden"
      style={{ height: BACKGROUND_HEIGHT }}
    >
      <div
        className="absolute left-1/2"
        style={{
          top: GLOW_CENTER_TOP - GLOW_HEIGHT / 2,
          width: GLOW_WIDTH,
          height: GLOW_HEIGHT,
          marginLeft: GLOW_CENTER_OFFSET - GLOW_WIDTH / 2,
          backgroundImage: GLOW_GRADIENT,
        }}
      />
      <div
        className="absolute inset-0 -scale-x-100 bg-bottom bg-no-repeat"
        style={{
          opacity: TEXTURE_OPACITY,
          backgroundImage: `url(${backgroundImageUrl})`,
          backgroundSize: `${IMAGE_WIDTH}px ${IMAGE_HEIGHT}px`,
        }}
      />
    </div>
  );
}
