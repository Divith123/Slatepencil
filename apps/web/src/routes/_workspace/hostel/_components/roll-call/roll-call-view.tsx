import { InlineLoader } from "@/routes/_components/layout/states/logo-loader";
import { useEffect, useRef, useState } from "react";

import { Text } from "@repo/ui";

import {
  needsAttention,
  nightCounts,
  type BuildingDto,
  type RollCallDto,
} from "@/lib/domain/hostel";

import { OptionSelect } from "@/routes/_components/forms/fields/option-select";
import { EmptyList } from "@/routes/_components/lists/states/empty-list";
import { StatStrip } from "@/routes/_components/lists/controls/stat-strip";
import { RecordListLayout, ViewName } from "@/routes/_components/records/layout/record-list-layout";
import { useBusy } from "@/lib/ui/busy";
import { useFailureToast } from "@/lib/ui/failure-toast";
import { fetchRollCall, markResident } from "../../_lib/hostel-api";
import { shortDay } from "../../_lib/places";
import { RollCallTable } from "./roll-call-table";

/**
 * Tonight's roll for the person on duty: who is present, absent, on leave or not yet recorded, a
 * building at a time or all at once. Nothing here treats a resident nobody has marked as safe.
 */
export function RollCallView({
  initial,
  buildings,
  canWrite,
}: {
  initial: RollCallDto | null;
  buildings: BuildingDto[];
  canWrite: boolean;
}) {
  const fail = useFailureToast();
  const [roll, setRoll] = useState<RollCallDto | null>(initial);
  const [buildingId, setBuildingId] = useState<string | null>(null);
  const [loading, setLoading] = useState(initial === null);
  const [busy, runBusy] = useBusy();

  // Read the roll again when the building changes; the first render already has it.
  const first = useRef(initial !== null);
  useEffect(() => {
    if (first.current) {
      first.current = false;
      return;
    }
    let current = true;
    fetchRollCall(buildingId)
      .then((loaded) => {
        if (current) setRoll(loaded);
      })
      .catch(fail)
      .finally(() => {
        if (current) setLoading(false);
      });
    return () => {
      current = false;
    };
  }, [buildingId, fail]);

  // The building on screen, read when a mark comes back: an answer for another view is dropped.
  const shown = useRef(buildingId);
  useEffect(() => {
    shown.current = buildingId;
  }, [buildingId]);

  async function mark(row: { studentId: string }, status: "present" | "absent") {
    const view = buildingId;
    await runBusy(async () => {
      try {
        const next = await markResident(row.studentId, status);
        if (shown.current !== view) return;
        setRoll((current) => {
          if (!current) return current;
          const rows = current.rows.map((one) => (one.studentId === next.studentId ? next : one));
          return { ...current, rows, counts: nightCounts(rows) };
        });
      } catch (failure) {
        fail(failure);
      }
    });
  }

  const rows = roll?.rows ?? [];
  const counts = roll?.counts;
  const toDo = rows.filter((row) => needsAttention(row.state)).length;

  return (
    <RecordListLayout
      panel={{ open: false, label: "Resident", content: null }}
      lead={
        counts ? (
          <StatStrip
            stats={[
              { label: "Residents", value: String(rows.length) },
              { label: "Present", value: String(counts.present) },
              {
                label: "Still to account for",
                value: String(toDo),
                hint: `${counts.waiting} not recorded, ${counts.absent} absent`,
              },
              { label: "On leave", value: String(counts.onLeave) },
            ]}
          />
        ) : undefined
      }
      viewBar={{
        "aria-label": "Tonight's roll view",
        start: (
          <ViewName
            name={roll ? `Tonight, ${shortDay(roll.night)}` : "Tonight"}
            count={rows.length}
          />
        ),
        details: (
          <div className={"slatepencil-w_256px slatepencil-max-w_100%"}>
            <OptionSelect
              size="sm"
              label="Building"
              value={buildingId}
              noneLabel="All buildings"
              options={buildings.map((one) => ({ value: one.id, label: one.name }))}
              onChange={(next) => {
                setLoading(true);
                setBuildingId(next);
              }}
            />
          </div>
        ),
      }}
    >
      {roll ? (
        rows.length === 0 ? (
          <EmptyList
            title="Nobody sleeps here yet"
            description="Give residents a bed and they appear on tonight's roll."
            actions={[{ label: "Go to Residents", href: "/hostel/residents" }]}
          />
        ) : (
          <>
            {toDo > 0 ? (
              <Text color="secondary" className={"slatepencil-px_3 slatepencil-py_2"}>
                {`${toDo} ${toDo === 1 ? "resident is" : "residents are"} not yet accounted for.`}
              </Text>
            ) : null}
            <RollCallTable
              rows={rows}
              pending={loading}
              canWrite={canWrite}
              busy={busy || loading}
              onMark={(row, status) => void mark(row, status)}
            />
          </>
        )
      ) : loading ? (
        <InlineLoader />
      ) : (
        <Text color="tertiary" className={"slatepencil-p_3"}>
          Tonight's roll could not be loaded.
        </Text>
      )}
    </RecordListLayout>
  );
}
