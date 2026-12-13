import type { SVGProps } from "react";
import { IconName } from "../../types/icons";

const ICON_VIEW_BOX = "0 0 24 24";
const DEFAULT_ICON_SIZE = 24;

const iconSources = import.meta.glob<string>("../../assets/icons/*.svg", {
  query: "?raw",
  import: "default",
  eager: true,
});

const ICON_MARKUP: Record<string, string> = Object.fromEntries(
  Object.entries(iconSources).map(([sourcePath, source]) => [
    extractIconName(sourcePath),
    extractInnerMarkup(source),
  ]),
);

interface IconProps extends Omit<SVGProps<SVGSVGElement>, "name" | "children"> {
  name: IconName;
  size?: number;
}

export function Icon({ name, size = DEFAULT_ICON_SIZE, className = "", ...svgProps }: IconProps) {
  const isLabelled = svgProps["aria-label"] !== undefined;

  return (
    <svg
      viewBox={ICON_VIEW_BOX}
      width={size}
      height={size}
      fill="none"
      role={isLabelled ? "img" : undefined}
      aria-hidden={isLabelled ? undefined : true}
      className={`shrink-0 ${className}`}
      {...svgProps}
      dangerouslySetInnerHTML={{ __html: ICON_MARKUP[name] ?? "" }}
    />
  );
}

function extractIconName(sourcePath: string): string {
  return sourcePath.slice(sourcePath.lastIndexOf("/") + 1).replace(".svg", "");
}

function extractInnerMarkup(source: string): string {
  return source.replace(/<\/?svg[^>]*>/g, "").trim();
}
