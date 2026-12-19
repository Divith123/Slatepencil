import { useMemo } from "react";

import {
  IconCalendar,
  IconCalendarX,
  IconCheck,
  IconClock,
  IconLayers,
  IconTag,
  IconX,
} from "@repo/ui";

import { DataGrid } from "@/routes/_components/data-grid/data-grid";
import type { GridColumn } from "@/routes/_components/data-grid/grid-types";
import { studentColumns } from "@/routes/_components/data-grid/columns/student-columns";
import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import type { ReportRow } from "../../_lib/types";
import { PercentTag } from "../status-tags";
import { fullName } from "@/routes/_components/data-grid/columns/person-name";

const count = (value: number) => (value > 0 ? value : "");

export function ReportTable({
  rows,
  total,
  openId,
  hasMore,
  onOpen,
  onEndReached,
  pending,
}: {
  rows: ReportRow[];
  total: number;
  openId: string | null;
  hasMore: boolean;
  onOpen: (id: string) => void;
  onEndReached: () => void;
  /** The rows are being replaced by a search or filter. */
  pending?: boolean;
}) {
  const terms = useTerms();
  const columns = useMemo<GridColumn<ReportRow>[]>(
    () => [
      ...studentColumns<ReportRow>(terms, 230),
      {
        id: "section",
        label: terms.section.one,
        icon: <IconLayers />,
        width: 100,
        render: (row) => row.sectionName ?? "",
      },
      {
        id: "present",
        label: "Present",
        icon: <IconCheck />,
        width: 100,
        render: (row) => count(row.present),
      },
      {
        id: "late",
        label: "Late",
        icon: <IconClock />,
        width: 90,
        render: (row) => count(row.late),
      },
      {
        id: "absent",
        label: "Absent",
        icon: <IconX />,
        width: 100,
        render: (row) => count(row.absent),
      },
      {
        id: "leave",
        label: "Leave",
        icon: <IconCalendarX />,
        width: 100,
        render: (row) => count(row.leave),
      },
      {
        id: "days",
        label: "Days",
        icon: <IconCalendar />,
        width: 90,
        tone: "secondary",
        render: (row) => row.marked,
      },
      {
        id: "rate",
        label: "Rate",
        icon: <IconTag />,
        width: 110,
        render: (row) => <PercentTag percent={row.percent} />,
      },
    ],
    [terms],
  );

  return (
    <DataGrid
      label="Attendance report"
      storageKey="attendance-report"
      columns={columns}
      rows={rows}
      rowName={fullName}
      openId={openId}
      onOpen={onOpen}
      total={total}
      noun={lower(terms.person.many)}
      hasMore={hasMore}
      onEndReached={onEndReached}
      pending={pending}
    />
  );
}
