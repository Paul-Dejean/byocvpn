import { useState } from "react";
import { CalendarMonth } from "../types";
import { LedgerEntryWithCost } from "../types/ledger";
import { useLedger } from "./useLedger";

export interface RunningSummary {
  cost: number;
  count: number;
  singleEntry: LedgerEntryWithCost | null;
}

export function useMonthlyExpenses() {
  const { entries, isLoading, isFetching, error, refetch } = useLedger();
  const [calendarMonth, setCalendarMonth] = useState<CalendarMonth>(getCurrentMonth);

  const availableMonths = listAvailableMonths(entries);
  const calendarMonthIndex = availableMonths.findIndex((month) =>
    isSameMonth(month, calendarMonth),
  );
  const previousMonth = availableMonths[calendarMonthIndex + 1] ?? null;
  const nextMonth =
    calendarMonthIndex > 0 ? (availableMonths[calendarMonthIndex - 1] ?? null) : null;

  const monthEntries = sortEntries(
    entries.filter((entry) => isSameMonth(parseEntryMonth(entry), calendarMonth)),
  );
  const monthTotal = sumKnownCosts(monthEntries);
  const runningEntries = sortEntries(entries.filter((entry) => entry.terminatedAt === null));
  const runningSummary: RunningSummary = {
    cost: sumKnownCosts(runningEntries),
    count: runningEntries.length,
    singleEntry: runningEntries.length === 1 ? (runningEntries[0] ?? null) : null,
  };

  return {
    calendarMonth,
    previousMonth,
    nextMonth,
    onSelectMonth: setCalendarMonth,
    monthEntries,
    monthTotal,
    runningSummary,
    isLoading,
    isFetching,
    error,
    refetch,
  };
}

export function getCurrentMonth(): CalendarMonth {
  const now = new Date();
  return { year: now.getFullYear(), month: now.getMonth() + 1 };
}

function listAvailableMonths(entries: LedgerEntryWithCost[]): CalendarMonth[] {
  const monthKeys = new Set<string>([formatMonthKey(getCurrentMonth())]);
  entries.forEach((entry) => monthKeys.add(formatMonthKey(parseEntryMonth(entry))));
  return Array.from(monthKeys).toSorted().toReversed().map(parseMonthKey);
}

function parseEntryMonth(entry: LedgerEntryWithCost): CalendarMonth {
  const launchedAt = new Date(entry.launchedAt);
  return { year: launchedAt.getFullYear(), month: launchedAt.getMonth() + 1 };
}

function formatMonthKey(month: CalendarMonth): string {
  return `${month.year}-${String(month.month).padStart(2, "0")}`;
}

function parseMonthKey(key: string): CalendarMonth {
  const [yearText, monthText] = key.split("-");
  return { year: Number(yearText), month: Number(monthText) };
}

function isSameMonth(first: CalendarMonth, second: CalendarMonth): boolean {
  return first.year === second.year && first.month === second.month;
}

function sortEntries(entries: LedgerEntryWithCost[]): LedgerEntryWithCost[] {
  return entries.toSorted((first, second) => {
    if (first.terminatedAt === null && second.terminatedAt !== null) return -1;
    if (first.terminatedAt !== null && second.terminatedAt === null) return 1;
    return new Date(second.launchedAt).getTime() - new Date(first.launchedAt).getTime();
  });
}

export function sumMonthCosts(entries: LedgerEntryWithCost[], month: CalendarMonth): number {
  return sumKnownCosts(entries.filter((entry) => isSameMonth(parseEntryMonth(entry), month)));
}

function sumKnownCosts(entries: LedgerEntryWithCost[]): number {
  return entries.reduce(
    (sum, entry) => (entry.isPricingUnknown ? sum : sum + entry.estimatedCost),
    0,
  );
}
