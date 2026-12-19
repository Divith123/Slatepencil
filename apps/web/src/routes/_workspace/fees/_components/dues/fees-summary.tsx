import { StatStrip } from "@/routes/_components/lists/controls/stat-strip";
import { counted } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import { formatMoney } from "@/lib/domain/money";
import type { FeeSummary } from "../../_lib/types";

/** What the institution has billed, received and is still owed, at a glance. */
export function FeesSummary({ summary }: { summary: FeeSummary }) {
  const terms = useTerms();
  const { currency } = summary;
  const owing = `${counted(summary.studentsOwing, terms.person)} ${summary.studentsOwing === 1 ? "owes" : "owe"}`;
  const today =
    summary.collectedToday > 0
      ? `${formatMoney(summary.collectedToday, currency)} today`
      : "None today";

  return (
    <StatStrip
      stats={[
        { label: "Billed", value: formatMoney(summary.charged, currency) },
        { label: "Collected", value: formatMoney(summary.collected, currency), hint: today },
        { label: "Due", value: formatMoney(summary.due, currency), hint: owing },
        {
          label: "Overdue",
          value: formatMoney(summary.overdue, currency),
          hint: summary.overdue > 0 ? "Past its due date" : "Nothing late",
        },
      ]}
    />
  );
}
