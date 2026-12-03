import { ReactNode } from "react";

export type IconTileSize = "sm" | "md";

interface IconTileProps {
  size?: IconTileSize;
  className?: string;
  children: ReactNode;
}

const SIZE_CLASSES: Record<IconTileSize, string> = {
  sm: "size-8 rounded-lg",
  md: "size-12 rounded-xl",
};

export function IconTile({ size = "md", className = "", children }: IconTileProps) {
  return (
    <span
      className={`flex shrink-0 items-center justify-center border border-bd-moderate bg-bg-light text-icon-medium ${SIZE_CLASSES[size]} ${className}`}
    >
      {children}
    </span>
  );
}
