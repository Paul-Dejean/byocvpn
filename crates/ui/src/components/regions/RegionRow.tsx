import { Icon } from "../primitives/Icon";
import { IconName } from "../../types/icons";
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
      className={`flex shrink-0 cursor-pointer items-center gap-3 rounded-lg p-2 transition-colors ${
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
      <div className="flex min-w-0 flex-1 flex-col gap-0.5">
        <span className="truncate text-body-sm font-medium text-fg-lighter">{row.countryName}</span>
        <span className="truncate text-body-sm text-fg-medium">{row.city || row.region.name}</span>
      </div>
      <IconButton
        variant="outline"
        size="md"
        onClick={(event) => {
          event.stopPropagation();
          onToggleFavorite();
        }}
        aria-label={isFavorite ? "Remove from favorites" : "Add to favorites"}
        aria-pressed={isFavorite}
        accent={isFavorite ? "brand" : "neutral"}
      >
        <Icon name={isFavorite ? IconName.STAR_FILLED : IconName.STAR} size={16} />
      </IconButton>
    </div>
  );
}
