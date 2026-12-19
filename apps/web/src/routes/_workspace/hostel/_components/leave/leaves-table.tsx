import { useMemo } from "react";

import {
  IconCalendar,
  IconMoon,
  IconSquareRoundedCheck,
  IconUser,
  IconAlignLeft,
  Text,
} from "@repo/ui";

import type { LeaveDto } from "@/lib/domain/hostel";

import { DataGrid } from "@/routes/_components/data-grid/data-grid";
import type { GridColumn } from "@/routes/_components/data-grid/grid-types";
import { useTerms } from "@/lib/institution/terms-context";
import { shortDay } from "../../_lib/places";
import { LeaveStatusTag } from "./leave-status-tag";

/** The leaves as a table: the ones waiting for a decision first. */
export function LeavesTable({
  leaves,
  total,
  pending,
  openId,
  onOpen,
}: {
  leaves: LeaveDto[];
  total: number;
  pending: boolean;
  openId: string | null;
  onOpen: (id: string) => void;
}) {
  const terms = useTerms();
  const columns = useMemo<GridColumn<LeaveDto>[]>(
    () => [
      {
        id: "resident",
        label: terms.person.one,
        icon: <IconUser />,
        width: 220,
        primary: true,
        render: (leave) => <Text weight="medium">{leave.studentName}</Text>,
      },
      {
        id: "leaves",
        label: "Leaves on",
        icon: <IconCalendar />,
        width: 130,
        render: (leave) => <Text>{shortDay(leave.leavesOn)}</Text>,
      },
      {
        id: "returns",
        label: "Back on",
        icon: <IconCalendar />,
        width: 130,
        render: (leave) => <Text>{shortDay(leave.returnsOn)}</Text>,
      },
      {
        id: "nights",
        label: "Nights",
        icon: <IconMoon />,
        width: 80,
        render: (leave) => <Text>{leave.nights}</Text>,
      },
      {
        id: "status",
        label: "Status",
        icon: <IconSquareRoundedCheck />,
        width: 130,
        render: (leave) => <LeaveStatusTag status={leave.status} />,
      },
      {
        id: "reason",
        label: "Reason",
        icon: <IconAlignLeft />,
        width: 240,
        tone: "secondary",
        render: (leave) => <Text color="secondary">{leave.reason || "—"}</Text>,
      },
    ],
    [terms],
  );

  return (
    <DataGrid
      label="Leaves"
      storageKey="hostel-leaves"
      columns={columns}
      rows={leaves}
      rowName={(leave) => `${leave.studentName}, ${shortDay(leave.leavesOn)}`}
      openId={openId}
      onOpen={onOpen}
      pending={pending}
      total={total}
      noun={total === 1 ? "leave" : "leaves"}
    />
  );
}
