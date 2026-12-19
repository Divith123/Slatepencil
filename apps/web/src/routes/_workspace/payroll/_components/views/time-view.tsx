import { useDateOrder, useDatePlaceholder } from "@/lib/time/date-format-context";

import { useEffect, useState } from "react";

import {
  Button,
  DatePicker,
  IconCalendar,
  IconClock,
  IconContacts,
  IconTask,
  SegmentedControl,
  Text,
} from "@repo/ui";

import { EmptyList } from "@/routes/_components/lists/states/empty-list";
import { useBusy } from "@/lib/ui/busy";
import { useFailureToast } from "@/lib/ui/failure-toast";
import type { StaffDayMark, StaffDayState } from "@/lib/domain/payroll";
import { fetchStaffTime, fetchShifts, saveShifts, saveStaffTime } from "../../_lib/payroll-api";
import { WEEKDAY_NAMES } from "../../_lib/types";
import { WeeklyShiftsPanel } from "../panels/weekly-shifts-panel";
import { useLocalSort } from "@/routes/_components/data-grid/view/local-sort";
import { DataGrid } from "@/routes/_components/data-grid/data-grid";
import type { GridColumn } from "@/routes/_components/data-grid/grid-types";
import { RecordListLayout, ViewName } from "@/routes/_components/records/layout/record-list-layout";

/** One person's week on file, as the shifts section shows it. */
interface Week {
  staffId: string;
  days: { weekday: number; start: string; end: string }[];
}

/** The payroll office's time page: one day of marks as a batch, and the week each person keeps. */
export function TimeView({
  initialDate,
  today,
  initialMarks,
  canEdit,
}: {
  canEdit: boolean;
  initialDate: string;
  today: string;
  initialMarks: StaffDayMark[];
}) {
  const dateOrder = useDateOrder();
  const datePlaceholder = useDatePlaceholder();
  const fail = useFailureToast();
  const [date, setDate] = useState(initialDate);
  const [marks, setMarks] = useState(initialMarks);
  const [shiftError, setShiftError] = useState(false);
  const [shiftVersion, setShiftVersion] = useState(0);
  const [weeks, setWeeks] = useState<Week[] | null>(null);
  const [editing, setEditing] = useState<StaffDayMark | null>(null);
  const [busy, runBusy] = useBusy();
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let current = true;
    fetchShifts()
      .then((loaded) => {
        if (current)
          setWeeks(loaded.shifts.map((one) => ({ staffId: one.staffId, days: one.days })));
      })
      .catch((failure) => {
        if (current) {
          setShiftError(true);
          fail(failure);
        }
      });
    return () => {
      current = false;
    };
  }, [shiftVersion, fail]);

  async function loadDay(next: string) {
    if (!next) return;
    await runBusy(async () => {
      try {
        const day = await fetchStaffTime(next);
        setDate(day.date);
        setMarks(day.marks);
      } catch (failure) {
        fail(failure);
      }
    });
  }

  function choose(mark: StaffDayMark, state: string) {
    if (busy || !canEdit || date > today) return;
    setMarks((rows) =>
      rows.map((one) =>
        one.staffId === mark.staffId
          ? { ...one, state: state === "" ? null : (state as StaffDayState) }
          : one,
      ),
    );
  }

  function saveDay() {
    if (!canEdit || date > today || busy) return;
    void runBusy(async () => {
      setError(null);
      try {
        const day = await saveStaffTime(
          date,
          marks.map((one) => ({ staffId: one.staffId, state: one.state })),
        );
        setMarks(day.marks);
      } catch (failure) {
        setError(failure instanceof Error ? failure.message : "The day could not be saved.");
      }
    });
  }

  function saveWeek(staffId: string, days: { weekday: number; start: string; end: string }[]) {
    void runBusy(async () => {
      try {
        const saved = await saveShifts(staffId, days);
        setWeeks(saved.shifts.map((one) => ({ staffId: one.staffId, days: one.days })));
        setEditing(null);
      } catch (failure) {
        fail(failure);
      }
    });
  }

  const rows = marks.map((mark) => ({ ...mark, id: mark.staffId }));
  const columns: GridColumn<(typeof rows)[number]>[] = [
    {
      id: "staff",
      sortKey: "staff",
      label: "Staff member",
      icon: <IconContacts />,
      width: 220,
      primary: true,
      render: (row) => row.staffName,
    },
    {
      id: "shift",
      sortKey: "shift",
      label: "Today's shift",
      icon: <IconClock />,
      width: 170,
      render: (row) => (row.shift ? `${row.shift.start} – ${row.shift.end}` : "Rest day"),
    },
    {
      id: "mark",
      sortKey: "mark",
      label: "Attendance",
      icon: <IconTask />,
      width: 260,
      render: (row) => (
        <SegmentedControl
          aria-label={`Attendance for ${row.staffName}`}
          disabled={busy || !canEdit || date > today}
          value={row.state ?? ""}
          onValueChange={(next) => choose(row, String(next))}
          options={[
            { value: "", label: "Unmarked" },
            { value: "present", label: "Present" },
            { value: "absent", label: "Absent" },
          ]}
        />
      ),
    },
    {
      id: "leave",
      sortKey: "leave",
      label: "Leave",
      icon: <IconCalendar />,
      width: 170,
      render: (row) => (row.onLeave ? "Approved leave" : "—"),
    },
    {
      id: "week",
      label: "Weekly shifts",
      icon: <IconClock />,
      width: 300,
      render: (row) => {
        if (shiftError) return "Could not load shifts";
        if (weeks === null) return "Loading shifts…";
        const days = weeks.find((week) => week.staffId === row.staffId)?.days ?? [];
        return days.length === 0
          ? "No shifts set"
          : days
              .map((day) => `${WEEKDAY_NAMES[day.weekday]?.slice(0, 3)} ${day.start}–${day.end}`)
              .join(", ");
      },
    },
  ];

  const sorted = useLocalSort(
    rows,
    {
      staff: (row) => row.staffName,
      shift: (row) => row.shift?.start ?? null,
      mark: (row) => row.state,
      leave: (row) => (row.onLeave ? 1 : 0),
    },
    "staff",
  );

  return (
    <RecordListLayout
      actions={
        canEdit ? (
          <Button
            variant="solid"
            color="accent"
            loading={busy}
            disabled={date > today || marks.length === 0}
            onClick={saveDay}
          >
            Save attendance
          </Button>
        ) : undefined
      }
      empty={
        marks.length === 0 ? (
          <EmptyList
            mascot="raccoon"
            title="No staff members yet"
            description="Add staff members to record attendance and set weekly shifts."
            actions={[{ label: "View staff", href: "/staff" }]}
          />
        ) : undefined
      }
      viewBar={{
        "aria-label": "Staff attendance view",
        start: <ViewName name="Staff attendance" count={marks.length.toLocaleString("en-US")} />,
        end: (
          <>
            {shiftError ? (
              <Button
                size="sm"
                onClick={() => {
                  setShiftError(false);
                  setShiftVersion((value) => value + 1);
                }}
              >
                Retry shifts
              </Button>
            ) : null}
            <DatePicker
              dateFormat={dateOrder}
              placeholder={datePlaceholder}
              value={date}
              onChange={(next) => void loadDay(next ?? date)}
              maxDate={today}
              aria-label="Attendance date"
              size="sm"
              disabled={busy}
            />
          </>
        ),
        details: error ? (
          <Text color="danger" role="alert">
            {error}
          </Text>
        ) : undefined,
      }}
      panel={{
        open: editing !== null,
        label: "Weekly shifts",
        content: editing ? (
          <WeeklyShiftsPanel
            key={editing.staffId}
            person={editing}
            days={weeks?.find((week) => week.staffId === editing.staffId)?.days ?? []}
            busy={busy}
            onSave={saveWeek}
            onClose={() => setEditing(null)}
          />
        ) : null,
      }}
    >
      <DataGrid
        label="Staff attendance"
        storageKey="payroll-time"
        columns={columns}
        rows={sorted.rows}
        {...sorted.sorting}
        rowName={(row) => row.staffName}
        openId={editing?.staffId}
        onOpen={
          canEdit && weeks !== null && !shiftError
            ? (id) => setEditing(marks.find((row) => row.staffId === id) ?? null)
            : undefined
        }
        total={marks.length}
        noun={marks.length === 1 ? "staff member" : "staff members"}
        pending={busy}
      />
    </RecordListLayout>
  );
}
