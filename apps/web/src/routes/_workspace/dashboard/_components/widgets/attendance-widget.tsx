import { IconCheck, IconClock, IconTask, IconUsers, MetricRow, ProgressBar, Text } from "@repo/ui";

import { EmptyList } from "@/routes/_components/lists/states/empty-list";
import { lower, withArticle } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";

import type { AttendanceOverview, AttendancePosting } from "../../_lib/load";
import { WidgetCard } from "../widget-card";

/**
 * Today's attendance: how many registers have been taken and how far the day's marking has got,
 * plus how the last week of school days was covered. A non-working day, or a day before any
 * register exists, says so plainly rather than showing zeros.
 */
export function AttendanceWidget({
  overview,
  posting,
}: {
  overview: AttendanceOverview | null;
  posting: AttendancePosting | null;
}) {
  const terms = useTerms();

  if (!overview || overview.rows.length === 0) {
    const notWorking = overview !== null && !overview.workingDay;
    return (
      <WidgetCard title="Attendance today" icon={IconTask}>
        <EmptyList
          mascot={notWorking ? "koala" : "penguin"}
          width={220}
          title={notWorking ? "Not a working day" : "No registers yet"}
          description={
            notWorking
              ? "The register is taken on working days only."
              : `Add a ${lower(terms.group.one)} and name ${withArticle(terms.lead.one)} for each ${lower(terms.section.one)}.`
          }
          actions={[{ label: "Open attendance", href: "/attendance" }]}
        />
      </WidgetCard>
    );
  }

  const students = overview.rows.reduce((sum, row) => sum + row.students, 0);
  const marked = overview.rows.reduce((sum, row) => sum + row.marked, 0);
  const complete = overview.rows.filter((row) => row.students > 0 && row.marked >= row.students);
  const remaining = overview.rows.filter((row) => row.students > 0 && row.marked < row.students);
  const percent = students > 0 ? Math.round((marked / students) * 100) : 0;

  return (
    <WidgetCard
      title="Attendance today"
      icon={IconTask}
      action={{ label: "Take register", href: "/attendance" }}
    >
      <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3"}>
        <ProgressBar
          value={percent}
          size="sm"
          shape="rounded"
          barColor="var(--t-accent-accent9)"
          backgroundColor="var(--t-background-tertiary)"
          ariaLabel="Registers marked"
        />
        <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_1"}>
          <MetricRow startIcon={<IconCheck size={14} />} value={complete.length}>
            Registers complete
          </MetricRow>
          <MetricRow startIcon={<IconClock size={14} />} value={remaining.length}>
            Still to mark
          </MetricRow>
          <MetricRow startIcon={<IconUsers size={14} />} value={`${percent}%`}>
            {`${terms.person.many} marked`}
          </MetricRow>
        </div>
        <Text size="sm" color="tertiary">
          {marked} of {students} marked across {overview.rows.length}{" "}
          {overview.rows.length === 1 ? "register" : "registers"}.
        </Text>
        {posting && posting.days > 0 ? (
          <Text size="sm" color="tertiary">
            {`${posting.percent ?? 0}% of the last ${posting.days} ${posting.days === 1 ? "working day" : "working days"} taken${posting.missingTotal > 0 ? ` · ${posting.missingTotal} still missing` : ""}.`}
          </Text>
        ) : null}
      </div>
    </WidgetCard>
  );
}
