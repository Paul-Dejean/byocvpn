import { CloudProviderName, Region } from "../../types";
import { getRegionInfo } from "../../constants/regionInfo";
import { getCountryName } from "../../lib/countryName";
import { useFavoriteRegions } from "../../hooks/useFavoriteRegions";
import { useProviderRegions } from "../../hooks/useProviderRegions";
import { Spinner } from "../primitives/Spinner";
import { RegionRow, RegionRowData } from "./RegionRow";

interface RegionListProps {
  provider: CloudProviderName;
  searchQuery: string;
  selectedRegion: Region | null;
  onSelectRegion: (region: Region | null) => void;
}

export function RegionList({
  provider,
  searchQuery,
  selectedRegion,
  onSelectRegion,
}: RegionListProps) {
  const { regions, isLoading } = useProviderRegions(provider);
  const { favoriteRegions, isFavorite, toggleFavorite } = useFavoriteRegions(provider);

  const rows: RegionRowData[] = disambiguateDuplicateLabels(
    regions.map((region) => buildRow(provider, region)),
  ).toSorted(compareRows);

  const query = searchQuery.trim().toLowerCase();
  const visibleRows = query
    ? rows.filter(
        (row) =>
          row.countryName.toLowerCase().includes(query) ||
          row.city.toLowerCase().includes(query) ||
          row.region.name.toLowerCase().includes(query),
      )
    : rows;

  const favoriteRows = visibleRows.filter((row) => favoriteRegions.includes(row.region.name));
  const otherRows = visibleRows.filter((row) => !favoriteRegions.includes(row.region.name));

  function renderRow(row: RegionRowData) {
    const isSelected = selectedRegion?.name === row.region.name;
    return (
      <RegionRow
        key={row.region.name}
        row={row}
        isSelected={isSelected}
        isFavorite={isFavorite(row.region.name)}
        onToggleFavorite={() => void toggleFavorite(row.region.name)}
        onSelect={() => onSelectRegion(isSelected ? null : row.region)}
      />
    );
  }

  if (isLoading) {
    return (
      <div className="flex flex-1 items-center justify-center">
        <Spinner size="md" />
      </div>
    );
  }

  return (
    <div className="scroll-fade flex min-h-0 flex-1 flex-col gap-3 overflow-y-auto py-3 pr-1">
      {favoriteRows.length > 0 && (
        <RegionSection title="Favorites" count={favoriteRows.length}>
          {favoriteRows.map(renderRow)}
        </RegionSection>
      )}
      {otherRows.length > 0 && (
        <RegionSection title={favoriteRows.length > 0 ? "Others" : "All"} count={otherRows.length}>
          {otherRows.map(renderRow)}
        </RegionSection>
      )}
      {visibleRows.length === 0 && (
        <p className="py-6 text-center text-body-sm text-fg-moderate">No region matches.</p>
      )}
    </div>
  );
}

function buildRow(provider: CloudProviderName, region: Region): RegionRowData {
  const regionInfo = getRegionInfo(provider, region.name);
  return {
    region,
    countryName: getCountryName(regionInfo.countryCode) || region.country,
    city: regionInfo.city,
    countryCode: regionInfo.countryCode,
  };
}

function disambiguateDuplicateLabels(rows: RegionRowData[]): RegionRowData[] {
  const labelCounts = new Map<string, number>();
  for (const row of rows) {
    const label = buildLabelKey(row);
    labelCounts.set(label, (labelCounts.get(label) ?? 0) + 1);
  }
  return rows.map((row) =>
    (labelCounts.get(buildLabelKey(row)) ?? 0) > 1
      ? { ...row, city: `${row.city} · ${row.region.name}` }
      : row,
  );
}

function buildLabelKey(row: RegionRowData): string {
  return `${row.countryName}|${row.city}`;
}

function compareRows(first: RegionRowData, second: RegionRowData): number {
  return (
    first.countryName.localeCompare(second.countryName) || first.city.localeCompare(second.city)
  );
}

interface RegionSectionProps {
  title: string;
  count: number;
  children: React.ReactNode;
}

function RegionSection({ title, count, children }: RegionSectionProps) {
  return (
    <section className="flex flex-col gap-1">
      <h3 className="px-3 py-1 text-caption font-medium text-fg-moderate">
        {title} [{count}]
      </h3>
      {children}
    </section>
  );
}
