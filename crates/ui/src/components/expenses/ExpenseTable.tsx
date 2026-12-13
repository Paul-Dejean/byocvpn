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
  { id: "expand", label: "", width: "44px" },
  { id: "server", label: "Server", width: "auto" },
  { id: "status", label: "Status", width: "142px" },
  { id: "cloud", label: "Cloud", width: "142px" },
  { id: "deployed", label: "Deployed", width: "142px" },
  { id: "uptime", label: "Uptime", width: "142px" },
  { id: "cost", label: "Cost", width: "96px", isNumeric: true },
];

export function ExpenseTable({ entries, total }: ExpenseTableProps) {
  return (
    <div className="rounded-2xl bg-bg-light px-1 pb-1">
      <table className="w-full table-fixed border-separate border-spacing-0">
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
                className={`font-medium whitespace-nowrap ${column.isNumeric ? "px-4 text-right" : "px-4 text-left first:px-0 nth-2:pl-0"}`}
              >
                {column.label}
              </th>
            ))}
          </tr>
        </thead>
        <tbody className="[&>tr:first-child>td:first-child]:rounded-tl-xl [&>tr:first-child>td:last-child]:rounded-tr-xl [&>tr>td]:border-b [&>tr>td]:border-bd-moderate">
          {entries.map((entry) => (
            <ExpenseRow key={entry.instanceId} entry={entry} />
          ))}
        </tbody>
        <tfoot>
          <tr className="h-11.5 text-body-sm [&>td]:bg-bg-strong">
            <td className="rounded-bl-xl" />
            <td colSpan={EXPENSE_COLUMN_COUNT - 2} className="font-medium text-fg-lighter">
              Total
            </td>
            <td className="rounded-br-xl px-4 text-right text-fg-lighter text-numeric">
              {formatCost(total)}
            </td>
          </tr>
        </tfoot>
      </table>
    </div>
  );
}
