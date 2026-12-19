import { useMemo } from "react";

import {
  IconAlignLeft,
  IconClock,
  IconTag,
  IconUser,
  IconUsers,
  OverflowingTextWithTooltip,
  Tag,
} from "@repo/ui";

import { DataGrid } from "@/routes/_components/data-grid/data-grid";
import type { GridColumn } from "@/routes/_components/data-grid/grid-types";
import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import type { PeriodSlot } from "../../_lib/types";

type Lesson = PeriodSlot & { id: string };

/** How far a lesson's register has got, which a lesson knows better than a day's register does. */
function LessonStatus({ slot }: { slot: PeriodSlot }) {
  const terms = useTerms();
  if (slot.students === 0) {
    return (
      <Tag color="gray" weight="medium" overflow="keep">{`No ${lower(terms.person.many)}`}</Tag>
    );
  }
  if (!slot.taken && slot.marked === 0) {
    return (
      <Tag color="gray" weight="medium" overflow="keep">
        Not taken
      </Tag>
    );
  }
  if (slot.marked >= slot.students) {
    return (
      <Tag color="green" weight="medium" overflow="keep">
        Taken
      </Tag>
    );
  }
  return (
    <Tag color="amber" weight="medium" overflow="keep">
      {`${slot.marked} of ${slot.students} marked`}
    </Tag>
  );
}

/** The lessons the timetable holds on a day, one row each, with how far each register is. */
export function PeriodsTable({
  slots,
  openId,
  onOpen,
}: {
  slots: PeriodSlot[];
  openId: string | null;
  onOpen: (slot: PeriodSlot) => void;
}) {
  const terms = useTerms();
  const lessons = useMemo<Lesson[]>(
    () => slots.map((slot) => ({ ...slot, id: slot.entryId })),
    [slots],
  );

  const columns = useMemo<GridColumn<Lesson>[]>(
    () => [
      {
        id: "time",
        label: "Time",
        icon: <IconClock />,
        width: 130,
        tone: "secondary",
        render: (row) => `${row.startTime}–${row.endTime}`,
      },
      {
        id: "period",
        label: "Period",
        icon: <IconAlignLeft />,
        width: 170,
        primary: true,
        render: (row) => <OverflowingTextWithTooltip text={row.periodName} />,
      },
      {
        id: "subject",
        label: terms.subject.one,
        icon: <IconAlignLeft />,
        width: 190,
        render: (row) => <OverflowingTextWithTooltip text={row.subjectName} />,
      },
      {
        id: "teacher",
        label: terms.lead.one,
        icon: <IconUser />,
        width: 190,
        render: (row) =>
          row.teacherName ? <OverflowingTextWithTooltip text={row.teacherName} /> : null,
      },
      {
        id: "group",
        label: terms.group.one,
        icon: <IconUsers />,
        width: 190,
        render: (row) =>
          row.sectionName ? `${row.className} · ${row.sectionName}` : row.className,
      },
      {
        id: "people",
        label: terms.person.many,
        icon: <IconUsers />,
        width: 110,
        tone: "secondary",
        render: (row) => row.students,
      },
      {
        id: "status",
        label: "Status",
        icon: <IconTag />,
        width: 170,
        render: (row) => <LessonStatus slot={row} />,
      },
    ],
    [terms],
  );

  return (
    <DataGrid
      label="Lessons"
      storageKey="attendance-lessons"
      columns={columns}
      rows={lessons}
      rowName={(row) => `${row.periodName} · ${row.subjectName}`}
      openId={openId}
      onOpen={(id) => {
        const slot = slots.find((item) => item.entryId === id);
        if (slot) onOpen(slot);
      }}
      total={slots.length}
      noun="lessons"
    />
  );
}
