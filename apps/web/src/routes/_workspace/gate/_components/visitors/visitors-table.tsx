import { useMemo } from "react";

import { IconBriefcase, IconClock, IconIdCard, IconTag, IconUser, Tag, Text } from "@repo/ui";

import type { VisitDto } from "@/lib/domain/gate";

import { DataGrid } from "@/routes/_components/data-grid/data-grid";
import type { GridColumn } from "@/routes/_components/data-grid/grid-types";
import { useFormatDate } from "@/lib/time/date-format-context";
import { clockOf } from "@/lib/time/stamps";

/** The visitors as a table: who, whom they are seeing, the badge, and since when. */
export function VisitorsTable({
  visits,
  total,
  pending,
  openId,
  onOpen,
}: {
  visits: VisitDto[];
  total: number;
  pending: boolean;
  openId: string | null;
  onOpen: (id: string) => void;
}) {
  const formatDate = useFormatDate();
  const columns = useMemo<GridColumn<VisitDto>[]>(
    () => [
      {
        id: "visitor",
        label: "Visitor",
        icon: <IconUser />,
        width: 200,
        primary: true,
        render: (visit) => <Text weight="medium">{visit.visitorName}</Text>,
      },
      {
        id: "host",
        label: "Seeing",
        icon: <IconBriefcase />,
        width: 160,
        render: (visit) => <Text>{visit.hostName || "—"}</Text>,
      },
      {
        id: "purpose",
        label: "For",
        icon: <IconIdCard />,
        width: 200,
        tone: "secondary",
        render: (visit) => <Text color="secondary">{visit.purpose || "—"}</Text>,
      },
      {
        id: "badge",
        label: "Badge",
        icon: <IconTag />,
        width: 90,
        render: (visit) => <Text>{visit.badgeNo || "—"}</Text>,
      },
      {
        id: "in",
        label: "In",
        icon: <IconClock />,
        width: 150,
        render: (visit) => (
          <Text>
            {visit.overstayed
              ? `${formatDate(visit.arrivedAt.slice(0, 10))}, ${clockOf(visit.arrivedAt)}`
              : clockOf(visit.arrivedAt)}
          </Text>
        ),
      },
      {
        id: "state",
        label: "Now",
        icon: <IconClock />,
        width: 130,
        render: (visit) =>
          visit.leftAt ? (
            <Text color="secondary">{`Out at ${clockOf(visit.leftAt)}`}</Text>
          ) : visit.overstayed ? (
            <Tag color="orange" weight="medium">
              From earlier
            </Tag>
          ) : (
            <Tag color="green" weight="medium">
              Inside
            </Tag>
          ),
      },
    ],
    [formatDate],
  );

  return (
    <DataGrid
      label="Visitors"
      storageKey="gate-visitors"
      columns={columns}
      rows={visits}
      rowName={(visit) => visit.visitorName}
      openId={openId}
      onOpen={onOpen}
      pending={pending}
      total={total}
      noun={total === 1 ? "visitor" : "visitors"}
    />
  );
}
