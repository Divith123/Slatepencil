import { useMemo } from "react";

import { IconClock, IconSchedule, IconTag, Tag } from "@repo/ui";

import { DataGrid } from "@/routes/_components/data-grid/data-grid";
import { namedColumn } from "@/routes/_components/data-grid/columns/student-columns";
import type { GridColumn } from "@/routes/_components/data-grid/grid-types";
import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import type { Period } from "../../_lib/types";

/** The day laid out in time order: each period or break, when it starts and ends, and how many lessons fill it. */
export function PeriodsTable({
  periods,
  openId,
  onOpen,
  onAdd,
}: {
  periods: Period[];
  openId: string | null;
  onOpen: (id: string) => void;
  onAdd?: () => void;
}) {
  const terms = useTerms();
  const columns = useMemo<GridColumn<Period>[]>(
    () => [
      namedColumn<Period>(240),
      {
        id: "starts",
        label: "Starts",
        icon: <IconClock />,
        width: 110,
        tone: "secondary",
        render: (item) => item.startTime,
      },
      {
        id: "ends",
        label: "Ends",
        icon: <IconClock />,
        width: 110,
        tone: "secondary",
        render: (item) => item.endTime,
      },
      {
        id: "type",
        label: "Type",
        icon: <IconTag />,
        width: 120,
        render: (item) => (
          <Tag color={item.isBreak ? "gray" : "pink"} weight="medium">
            {item.isBreak ? "Break" : terms.period.one}
          </Tag>
        ),
      },
      {
        id: "lessons",
        label: "Lessons",
        icon: <IconSchedule />,
        width: 120,
        tone: "secondary",
        render: (item) => (item.lessons > 0 ? item.lessons : ""),
      },
    ],
    [terms],
  );

  return (
    <DataGrid
      label={terms.period.many}
      storageKey="timetable-periods"
      columns={columns}
      rows={periods}
      rowName={(item) => item.name}
      openId={openId}
      onOpen={onOpen}
      total={periods.length}
      noun={lower(terms.period.many)}
      onAdd={onAdd}
    />
  );
}
