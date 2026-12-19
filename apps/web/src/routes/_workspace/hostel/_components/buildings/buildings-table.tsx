import { useMemo } from "react";

import {
  IconBed,
  IconBuildings,
  IconDoor,
  IconSquareRoundedCheck,
  IconTag,
  IconUser,
  Tag,
  Text,
} from "@repo/ui";

import type { BuildingDto } from "@/lib/domain/hostel";

import { DataGrid } from "@/routes/_components/data-grid/data-grid";
import type { GridColumn } from "@/routes/_components/data-grid/grid-types";

/** The buildings as a table: one row each, with its warden, rooms and how many beds are in use. */
export function BuildingsTable({
  buildings,
  openId,
  onOpen,
}: {
  buildings: BuildingDto[];
  openId: string | null;
  onOpen: (id: string) => void;
}) {
  const columns = useMemo<GridColumn<BuildingDto>[]>(
    () => [
      {
        id: "code",
        label: "Code",
        icon: <IconTag />,
        width: 90,
        primary: true,
        render: (building) => <Text weight="medium">{building.code}</Text>,
      },
      {
        id: "name",
        label: "Building",
        icon: <IconBuildings />,
        width: 200,
        render: (building) => <Text>{building.name}</Text>,
      },
      {
        id: "warden",
        label: "Warden",
        icon: <IconUser />,
        width: 180,
        tone: "secondary",
        render: (building) => <Text color="secondary">{building.wardenName || "—"}</Text>,
      },
      {
        id: "rooms",
        label: "Rooms",
        icon: <IconDoor />,
        width: 90,
        render: (building) => <Text>{building.rooms.length}</Text>,
      },
      {
        id: "beds",
        label: "Beds in use",
        icon: <IconBed />,
        width: 130,
        render: (building) => (
          <Text>
            {building.capacity === 0 ? "—" : `${building.occupied} of ${building.capacity}`}
          </Text>
        ),
      },
      {
        id: "active",
        label: "Status",
        icon: <IconSquareRoundedCheck />,
        width: 120,
        render: (building) => (
          <Tag color={building.active ? "green" : "gray"} weight="medium">
            {building.active ? "In use" : "Switched off"}
          </Tag>
        ),
      },
    ],
    [],
  );

  return (
    <DataGrid
      label="Buildings"
      storageKey="hostel-buildings"
      columns={columns}
      rows={buildings}
      rowName={(building) => `${building.code} — ${building.name}`}
      openId={openId}
      onOpen={onOpen}
      total={buildings.length}
      noun={buildings.length === 1 ? "building" : "buildings"}
    />
  );
}
