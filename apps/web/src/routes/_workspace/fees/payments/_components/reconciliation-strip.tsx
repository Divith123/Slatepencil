import { StatStrip } from "@/routes/_components/lists/controls/stat-strip";
import { formatMoney } from "@/lib/domain/money";
import type { ReconciliationSummary } from "../../_lib/types";

const receipts = (count: number): string =>
  `${count.toLocaleString("en-US")} ${count === 1 ? "receipt" : "receipts"}`;

/** The money nobody has matched to the bank yet, and what is waiting on someone. */
export function ReconciliationStrip({
  summary,
  currency,
}: {
  summary: ReconciliationSummary;
  currency: string;
}) {
  const { unreconciled, week, pendingRefunds } = summary;
  const older = {
    count: unreconciled.count - week.count,
    amount: unreconciled.amount - week.amount,
  };

  return (
    <StatStrip
      stats={[
        {
          label: "Unmatched",
          value: formatMoney(unreconciled.amount, currency),
          hint: receipts(unreconciled.count),
        },
        {
          label: "This week",
          value: formatMoney(week.amount, currency),
          hint: receipts(week.count),
        },
        {
          label: "Before this week",
          value: formatMoney(older.amount, currency),
          hint: receipts(older.count),
        },
        {
          label: "Refunds waiting",
          value: formatMoney(pendingRefunds.amount, currency),
          hint: `${pendingRefunds.count.toLocaleString("en-US")} to answer`,
        },
      ]}
    />
  );
}
