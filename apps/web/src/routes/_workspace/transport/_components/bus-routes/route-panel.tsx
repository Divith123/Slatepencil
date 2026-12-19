import { useEffect, useState } from "react";

import {
  Button,
  Chip,
  DetailSection,
  Heading,
  IconAlignLeft,
  IconBus,
  IconButton,
  IconCash,
  IconRoute,
  IconSquareRoundedCheck,
  IconTag,
  IconTrash,
  SidePanel,
  Text,
} from "@repo/ui";

import { RecordPanelTopBar } from "@/routes/_components/records/layout/record-panel-top-bar";
import {
  RecordProperties,
  SelectProperty,
  TextProperty,
} from "@/routes/_components/records/record-properties";
import { useBusy } from "@/lib/ui/busy";
import { useFailureToast } from "@/lib/ui/failure-toast";
import { formatMoney, parseMoney, toInputValue } from "@/lib/domain/money";
import { detachStudent, fetchAllocations, updateRoute } from "../../_lib/transport-api";
import type { Allocation, Route, Stop } from "../../_lib/types";
import { StopsEditor, stopsPayload } from "./stops-editor";
import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";

const RUNNING = [
  { value: "running", label: "Running" },
  { value: "stopped", label: "Not running" },
];

/**
 * One road beside the list: its details, each edited in place, its stops and who sits on it. A new
 * road is added in `NewRoutePanel`.
 */
export function RoutePanel({
  route,
  vehicles,
  currency,
  canEdit,
  canDelete,
  onChanged,
  onDelete,
  onClose,
}: {
  route: Route;
  vehicles: { id: string; name: string }[];
  currency: string;
  canEdit: boolean;
  canDelete: boolean;
  onChanged: () => void;
  onDelete: () => void;
  onClose: () => void;
}) {
  const terms = useTerms();
  const fail = useFailureToast();
  const [stops, setStops] = useState<Stop[]>(route.stops);
  const [seats, setSeats] = useState<Allocation[]>([]);
  const [busy, runBusy] = useBusy();

  useEffect(() => {
    let current = true;
    fetchAllocations({ routeId: route.id, limit: 200 })
      .then((page) => {
        if (current) setSeats(page.allocations);
      })
      .catch(() => undefined);
    return () => {
      current = false;
    };
  }, [route.id, route.studentCount]);

  /** Sends only what changed; the server keeps every other field, and the stops unless they are sent. */
  async function change(changes: {
    name?: string;
    code?: string;
    vehicleId?: string | null;
    monthlyFee?: number;
    active?: boolean;
    stops?: Stop[];
  }) {
    const { stops: nextStops, ...fields } = changes;
    await updateRoute(route.id, {
      ...fields,
      ...(nextStops === undefined ? {} : { stops: stopsPayload(nextStops) }),
    });
    onChanged();
  }

  async function removeSeat(seat: Allocation) {
    try {
      await detachStudent(seat.id);
      setSeats((listed) => listed.filter((one) => one.id !== seat.id));
      onChanged();
    } catch (failure) {
      fail(failure);
    }
  }

  const stopsChanged =
    JSON.stringify(stopsPayload(stops)) !== JSON.stringify(stopsPayload(route.stops));
  const seatsLeft = route.capacity === null ? null : route.capacity - route.studentCount;

  return (
    <>
      <RecordPanelTopBar
        chip={
          <Chip variant="soft" startElement={<IconRoute size="var(--t-icon-size-md)" />}>
            {route.name}
          </Chip>
        }
        menu={
          canDelete
            ? { optionsLabel: "Route options", deleteLabel: "Remove route", onDelete }
            : undefined
        }
        onClose={onClose}
      />
      <SidePanel.Body>
        <div className={"slatepencil-px_3 slatepencil-pt_3"}>
          <Heading level={2} size="lg">
            {route.name}
          </Heading>
        </div>
        <RecordProperties disabled={!canEdit} onError={fail}>
          <TextProperty
            icon={<IconAlignLeft />}
            label="Name"
            value={route.name}
            onSave={async (name) => {
              if (name.trim() === "") throw new Error("Give the route a name.");
              await change({ name: name.trim() });
            }}
          />
          <TextProperty
            icon={<IconTag />}
            label="Code"
            value={route.code}
            onSave={async (text) => {
              if (text.trim() === "") throw new Error("Give the route a short code.");
              await change({ code: text.trim().toUpperCase() });
            }}
          />
          <SelectProperty
            icon={<IconBus />}
            label="Vehicle"
            value={route.vehicleId}
            options={vehicles.map((one) => ({ value: one.id, label: one.name }))}
            noneLabel="No vehicle yet"
            onSave={(vehicleId) => change({ vehicleId })}
          >
            {route.vehicleName ?? "No vehicle yet"}
          </SelectProperty>
          <TextProperty
            icon={<IconCash />}
            label="Monthly fee"
            value={toInputValue(route.monthlyFee, currency)}
            display={formatMoney(route.monthlyFee, currency)}
            onSave={async (text) => {
              const monthlyFee = parseMoney(text, currency);
              if (monthlyFee === null) throw new Error("Enter the fee as a number.");
              await change({ monthlyFee });
            }}
          />
          <SelectProperty
            icon={<IconSquareRoundedCheck />}
            label="Status"
            value={route.active ? "running" : "stopped"}
            options={RUNNING}
            onSave={(next) => change({ active: next === "running" })}
          />
        </RecordProperties>

        <DetailSection title="Stops">
          <div
            className={
              "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2 slatepencil-px_3"
            }
          >
            <StopsEditor stops={stops} editable={canEdit} onChange={setStops} />
            {canEdit && stopsChanged ? (
              <div>
                <Button
                  size="sm"
                  variant="solid"
                  color="accent"
                  loading={busy}
                  onClick={() =>
                    void runBusy(async () => {
                      try {
                        await change({ stops });
                      } catch (failure) {
                        fail(failure);
                      }
                    })
                  }
                >
                  Save stops
                </Button>
              </div>
            ) : null}
          </div>
        </DetailSection>

        <DetailSection title={`${terms.person.many} on this route`}>
          <div
            className={
              "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_1 slatepencil-px_3"
            }
          >
            <Text color="tertiary">
              {route.capacity === null
                ? `${route.studentCount} ${route.studentCount === 1 ? `${lower(terms.person.one)} sits` : `${lower(terms.person.many)} sit`} here. Give the route a vehicle to see how many seats are left.`
                : `${route.studentCount} of ${route.capacity} seats taken${seatsLeft === 0 ? ". The vehicle is full" : `, ${seatsLeft} left`}.`}
            </Text>
            {seats.length === 0 ? (
              <Text color="tertiary">Nobody has a seat on this route yet.</Text>
            ) : (
              <ul
                className={
                  "slatepencil-m_0 slatepencil-d_flex slatepencil-li-t_none slatepencil-flex-d_column slatepencil-gap_1 slatepencil-p_0"
                }
              >
                {seats.map((seat) => (
                  <li
                    key={seat.id}
                    className={
                      "slatepencil-d_flex slatepencil-ai_center slatepencil-jc_space-between slatepencil-gap_2"
                    }
                  >
                    <Text className={"slatepencil-min-w_0px slatepencil-flex_1"}>
                      {seat.studentName}
                    </Text>
                    <Text color="tertiary">{seat.stopName ?? "No stop"}</Text>
                    {canEdit ? (
                      <IconButton
                        size="sm"
                        aria-label={`Remove ${seat.studentName} from this route`}
                        onClick={() => void removeSeat(seat)}
                      >
                        <IconTrash />
                      </IconButton>
                    ) : null}
                  </li>
                ))}
              </ul>
            )}
          </div>
        </DetailSection>
      </SidePanel.Body>
    </>
  );
}
