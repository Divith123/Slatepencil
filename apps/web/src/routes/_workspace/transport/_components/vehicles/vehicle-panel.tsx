import { useEffect, useState } from "react";

import {
  Chip,
  DetailSection,
  Heading,
  IconAlignLeft,
  IconBus,
  IconPhone,
  IconSquareRoundedCheck,
  IconTag,
  IconUser,
  IconUsers,
  SidePanel,
  Tag,
  Text,
} from "@repo/ui";

import { RecordPanelTopBar } from "@/routes/_components/records/layout/record-panel-top-bar";
import {
  RecordProperties,
  SelectProperty,
  TextProperty,
} from "@/routes/_components/records/record-properties";
import { useFailureToast } from "@/lib/ui/failure-toast";
import { fetchRoutes, updateVehicle, type VehiclePayload } from "../../_lib/transport-api";
import type { Route, Vehicle } from "../../_lib/types";

const RUNNING = [
  { value: "running", label: "Running" },
  { value: "parked", label: "Parked" },
];

const LIFT = [
  { value: "yes", label: "Has a lift or ramp" },
  { value: "no", label: "No lift or ramp" },
];

/**
 * One vehicle beside the list: its details, each edited in place, and the roads it runs. A new
 * vehicle is added in `NewVehiclePanel`.
 */
export function VehiclePanel({
  vehicle,
  canEdit,
  canDelete,
  onChanged,
  onDelete,
  onClose,
}: {
  vehicle: Vehicle;
  canEdit: boolean;
  canDelete: boolean;
  onChanged: () => void;
  onDelete: () => void;
  onClose: () => void;
}) {
  const fail = useFailureToast();
  const [routes, setRoutes] = useState<Route[] | null>(null);

  useEffect(() => {
    let current = true;
    fetchRoutes()
      .then((all) => {
        if (current) setRoutes(all.filter((one) => one.vehicleId === vehicle.id));
      })
      .catch(() => {
        if (current) setRoutes([]);
      });
    return () => {
      current = false;
    };
  }, [vehicle.id]);

  /** Sends only the fields that changed; the server keeps the rest as they are. */
  async function change(changes: VehiclePayload) {
    await updateVehicle(vehicle.id, changes);
    onChanged();
  }

  const riders = routes?.reduce((total, route) => total + route.studentCount, 0) ?? 0;

  return (
    <>
      <RecordPanelTopBar
        chip={
          <Chip variant="soft" startElement={<IconBus size="var(--t-icon-size-md)" />}>
            {vehicle.name}
          </Chip>
        }
        menu={
          canDelete
            ? { optionsLabel: "Vehicle options", deleteLabel: "Remove vehicle", onDelete }
            : undefined
        }
        onClose={onClose}
      />
      <SidePanel.Body>
        <div className={"slatepencil-px_3 slatepencil-pt_3"}>
          <Heading level={2} size="lg">
            {vehicle.name}
          </Heading>
        </div>
        <RecordProperties disabled={!canEdit} onError={fail}>
          <TextProperty
            icon={<IconAlignLeft />}
            label="Name"
            value={vehicle.name}
            onSave={async (name) => {
              if (name.trim() === "") throw new Error("Give the vehicle a name.");
              await change({ name: name.trim() });
            }}
          />
          <TextProperty
            icon={<IconTag />}
            label="Registration"
            value={vehicle.registrationNumber}
            onSave={async (text) => {
              if (text.trim() === "") throw new Error("Give the registration number.");
              await change({ registrationNumber: text.trim().toUpperCase() });
            }}
          />
          <TextProperty
            icon={<IconUsers />}
            label="Seats"
            value={String(vehicle.capacity)}
            onSave={async (text) => {
              const seats = Number(text);
              if (!Number.isInteger(seats) || seats < 1 || seats > 999) {
                throw new Error("Seats must be a whole number from 1 to 999.");
              }
              await change({ capacity: seats });
            }}
          />
          <TextProperty
            icon={<IconUser />}
            label="Driver"
            value={vehicle.driverName}
            placeholder="Who drives it"
            onSave={(driverName) => change({ driverName: driverName.trim() })}
          />
          <TextProperty
            icon={<IconPhone />}
            label="Driver's phone"
            value={vehicle.driverPhone}
            placeholder="Optional"
            onSave={(driverPhone) => change({ driverPhone: driverPhone.trim() })}
          />
          <TextProperty
            icon={<IconUser />}
            label="Attendant"
            value={vehicle.attendantName}
            placeholder={
              vehicle.attendantRequired ? "Name who looks after the children" : "Optional"
            }
            onSave={(attendantName) => change({ attendantName: attendantName.trim() })}
          />
          <SelectProperty
            icon={<IconBus />}
            label="Lift or ramp"
            value={vehicle.accessible ? "yes" : "no"}
            options={LIFT}
            onSave={(next) => change({ accessible: next === "yes" })}
          />
          <SelectProperty
            icon={<IconSquareRoundedCheck />}
            label="Status"
            value={vehicle.active ? "running" : "parked"}
            options={RUNNING}
            onSave={(next) => change({ active: next === "running" })}
          />
        </RecordProperties>

        {vehicle.attendantRequired && vehicle.attendantName === "" ? (
          <div className={"slatepencil-px_3 slatepencil-pt_2"}>
            <Tag color="orange" weight="medium">
              No attendant named
            </Tag>
          </div>
        ) : null}

        <DetailSection title="Roads it runs">
          <div
            className={
              "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_1 slatepencil-px_3"
            }
          >
            {routes === null ? (
              <Text color="tertiary">Loading…</Text>
            ) : routes.length === 0 ? (
              <Text color="tertiary">No route uses this vehicle yet.</Text>
            ) : (
              <>
                {routes.map((route) => (
                  <div
                    key={route.id}
                    className={
                      "slatepencil-d_flex slatepencil-ai_center slatepencil-jc_space-between slatepencil-gap_2"
                    }
                  >
                    <Text
                      className={"slatepencil-min-w_0px slatepencil-flex_1"}
                    >{`${route.code}, ${route.name}`}</Text>
                    <Text color="tertiary">{`${route.studentCount} of ${vehicle.capacity} seats`}</Text>
                  </div>
                ))}
                <Text color="tertiary">{`${riders} ${riders === 1 ? "rider" : "riders"} in all.`}</Text>
              </>
            )}
          </div>
        </DetailSection>
      </SidePanel.Body>
    </>
  );
}
