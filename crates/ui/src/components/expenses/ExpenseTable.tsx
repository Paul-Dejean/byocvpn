import { LedgerEntryWithCost } from "../../types/ledger";
import { EXPENSE_COLUMN_COUNT, ExpenseRow } from "./ExpenseRow";
import { formatCost } from "./formatCost";

interface ExpenseTableProps {
  entries: LedgerEntryWithCost[];
  total: number;
}

interface ExpenseColumn {
  id: string;
  label: string;
  width: string;
  isNumeric?: boolean;
}

const COLUMNS: ExpenseColumn[] = [
  { id: "expand", label: "", width: "40px" },
  { id: "server", label: "Server", width: "auto" },
  { id: "status", label: "Status", width: "120px" },
  { id: "cloud", label: "Cloud", width: "120px" },
  { id: "deployed", label: "Deployed", width: "140px" },
  { id: "uptime", label: "Uptime", width: "100px" },
  { id: "cost", label: "Cost", width: "110px", isNumeric: true },
];

export function ExpenseTable({ entries, total }: ExpenseTableProps) {
  return (
    <div className="overflow-hidden rounded-lg bg-bg-light">
      <table className="w-full table-fixed border-collapse">
        <colgroup>
          {COLUMNS.map((column) => (
            <col key={column.id} style={{ width: column.width }} />
          ))}
        </colgroup>
        <thead className="sticky top-0 z-10 bg-bg-light">
          <tr className="h-9 text-caption font-medium text-fg-medium">
            {COLUMNS.map((column) => (
              <th
                key={column.id}
                scope="col"
                className={`font-medium whitespace-nowrap ${column.isNumeric ? "pr-4 text-right" : "pr-3 text-left"}`}
              >
                {column.label}
              </th>
            ))}
          </tr>
        </thead>
        <tbody>
          {entries.map((entry) => (
            <ExpenseRow key={entry.instanceId} entry={entry} />
          ))}
        </tbody>
        <tfoot>
          <tr className="h-[46px] border-t border-bd-medium bg-bg-moderate text-body-sm">
            <td />
            <td colSpan={EXPENSE_COLUMN_COUNT - 2} className="text-fg-lighter">
              Total
            </td>
            <td className="pr-4 text-right font-medium text-fg-lighter text-numeric">
              {formatCost(total)}
            </td>
          </tr>
        </tfoot>
      </table>
    </div>
  );
}
