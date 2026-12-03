import { useQuery } from "@tanstack/react-query";
import { formatCost } from "../components/expenses/formatCost";
import { instancesQueryOptions } from "../queries/instances";
import { ledgerQueryOptions } from "../queries/ledger";
import { getCurrentMonth, sumMonthCosts } from "./useMonthlyExpenses";

export function useSidebarSummary() {
  const { data: instances } = useQuery(instancesQueryOptions);
  const { data: entries } = useQuery(ledgerQueryOptions);

  return {
    serverCount: instances?.length ?? 0,
    monthlyExpenses: formatCost(sumMonthCosts(entries ?? [], getCurrentMonth())),
  };
}
