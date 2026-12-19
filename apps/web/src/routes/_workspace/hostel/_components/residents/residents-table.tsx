import { useMemo } from "react";

import { IconBed, IconBuildings, IconCalendar, IconDoor, IconTag, IconUser, Text } from "@repo/ui";

import type { StayDto } from "@/lib/domain/hostel";

import { DataGrid } from "@/routes/_components/data-grid/data-grid";
import type { GridColumn } from "@/routes/_components/data-grid/grid-types";
import { useTerms } from "@/lib/institution/terms-context";
import { shortDay } from "../../_lib/places";

/** Who sleeps where, one row per resident. */
export function ResidentsTable({
  stays,
  total,
  pending,
  openId,
  onOpen,
}: {
  stays: StayDto[];
  total: number;
  pending: boolean;
  openId: string | null;
  onOpen: (id: string) => void;
}) {
  const terms = useTerms();
  const columns = useMemo<GridColumn<StayDto>[]>(
    () => [
      {
        id: "resident",
        label: terms.person.one,
        icon: <IconUser />,
        width: 220,
        primary: true,
        render: (stay) => <Text weight="medium">{stay.studentName}</Text>,
      },
      {
        id: "admission",
        label: "Number",
        icon: <IconTag />,
        width: 110,
        tone: "secondary",
        render: (stay) => <Text color="secondary">{stay.admissionNumber || "—"}</Text>,
      },
      {
        id: "class",
        label: terms.group.one,
        icon: <IconUser />,
        width: 130,
        tone: "secondary",
        render: (stay) => <Text color="secondary">{stay.className || "—"}</Text>,
      },
      {
        id: "building",
        label: "Building",
        icon: <IconBuildings />,
        width: 150,
        render: (stay) => <Text>{stay.buildingName}</Text>,
      },
      {
        id: "room",
        label: "Room",
        icon: <IconDoor />,
        width: 90,
        render: (stay) => <Text>{stay.roomLabel}</Text>,
      },
      {
        id: "bed",
        label: "Bed",
        icon: <IconBed />,
        width: 80,
        render: (stay) => <Text>{stay.bedLabel}</Text>,
      },
      {
        id: "since",
        label: "Since",
        icon: <IconCalendar />,
        width: 130,
        tone: "secondary",
        render: (stay) => <Text color="secondary">{shortDay(stay.startedOn)}</Text>,
      },
    ],
    [terms],
  );

  return (
    <DataGrid
      label="Residents"
      storageKey="hostel-residents"
      columns={columns}
      rows={stays}
      rowName={(stay) => stay.studentName}
      openId={openId}
      onOpen={onOpen}
      pending={pending}
      total={total}
      noun={total === 1 ? "resident" : "residents"}
    />
  );
}
