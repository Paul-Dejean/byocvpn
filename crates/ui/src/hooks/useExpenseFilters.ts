import { useState } from "react";
import { getRegionInfo } from "../constants/regionInfo";
import { PROVIDER_METADATA } from "../constants/providers";
import { LedgerEntryWithCost } from "../types/ledger";

export enum ExpenseStatus {
  Running = "RUNNING",
  Stopped = "STOPPED",
}

export interface ExpenseFilterSelection {
  statuses: ExpenseStatus[];
  locations: string[];
  clouds: string[];
}

export interface ExpenseFilterOptions {
  locations: string[];
  clouds: string[];
}

export const EMPTY_FILTER_SELECTION: ExpenseFilterSelection = {
  statuses: [],
  locations: [],
  clouds: [],
};

export function useExpenseFilters(entries: LedgerEntryWithCost[]) {
  const [selection, setSelection] = useState<ExpenseFilterSelection>(EMPTY_FILTER_SELECTION);

  const options: ExpenseFilterOptions = {
    locations: uniqueSorted(entries.map(describeLocation)),
    clouds: uniqueSorted(entries.map(describeCloud)),
  };
  const filteredEntries = entries.filter((entry) => matchesSelection(entry, selection));
  const isActive = countSelected(selection) > 0;

  return {
    selection,
    options,
    filteredEntries,
    isActive,
    onApply: setSelection,
    onReset: () => setSelection(EMPTY_FILTER_SELECTION),
  };
}

export function describeLocation(entry: LedgerEntryWithCost): string {
  return getRegionInfo(entry.provider, entry.region).city || entry.region;
}

export function describeCloud(entry: LedgerEntryWithCost): string {
  return PROVIDER_METADATA[entry.provider].shortLabel;
}

export function describeStatus(entry: LedgerEntryWithCost): ExpenseStatus {
  return entry.terminatedAt === null ? ExpenseStatus.Running : ExpenseStatus.Stopped;
}

function matchesSelection(entry: LedgerEntryWithCost, selection: ExpenseFilterSelection): boolean {
  const matchesStatus =
    selection.statuses.length === 0 || selection.statuses.includes(describeStatus(entry));
  const matchesLocation =
    selection.locations.length === 0 || selection.locations.includes(describeLocation(entry));
  const matchesCloud =
    selection.clouds.length === 0 || selection.clouds.includes(describeCloud(entry));
  return matchesStatus && matchesLocation && matchesCloud;
}

function countSelected(selection: ExpenseFilterSelection): number {
  return selection.statuses.length + selection.locations.length + selection.clouds.length;
}

function uniqueSorted(values: string[]): string[] {
  return Array.from(new Set(values)).toSorted();
}
