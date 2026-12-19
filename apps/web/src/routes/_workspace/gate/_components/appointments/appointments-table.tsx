import { useMemo } from "react";

import {
  IconBriefcase,
  IconClock,
  IconSquareRoundedCheck,
  IconTag,
  IconUser,
  Tag,
  Text,
} from "@repo/ui";

import type { AppointmentDto, AppointmentStatus } from "@/lib/domain/gate";

import { DataGrid } from "@/routes/_components/data-grid/data-grid";
import type { GridColumn } from "@/routes/_components/data-grid/grid-types";
import { clockOf } from "@/lib/time/stamps";

const LOOK: Record<AppointmentStatus, { color: "amber" | "green" | "gray"; label: string }> = {
  expected: { color: "amber", label: "Expected" },
  used: { color: "green", label: "Came in" },
  cancelled: { color: "gray", label: "Called off" },
};

export const appointmentStatusLabel = (status: AppointmentStatus): string => LOOK[status].label;

const when = (appointment: AppointmentDto): string => {
  if (appointment.expectedFrom && appointment.expectedUntil) {
    return `${appointment.expectedFrom} to ${appointment.expectedUntil}`;
  }
  if (appointment.expectedFrom) return `from ${appointment.expectedFrom}`;
  if (appointment.expectedUntil) return `until ${appointment.expectedUntil}`;
  return "Any time";
};

/** The visits planned for a day: who, whom they see, when, and whether they have come. */
export function AppointmentsTable({
  appointments,
  openId,
  onOpen,
}: {
  appointments: AppointmentDto[];
  openId: string | null;
  onOpen: (id: string) => void;
}) {
  const columns = useMemo<GridColumn<AppointmentDto>[]>(
    () => [
      {
        id: "visitor",
        label: "Visitor",
        icon: <IconUser />,
        width: 200,
        primary: true,
        render: (one) => <Text weight="medium">{one.visitorName}</Text>,
      },
      {
        id: "host",
        label: "Seeing",
        icon: <IconBriefcase />,
        width: 160,
        render: (one) => <Text>{one.hostName || "—"}</Text>,
      },
      {
        id: "when",
        label: "Expected",
        icon: <IconClock />,
        width: 140,
        render: (one) => <Text>{when(one)}</Text>,
      },
      {
        id: "pass",
        label: "Pass ends",
        icon: <IconTag />,
        width: 100,
        render: (one) => <Text>{one.passTail}</Text>,
      },
      {
        id: "status",
        label: "Status",
        icon: <IconSquareRoundedCheck />,
        width: 130,
        render: (one) => (
          <Tag color={LOOK[one.status].color} weight="medium">
            {one.status === "used" && one.usedAt
              ? `Came in at ${clockOf(one.usedAt)}`
              : LOOK[one.status].label}
          </Tag>
        ),
      },
    ],
    [],
  );

  return (
    <DataGrid
      label="Planned visits"
      storageKey="gate-appointments"
      columns={columns}
      rows={appointments}
      rowName={(one) => one.visitorName}
      openId={openId}
      onOpen={onOpen}
      total={appointments.length}
      noun={appointments.length === 1 ? "visit" : "visits"}
    />
  );
}
