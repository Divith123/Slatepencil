import { useMemo } from "react";
import { Link } from "@/lib/nav";
import { usePathname } from "@/lib/nav";

import {
  IconAlignLeft,
  IconButton,
  IconCalendar,
  IconChevronLeft,
  IconChevronRight,
  IconTag,
  OverflowingTextWithTooltip,
  PageContent,
  Section,
} from "@repo/ui";

import { DataGrid } from "@/routes/_components/data-grid/data-grid";
import type { GridColumn } from "@/routes/_components/data-grid/grid-types";
import { useLocalSort } from "@/routes/_components/data-grid/view/local-sort";
import { StatStrip } from "@/routes/_components/lists/controls/stat-strip";
import { StatusTag } from "../../../_workspace/attendance/_components/status-tags";
import { monthLabel, shiftMonth } from "@/lib/time/dates";
import { PortalEmpty } from "../shell/portal-empty";
import { placeOf, type AttendanceDay, type AttendanceMonth } from "../../_lib/types";

/** A marked day as a table row: the date is its own key, a child has one mark a day. */
type DayRow = AttendanceDay & { id: string };
import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import { formatShortDate } from "@/lib/time/dates";

const DAY_SORT = {
  day: (day: DayRow) => day.date,
  mark: (day: DayRow) => day.status,
};

/** One month of a child's attendance: the totals, and each day the school marked. */
export function AttendanceView({ data }: { data: AttendanceMonth }) {
  const terms = useTerms();
  const pathname = usePathname();
  const { month, today, counts, days, child } = data;
  const current = today.slice(0, 7);
  const previous = shiftMonth(month, -1);
  const next = shiftMonth(month, 1);
  const hrefOf = (target: string) =>
    target === current ? pathname : `${pathname}?month=${target}`;
  const columns = useMemo<GridColumn<DayRow>[]>(
    () => [
      {
        id: "day",
        label: "Day",
        icon: <IconCalendar />,
        width: 170,
        primary: true,
        sortKey: "day",
        render: (day) => formatShortDate(day.date, today),
      },
      {
        id: "mark",
        label: "Mark",
        icon: <IconTag />,
        width: 150,
        sortKey: "mark",
        render: (day) => <StatusTag status={day.status} />,
      },
      {
        id: "note",
        label: "Note",
        icon: <IconAlignLeft />,
        width: 320,
        tone: "tertiary",
        render: (day) => <OverflowingTextWithTooltip text={day.note ?? ""} />,
      },
    ],
    [today],
  );
  const dayRows = useMemo(() => days.map((day) => ({ ...day, id: day.date })), [days]);
  const { rows, sorting } = useLocalSort(dayRows, DAY_SORT, "");

  return (
    <>
      <StatStrip
        stats={[
          {
            label: "Attendance",
            value: counts.percent === null ? "—" : `${counts.percent}%`,
            hint: counts.marked === 0 ? "Nothing marked" : `${counts.marked} days marked`,
          },
          {
            label: "Present",
            value: String(counts.present + counts.late),
            hint: counts.late > 0 ? `${counts.late} of them late` : "None late",
          },
          { label: "Absent", value: String(counts.absent) },
          { label: "On leave", value: String(counts.leave) },
        ]}
      />
      <PageContent>
        <Section.Root>
          <Section.Header
            title={monthLabel(month)}
            description={placeOf(child, terms)}
            adornment={
              <div className={"slatepencil-d_flex slatepencil-ai_center slatepencil-gap_1"}>
                <IconButton
                  size="sm"
                  aria-label="Previous month"
                  render={<Link href={hrefOf(previous)} />}
                >
                  <IconChevronLeft />
                </IconButton>
                {month < current ? (
                  <IconButton
                    size="sm"
                    aria-label="Next month"
                    render={<Link href={hrefOf(next)} />}
                  >
                    <IconChevronRight />
                  </IconButton>
                ) : (
                  <IconButton size="sm" aria-label="Next month" disabled>
                    <IconChevronRight />
                  </IconButton>
                )}
              </div>
            }
          />
          {days.length === 0 ? (
            <PortalEmpty
              mascot="penguin"
              title={`Nothing marked in ${monthLabel(month)}`}
              description={`Attendance appears here once the ${lower(terms.institution.one)} marks it.`}
            />
          ) : (
            <DataGrid
              label={`Attendance in ${monthLabel(month)}`}
              storageKey="portal-attendance"
              columns={columns}
              rows={rows}
              rowName={(day) => formatShortDate(day.date, today)}
              total={rows.length}
              noun={rows.length === 1 ? "day" : "days"}
              {...sorting}
            />
          )}
        </Section.Root>
      </PageContent>
    </>
  );
}
