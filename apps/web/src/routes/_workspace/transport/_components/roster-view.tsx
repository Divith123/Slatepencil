import { InlineLoader } from "@/routes/_components/layout/states/logo-loader";
import { useEffect, useRef, useState } from "react";

import {
  Button,
  Heading,
  IconCheck,
  IconMap,
  IconTask,
  IconUser,
  SegmentedControl,
  Status,
  Text,
} from "@repo/ui";

import { DataGrid } from "@/routes/_components/data-grid/data-grid";
import type { GridColumn } from "@/routes/_components/data-grid/grid-types";
import { RecordListLayout, ViewName } from "@/routes/_components/records/layout/record-list-layout";

import { OptionSelect } from "@/routes/_components/forms/fields/option-select";
import { StatStrip } from "@/routes/_components/lists/controls/stat-strip";
import { useBusy } from "@/lib/ui/busy";
import { useFailureToast } from "@/lib/ui/failure-toast";
import { fetchRoster, markRider } from "../_lib/transport-api";
import type { Rider, RiderState, Roster, TripDirection } from "../_lib/types";
import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";

const STATE_LABEL: Record<RiderState, string> = {
  waiting: "Not recorded",
  boarded: "On board",
  alighted: "Off the bus",
  absent: "Absent",
};

const STATE_COLOR: Record<RiderState, "gray" | "pink" | "green" | "orange"> = {
  waiting: "gray",
  boarded: "pink",
  alighted: "green",
  absent: "orange",
};

type RiderRecord = Rider & { id: string };

function RiderActions({
  rider,
  busy,
  onMark,
}: {
  rider: Rider;
  busy: boolean;
  onMark: (rider: Rider, status: Exclude<RiderState, "waiting">) => void;
}) {
  return (
    <div className={"slatepencil-d_flex slatepencil-gap_1"}>
      {rider.state === "waiting" || rider.state === "absent" ? (
        <Button
          size="sm"
          variant="outline"
          disabled={busy}
          onClick={() => onMark(rider, "boarded")}
        >
          Boarded
        </Button>
      ) : null}
      {rider.state === "boarded" ? (
        <Button
          size="sm"
          variant="solid"
          color="accent"
          disabled={busy}
          onClick={() => onMark(rider, "alighted")}
        >
          Off the bus
        </Button>
      ) : null}
      {rider.state === "waiting" ? (
        <Button size="sm" variant="ghost" disabled={busy} onClick={() => onMark(rider, "absent")}>
          Absent
        </Button>
      ) : null}
    </div>
  );
}

/**
 * Today's roll for a route. A rider stays "on board" until someone marks them off: nothing here
 * treats a missing location or a quiet phone as a safe arrival.
 */
export function RosterView({
  routes,
  canWrite,
}: {
  routes: { id: string; name: string }[];
  canWrite: boolean;
}) {
  const terms = useTerms();
  const fail = useFailureToast();
  const [routeId, setRouteId] = useState<string | null>(routes[0]?.id ?? null);
  const [direction, setDirection] = useState<TripDirection>("pickup");
  const [roster, setRoster] = useState<Roster | null>(null);
  const [loading, setLoading] = useState(routeId !== null);
  const [busy, runBusy] = useBusy();

  useEffect(() => {
    if (!routeId) return;
    let current = true;
    fetchRoster(routeId, direction)
      .then((loaded) => {
        if (current) setRoster(loaded);
      })
      .catch(fail)
      .finally(() => {
        if (current) setLoading(false);
      });
    return () => {
      current = false;
    };
  }, [routeId, direction, fail]);

  // The trip on screen, read when a mark comes back: an answer for another route or direction is dropped.
  const shown = useRef({ routeId, direction });
  useEffect(() => {
    shown.current = { routeId, direction };
  }, [routeId, direction]);

  async function mark(rider: Rider, status: Exclude<RiderState, "waiting">) {
    if (!routeId) return;
    const trip = { routeId, direction };
    await runBusy(async () => {
      try {
        const next = await markRider(trip.routeId, rider.studentId, trip.direction, status);
        if (shown.current.routeId === trip.routeId && shown.current.direction === trip.direction) {
          setRoster(next);
        }
      } catch (failure) {
        fail(failure);
      }
    });
  }

  if (routes.length === 0) {
    return (
      <div className={"slatepencil-p_6"}>
        <Heading level={2} size="md">
          No running routes
        </Heading>
        <Text color="tertiary">{`Add a route and give ${lower(terms.person.many)} seats to take a roll.`}</Text>
      </div>
    );
  }

  const rows = (roster?.riders ?? []).map((rider) => Object.assign({ id: rider.studentId }, rider));
  const columns: GridColumn<RiderRecord>[] = [
    {
      id: "rider",
      label: "Rider",
      icon: <IconUser />,
      width: 220,
      primary: true,
      render: (rider) => rider.studentName,
    },
    {
      id: "stop",
      label: "Stop",
      icon: <IconMap />,
      width: 180,
      render: (rider) => rider.stopName ?? "No stop",
    },
    {
      id: "status",
      label: "Status",
      icon: <IconTask />,
      width: 160,
      render: (rider) => (
        <Status color={STATE_COLOR[rider.state]}>{STATE_LABEL[rider.state]}</Status>
      ),
    },
    ...(canWrite
      ? [
          {
            id: "record",
            label: "Record",
            icon: <IconCheck />,
            width: 220,
            locked: true,
            render: (rider: RiderRecord) => (
              <RiderActions
                rider={rider}
                busy={busy || loading}
                onMark={(one, status) => void mark(one, status)}
              />
            ),
          },
        ]
      : []),
  ];

  return (
    <RecordListLayout
      panel={{ open: false, label: "Rider", content: null }}
      lead={
        roster ? (
          <StatStrip
            stats={[
              { label: "Riders", value: String(roster.riders.length) },
              {
                label: "On board",
                value: String(roster.onBoard),
                hint: "Boarded, not yet marked off",
              },
              { label: "Not recorded", value: String(roster.waiting) },
              { label: "Day", value: roster.day },
            ]}
          />
        ) : undefined
      }
      viewBar={{
        "aria-label": "Riders view",
        start: <ViewName name="Riders" count={roster?.riders.length ?? "…"} />,
        details: (
          <div
            className={
              "slatepencil-d_flex slatepencil-flex-wrap_wrap slatepencil-ai_center slatepencil-gap_3"
            }
          >
            <div className={"slatepencil-w_256px slatepencil-max-w_100%"}>
              <OptionSelect
                size="sm"
                label="Route"
                value={routeId}
                options={routes.map((one) => ({ value: one.id, label: one.name }))}
                onChange={(next) => {
                  if (next) {
                    setLoading(true);
                    setRouteId(next);
                  }
                }}
              />
            </div>
            <SegmentedControl
              aria-label="Trip"
              value={direction}
              onValueChange={(next) => {
                setLoading(true);
                setDirection(next === "drop" ? "drop" : "pickup");
              }}
              options={[
                { value: "pickup", label: `To ${lower(terms.institution.one)}` },
                { value: "drop", label: "Home" },
              ]}
            />
          </div>
        ),
      }}
    >
      {roster ? (
        rows.length === 0 ? (
          <Text color="tertiary" className={"slatepencil-p_3"}>
            Nobody has a seat on this route yet.
          </Text>
        ) : (
          <DataGrid
            label="Riders"
            storageKey="transport-riders"
            columns={columns}
            rows={rows}
            rowName={(rider) => rider.studentName}
            pending={loading}
            total={rows.length}
            noun="riders"
          />
        )
      ) : loading ? (
        <InlineLoader />
      ) : null}
    </RecordListLayout>
  );
}
