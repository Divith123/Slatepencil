import { useMemo, useRef, useState } from "react";

import {
  IconAlignLeft,
  IconBook,
  IconSchool,
  IconUser,
  IconUsers,
  Tag,
  ViewBarPicker,
} from "@repo/ui";

import { DataGrid } from "@/routes/_components/data-grid/data-grid";
import type { GridColumn } from "@/routes/_components/data-grid/grid-types";
import { EmptyList } from "@/routes/_components/lists/states/empty-list";
import { ListMessage } from "@/routes/_components/lists/states/list-message";
import { RecordListLayout, ViewName } from "@/routes/_components/records/layout/record-list-layout";
import { replaceSearchParams } from "@/lib/browser/search-params";
import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import { useRecordPanel } from "@/lib/lists/record-list";
import { fetchCoverDay } from "../../_lib/timetable-api";
import {
  DAY_LABELS,
  lessonKey,
  timeRange,
  type CoverDay,
  type CoverLesson,
  type Setup,
} from "../../_lib/types";
import { CoverPanel } from "./cover-panel";
import type { Member } from "@/lib/directory/members";
import { formatLongDate } from "@/lib/time/dates";
import { DayControls } from "@/routes/_components/lists/controls/day-controls";

const EVERYONE = "all";

/** A lesson as the table holds it, under the key it is found by. */
interface Row {
  id: string;
  lesson: CoverLesson;
}

/**
 * The lessons of one date, and who takes those whose teacher is away. Choosing who is away narrows
 * the list to their lessons; each lesson opens to arrange its cover. The weekly timetable stays as it is.
 */
export function CoverView({
  setup,
  members,
  initial,
  canEdit,
}: {
  setup: Setup;
  members: Member[];
  initial: CoverDay;
  canEdit: boolean;
}) {
  const terms = useTerms();
  const [day, setDay] = useState(initial);
  const [error, setError] = useState<string | null>(null);
  const [loading, setLoading] = useState(false);
  const [away, setAway] = useState(EVERYONE);
  const { panel, setPanel, shown, closePanel } = useRecordPanel<string>();

  const periods = useMemo(() => new Map(setup.periods.map((item) => [item.id, item])), [setup]);
  const busy = useMemo(
    () => new Map(day.busy.map((item) => [item.periodId, new Set(item.memberIds)])),
    [day.busy],
  );
  const rows = useMemo<Row[]>(
    () =>
      day.lessons
        .filter((lesson) => away === EVERYONE || lesson.teacher?.id === away)
        .map((lesson) => ({ id: lessonKey(lesson), lesson })),
    [day.lessons, away],
  );
  const teachers = useMemo(() => {
    const seen = new Map<string, string>();
    for (const lesson of day.lessons) {
      if (lesson.teacher) seen.set(lesson.teacher.id, lesson.teacher.name);
    }
    return [...seen].toSorted((a, b) => a[1].localeCompare(b[1]));
  }, [day.lessons]);
  const covered = rows.filter((row) => row.lesson.cover !== null).length;

  // Days are asked for one after another; only the answer for the latest request may land.
  const requested = useRef(0);

  async function goTo(date: string) {
    const ticket = ++requested.current;
    setLoading(true);
    setPanel(null);
    replaceSearchParams({ date: date === day.today ? null : date });
    try {
      const next = await fetchCoverDay(date);
      if (ticket !== requested.current) return;
      setDay(next);
      setError(null);
      if (!next.lessons.some((lesson) => lesson.teacher?.id === away)) setAway(EVERYONE);
    } catch (failure) {
      if (ticket !== requested.current) return;
      setError(failure instanceof Error ? failure.message : "The lessons could not be loaded.");
    } finally {
      if (ticket === requested.current) setLoading(false);
    }
  }

  function refresh(saved: CoverLesson) {
    setDay((current) => ({
      ...current,
      lessons: current.lessons.map((lesson) =>
        lessonKey(lesson) === lessonKey(saved) ? saved : lesson,
      ),
    }));
    setPanel(null);
    // Who is busy follows from every lesson of the day, so it is read again rather than worked out here.
    const ticket = ++requested.current;
    void fetchCoverDay(day.date)
      .then((loaded) => {
        if (ticket === requested.current) setDay(loaded);
      })
      .catch(() => undefined);
  }

  const columns = useMemo<GridColumn<Row>[]>(
    () => [
      {
        id: "place",
        label: terms.group.one,
        icon: <IconSchool />,
        width: 170,
        primary: true,
        render: (row) => row.lesson.place,
      },
      {
        id: "subject",
        label: terms.subject.one,
        icon: <IconBook />,
        width: 150,
        render: (row) => row.lesson.subject.name,
      },
      {
        id: "teacher",
        label: terms.staff.one,
        icon: <IconUser />,
        width: 160,
        tone: "secondary",
        render: (row) => row.lesson.teacher?.name ?? "",
      },
      {
        id: "cover",
        label: "Cover",
        icon: <IconUsers />,
        width: 200,
        render: ({ lesson }) =>
          lesson.cover ? (
            <Tag color="green" weight="medium" overflow="keep">
              {lesson.cover.substitute.name}
            </Tag>
          ) : null,
      },
      {
        id: "room",
        label: "Room",
        icon: <IconAlignLeft />,
        width: 110,
        tone: "secondary",
        render: (row) => row.lesson.room,
      },
    ],
    [terms],
  );

  const open = shown ? day.lessons.find((lesson) => lessonKey(lesson) === shown) : undefined;
  const openPeriod = open ? periods.get(open.periodId) : undefined;

  const empty = !day.teaching ? (
    <EmptyList
      mascot="sloth"
      title={`No lessons on ${DAY_LABELS[day.day]}s`}
      description={`${formatLongDate(day.date)} is not a teaching day, so there is nothing to cover.`}
    />
  ) : day.lessons.length === 0 ? (
    <EmptyList
      mascot="sloth"
      title="No lessons that day"
      description={`Lessons appear here once they are set in the timetable of each ${lower(terms.group.one)}.`}
      actions={[{ label: "Go to the timetable", href: "/timetable" }]}
    />
  ) : undefined;

  return (
    <RecordListLayout
      viewBar={{
        "aria-label": "Cover view",
        start: (
          <ViewName
            name={formatLongDate(day.date)}
            count={`${covered} of ${rows.length} ${rows.length === 1 ? "lesson" : "lessons"} covered`}
          />
        ),
        end: (
          <>
            {teachers.length > 0 ? (
              <ViewBarPicker
                label={
                  away === EVERYONE
                    ? "Who is away"
                    : (teachers.find(([id]) => id === away)?.[1] ?? "Who is away")
                }
                title="Who is away"
                icon={<IconUser size="var(--t-icon-size-md)" />}
                options={[
                  { id: EVERYONE, label: `Every ${lower(terms.staff.one)}` },
                  ...teachers.map(([id, name]) => ({ id, label: name })),
                ]}
                value={away}
                active={away !== EVERYONE}
                onValueChange={setAway}
              />
            ) : null}
            <DayControls date={day.date} today={day.today} latest={null} onChange={goTo} />
          </>
        ),
      }}
      panel={{
        open: panel !== null,
        label: "Cover",
        content:
          open && openPeriod ? (
            <CoverPanel
              key={`${day.date}:${lessonKey(open)}`}
              lesson={open}
              date={day.date}
              period={openPeriod}
              members={members}
              busy={busy.get(open.periodId) ?? new Set()}
              canEdit={canEdit}
              onSaved={refresh}
              onClose={closePanel}
            />
          ) : null,
      }}
    >
      {error ? (
        <ListMessage tone="danger">{error}</ListMessage>
      ) : (
        (empty ?? (
          <DataGrid
            label={`Lessons on ${formatLongDate(day.date)}`}
            storageKey="timetable-cover"
            columns={columns}
            rows={rows}
            rowName={({ lesson }) => `${lesson.place}, ${periods.get(lesson.periodId)?.name ?? ""}`}
            openId={panel}
            onOpen={(id) => setPanel(id)}
            total={rows.length}
            noun={rows.length === 1 ? "lesson" : "lessons"}
            pending={loading}
            groupOf={({ lesson }) => {
              const slot = periods.get(lesson.periodId);
              return {
                key: lesson.periodId,
                label: slot ? `${slot.name} · ${timeRange(slot)}` : "",
              };
            }}
          />
        ))
      )}
    </RecordListLayout>
  );
}
