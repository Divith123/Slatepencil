import { Button, IconBed, IconCheck, IconDoor, IconMoon, IconUser, Status, Text } from "@repo/ui";

import type { NightRowDto, NightState } from "@/lib/domain/hostel";

import { DataGrid } from "@/routes/_components/data-grid/data-grid";
import type { GridColumn } from "@/routes/_components/data-grid/grid-types";
import { useTerms } from "@/lib/institution/terms-context";

const STATE_LABEL: Record<NightState, string> = {
  waiting: "Not recorded",
  present: "Present",
  absent: "Absent",
  on_leave: "On leave",
};

const STATE_COLOR: Record<NightState, "gray" | "green" | "red" | "sky"> = {
  waiting: "gray",
  present: "green",
  absent: "red",
  on_leave: "sky",
};

type NightRecord = NightRowDto & { id: string };

function Marks({
  row,
  busy,
  onMark,
}: {
  row: NightRowDto;
  busy: boolean;
  onMark: (row: NightRowDto, status: "present" | "absent") => void;
}) {
  return (
    <div className={"slatepencil-d_flex slatepencil-gap_1"}>
      {row.state !== "present" ? (
        <Button size="sm" variant="outline" disabled={busy} onClick={() => onMark(row, "present")}>
          Present
        </Button>
      ) : null}
      {row.state !== "absent" && row.state !== "on_leave" ? (
        <Button size="sm" variant="ghost" disabled={busy} onClick={() => onMark(row, "absent")}>
          Absent
        </Button>
      ) : null}
    </div>
  );
}

/**
 * Tonight's residents, one row each. A resident nobody has marked stays "Not recorded" and is
 * counted as not accounted for; one on an approved leave needs no mark but can still be marked
 * present if they come back early.
 */
export function RollCallTable({
  rows,
  pending,
  canWrite,
  busy,
  onMark,
}: {
  rows: NightRowDto[];
  pending: boolean;
  canWrite: boolean;
  busy: boolean;
  onMark: (row: NightRowDto, status: "present" | "absent") => void;
}) {
  const terms = useTerms();
  const records: NightRecord[] = rows.map((row) => Object.assign({ id: row.studentId }, row));
  const columns: GridColumn<NightRecord>[] = [
    {
      id: "resident",
      label: terms.person.one,
      icon: <IconUser />,
      width: 220,
      primary: true,
      render: (row) => <Text weight="medium">{row.studentName}</Text>,
    },
    {
      id: "room",
      label: "Room",
      icon: <IconDoor />,
      width: 100,
      render: (row) => <Text>{row.roomLabel}</Text>,
    },
    {
      id: "bed",
      label: "Bed",
      icon: <IconBed />,
      width: 80,
      render: (row) => <Text>{row.bedLabel}</Text>,
    },
    {
      id: "state",
      label: "Tonight",
      icon: <IconMoon />,
      width: 160,
      render: (row) => <Status color={STATE_COLOR[row.state]}>{STATE_LABEL[row.state]}</Status>,
    },
    ...(canWrite
      ? [
          {
            id: "record",
            label: "Record",
            icon: <IconCheck />,
            width: 200,
            locked: true,
            render: (row: NightRecord) => <Marks row={row} busy={busy} onMark={onMark} />,
          },
        ]
      : []),
  ];

  return (
    <DataGrid
      label="Tonight's roll"
      storageKey="hostel-roll-call"
      columns={columns}
      rows={records}
      rowName={(row) => row.studentName}
      pending={pending}
      total={records.length}
      noun={records.length === 1 ? "resident" : "residents"}
    />
  );
}
