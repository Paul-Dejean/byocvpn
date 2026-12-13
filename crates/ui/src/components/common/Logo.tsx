export type LogoSize = "sm" | "md" | "lg";

interface LogoProps {
  size?: LogoSize;
  className?: string;
}

const TILE_CLASSES: Record<LogoSize, string> = {
  sm: "size-8 rounded-md",
  md: "size-10.5 rounded-lg",
  lg: "size-16.5 rounded-xl",
};

const GLYPH_SIZES: Record<LogoSize, number> = {
  sm: 20,
  md: 24,
  lg: 40,
};

export function Logo({ size = "sm", className = "" }: LogoProps) {
  return (
    <span
      className={`flex shrink-0 items-center justify-center border border-bd-moderate bg-bg-bolder text-fg-lighter ${TILE_CLASSES[size]} ${className}`}
    >
      <svg
        viewBox="0 0 24 24"
        width={GLYPH_SIZES[size]}
        height={GLYPH_SIZES[size]}
        fill="currentColor"
        xmlns="http://www.w3.org/2000/svg"
        aria-label="ByocVPN"
        role="img"
      >
        <path d="M21.5 8C22.8807 8 24 9.11929 24 10.5V20.5996C24 22.4774 22.4774 24 20.5996 24H10.5C9.11929 24 8 22.8807 8 21.5C8 20.1193 9.11929 19 10.5 19H15.5996C17.4774 19 19 17.4774 19 15.5996V10.5C19 9.11929 20.1193 8 21.5 8ZM13.5 0C14.8807 0 16 1.11929 16 2.5C16 3.88071 14.8807 5 13.5 5H8.40039C6.52262 5 5 6.52262 5 8.40039V13.5C5 14.8807 3.88071 16 2.5 16C1.11929 16 0 14.8807 0 13.5V3.40039C0 1.52262 1.52262 0 3.40039 0H13.5ZM12 9C13.6569 9 15 10.3431 15 12C15 13.6569 13.6569 15 12 15C10.3431 15 9 13.6569 9 12C9 10.3431 10.3431 9 12 9Z" />
      </svg>
    </span>
  );
}
