import { Star } from "lucide-react";
import { Region } from "../../types";
import { FlagIcon } from "../FlagIcon";
import { Checkbox } from "../primitives/Checkbox";
import { IconButton } from "../primitives/IconButton";

export interface RegionRowData {
  region: Region;
  countryName: string;
  city: string;
  countryCode: string;
}

interface RegionRowProps {
  row: RegionRowData;
  isSelected: boolean;
  isFavorite: boolean;
  onToggleFavorite: () => void;
  onSelect: () => void;
}

export function RegionRow({
  row,
  isSelected,
  isFavorite,
  onToggleFavorite,
  onSelect,
}: RegionRowProps) {
  return (
    <div
      role="option"
      aria-selected={isSelected}
      tabIndex={0}
      onClick={onSelect}
      onKeyDown={(event) => {
        if (event.target === event.currentTarget && (event.key === "Enter" || event.key === " ")) {
          event.preventDefault();
          onSelect();
        }
      }}
      className={`flex h-[58px] cursor-pointer items-center gap-3 rounded-lg px-3 transition-colors ${
        isSelected ? "bg-bg-light" : "hover:bg-bg-light"
      }`}
    >
      <span onClick={(event) => event.stopPropagation()}>
        <Checkbox
          checked={isSelected}
          onChange={onSelect}
          ariaLabel={`Select ${row.countryName}, ${row.city || row.region.name}`}
        />
      </span>
      <FlagIcon countryCode={row.countryCode} round size={28} />
      <div className="flex min-w-0 flex-1 flex-col">
        <span className="truncate text-body-sm text-fg-lighter">{row.countryName}</span>
        <span className="truncate text-caption text-fg-moderate">
          {row.city || row.region.name}
        </span>
      </div>
      <IconButton
        variant="outline"
        size="sm"
        onClick={(event) => {
          event.stopPropagation();
          onToggleFavorite();
        }}
        aria-label={isFavorite ? "Remove from favorites" : "Add to favorites"}
        aria-pressed={isFavorite}
        accent={isFavorite ? "brand" : "neutral"}
      >
        <Star size={14} className={isFavorite ? "fill-current" : ""} />
      </IconButton>
    </div>
  );
}
