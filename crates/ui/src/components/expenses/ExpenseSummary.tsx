import { RunningSummary } from "../../hooks/useMonthlyExpenses";
import { describeLocation } from "../../hooks/useExpenseFilters";
import { formatMonthRange } from "../../lib/time";
import { CalendarMonth } from "../../types";
import { StatCard } from "../primitives/StatCard";
import { formatCost, formatRate } from "./formatCost";

interface ExpenseSummaryProps {
  calendarMonth: CalendarMonth;
  serverCount: number;
  monthTotal: number;
  runningSummary: RunningSummary;
}

export function ExpenseSummary({
  calendarMonth,
  serverCount,
  monthTotal,
  runningSummary,
}: ExpenseSummaryProps) {
  return (
    <div className="grid grid-cols-2 gap-3">
      <StatCard
        label="This month"
        value={formatCost(monthTotal)}
        caption={`${serverCount} ${serverCount === 1 ? "server" : "servers"} · ${formatMonthRange(calendarMonth.year, calendarMonth.month)}`}
      />
      <StatCard
        label="Running now"
        value={formatCost(runningSummary.cost)}
        caption={describeRunning(runningSummary)}
      />
    </div>
  );
}

function describeRunning(summary: RunningSummary): string {
  if (summary.count === 0) return "No server running";
  if (summary.singleEntry) {
    const entry = summary.singleEntry;
    const hourlyRate = (entry.pricing?.hourlyRate ?? 0) + (entry.pricing?.ipHourlyRate ?? 0);
    return `${describeLocation(entry)} · ${formatRate(hourlyRate)}/hr`;
  }
  return `${summary.count} servers running`;
}
