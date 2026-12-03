import { ReceiptText, RefreshCw } from "lucide-react";
import { ExpenseFilters } from "../components/expenses/ExpenseFilters";
import { ExpenseSummary } from "../components/expenses/ExpenseSummary";
import { ExpenseTable } from "../components/expenses/ExpenseTable";
import { InstanceCostCard } from "../components/expenses/InstanceCostCard";
import { Banner } from "../components/primitives/Banner";
import { Button } from "../components/primitives/Button";
import { EmptyState } from "../components/primitives/EmptyState";
import { IconButton } from "../components/primitives/IconButton";
import { MonthNav } from "../components/primitives/MonthNav";
import { SectionLabel } from "../components/primitives/SectionLabel";
import { Spinner } from "../components/primitives/Spinner";
import { useExpenseFilters } from "../hooks/useExpenseFilters";
import { useIsMobileLayout } from "../hooks/useIsMobileLayout";
import { useMonthlyExpenses } from "../hooks/useMonthlyExpenses";
import { formatMonthLabel } from "../lib/time";

export function ExpensesPage() {
  const {
    calendarMonth,
    previousMonth,
    nextMonth,
    onSelectMonth,
    monthEntries,
    monthTotal,
    runningSummary,
    isLoading,
    isFetching,
    error,
    refetch,
  } = useMonthlyExpenses();
  const filters = useExpenseFilters(monthEntries);
  const isMobileLayout = useIsMobileLayout();

  const visibleEntries = filters.filteredEntries;
  const visibleTotal = visibleEntries.reduce(
    (sum, entry) => (entry.isPricingUnknown ? sum : sum + entry.estimatedCost),
    0,
  );
  const usageCount = filters.isActive
    ? `${visibleEntries.length} of ${monthEntries.length}`
    : monthEntries.length;

  return (
    <div className="flex h-full flex-col gap-4 rounded-xl bg-bg-moderate p-6">
      <header className="flex shrink-0 items-start justify-between gap-4">
        <div className="flex flex-col gap-1">
          <h1 className="text-body font-medium text-fg-lighter">Expenses</h1>
          <p className="text-caption text-fg-moderate">
            Estimated cost of every server you deployed, by month.
          </p>
        </div>
        <div className="flex items-center gap-2">
          <MonthNav
            label={formatMonthLabel(calendarMonth.year, calendarMonth.month)}
            canGoPrevious={previousMonth !== null}
            canGoNext={nextMonth !== null}
            onPrevious={() => previousMonth && onSelectMonth(previousMonth)}
            onNext={() => nextMonth && onSelectMonth(nextMonth)}
          />
          <IconButton
            variant="outline"
            size="lg"
            onClick={refetch}
            disabled={isFetching}
            aria-label="Refresh expenses"
          >
            <RefreshCw size={16} className={isFetching ? "animate-spin" : ""} />
          </IconButton>
        </div>
      </header>

      {error ? (
        <div className="flex flex-col items-start gap-3">
          <Banner variant="danger">Failed to load expenses: {error}</Banner>
          <Button variant="secondary" size="md" onClick={refetch}>
            Retry
          </Button>
        </div>
      ) : isLoading ? (
        <div className="flex flex-1 items-center justify-center">
          <Spinner size="md" />
        </div>
      ) : (
        <div className="flex min-h-0 flex-1 flex-col gap-4 overflow-y-auto">
          <ExpenseSummary
            calendarMonth={calendarMonth}
            serverCount={monthEntries.length}
            monthTotal={monthTotal}
            runningSummary={runningSummary}
          />
          {monthEntries.length === 0 ? (
            <div className="flex flex-1 items-center justify-center">
              <EmptyState
                icon={<ReceiptText size={24} />}
                title="No expenses this month"
                description="Costs show up here as soon as you deploy a server. Billing goes straight to your cloud account."
              />
            </div>
          ) : (
            <section className="flex flex-col gap-2">
              <SectionLabel
                count={usageCount}
                action={
                  <ExpenseFilters
                    selection={filters.selection}
                    options={filters.options}
                    isActive={filters.isActive}
                    onApply={filters.onApply}
                  />
                }
              >
                Server usage
              </SectionLabel>
              {visibleEntries.length === 0 ? (
                <p className="py-6 text-center text-body-sm text-fg-moderate">
                  No server matches these filters.
                </p>
              ) : isMobileLayout ? (
                <div className="overflow-hidden rounded-lg bg-bg-light">
                  {visibleEntries.map((entry) => (
                    <InstanceCostCard key={entry.instanceId} entry={entry} />
                  ))}
                </div>
              ) : (
                <ExpenseTable entries={visibleEntries} total={visibleTotal} />
              )}
            </section>
          )}
        </div>
      )}
    </div>
  );
}
