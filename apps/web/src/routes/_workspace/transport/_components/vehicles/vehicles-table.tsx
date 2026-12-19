import { useMemo } from "react";

import {
  IconBus,
  IconPhone,
  IconSquareRoundedCheck,
  IconTag,
  IconUser,
  IconUsers,
  Tag,
  Text,
} from "@repo/ui";

import { DataGrid } from "@/routes/_components/data-grid/data-grid";
import type { GridColumn } from "@/routes/_components/data-grid/grid-types";
import type { Vehicle } from "../../_lib/types";

/** The fleet as a table: one row per vehicle, with its driver and how many seats it has. */
export function VehiclesTable({
  vehicles,
  openId,
  onOpen,
}: {
  vehicles: Vehicle[];
  openId: string | null;
  onOpen: (id: string) => void;
}) {
  const columns = useMemo<GridColumn<Vehicle>[]>(
    () => [
      {
        id: "name",
        label: "Vehicle",
        icon: <IconBus />,
        width: 160,
        primary: true,
        render: (vehicle) => <Text weight="medium">{vehicle.name}</Text>,
      },
      {
        id: "plate",
        label: "Registration",
        icon: <IconTag />,
        width: 150,
        tone: "secondary",
        render: (vehicle) => <Text color="secondary">{vehicle.registrationNumber}</Text>,
      },
      {
        id: "driver",
        label: "Driver",
        icon: <IconUser />,
        width: 170,
        tone: "secondary",
        render: (vehicle) => <Text color="secondary">{vehicle.driverName || "—"}</Text>,
      },
      {
        id: "phone",
        label: "Phone",
        icon: <IconPhone />,
        width: 150,
        tone: "secondary",
        render: (vehicle) => <Text color="secondary">{vehicle.driverPhone || "—"}</Text>,
      },
      {
        id: "attendant",
        label: "Attendant",
        icon: <IconUser />,
        width: 170,
        tone: "secondary",
        render: (vehicle) =>
          vehicle.attendantName ? (
            <Text color="secondary">{vehicle.attendantName}</Text>
          ) : vehicle.attendantRequired ? (
            <Tag color="orange" weight="medium">
              None named
            </Tag>
          ) : (
            <Text color="secondary">—</Text>
          ),
      },
      {
        id: "capacity",
        label: "Seats",
        icon: <IconUsers />,
        width: 80,
        render: (vehicle) => <Text>{vehicle.capacity}</Text>,
      },
      {
        id: "active",
        label: "Status",
        icon: <IconSquareRoundedCheck />,
        width: 100,
        render: (vehicle) => (
          <Tag color={vehicle.active ? "green" : "gray"} weight="medium">
            {vehicle.active ? "Running" : "Parked"}
          </Tag>
        ),
      },
    ],
    [],
  );

  return (
    <DataGrid
      label="Vehicles"
      storageKey="transport-vehicles"
      columns={columns}
      rows={vehicles}
      rowName={(vehicle) => vehicle.name}
      openId={openId}
      onOpen={onOpen}
      total={vehicles.length}
      noun={vehicles.length === 1 ? "vehicle" : "vehicles"}
    />
  );
}
