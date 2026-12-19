import { useState } from "react";

import { ViewBarPicker, IconUser } from "@repo/ui";

import { ListMessage } from "@/routes/_components/lists/states/list-message";
import { replaceSearchParams } from "@/lib/browser/search-params";
import { useLoadedList } from "@/lib/lists/loaded-list";
import { EmptyList } from "@/routes/_components/lists/states/empty-list";
import { RecordListLayout, ViewName } from "@/routes/_components/records/layout/record-list-layout";
import { StatStrip } from "@/routes/_components/lists/controls/stat-strip";
import { fetchTeacherGrid } from "../../_lib/timetable-api";
import { cellKey, placeName, type Setup, type Teacher, type TeacherEntry } from "../../_lib/types";
import { TimetableGrid } from "../../_components/timetable-grid";
import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";

/** Any one person's week across every class: where they are in each period, and when they are free. */
export function TeachersView({
  setup,
  teachers,
  initialId,
  initialEntries,
}: {
  setup: Setup;
  teachers: Teacher[];
  initialId: string | null;
  initialEntries: TeacherEntry[];
}) {
  const terms = useTerms();
  const [chosenId, setChosenId] = useState(initialId);
  const {
    items: entries,
    error,
    load,
  } = useLoadedList(initialEntries, "The timetable could not be loaded.");

  const chosen = teachers.find((item) => item.id === chosenId) ?? null;
  const byCell = new Map(entries.map((entry) => [cellKey(entry.day, entry.periodId), entry]));
  const slots = setup.periods.filter((item) => !item.isBreak).length * setup.days.length;
  const subjects = new Set(entries.map((entry) => entry.subject.id)).size;
  const classes = new Set(entries.map((entry) => placeName(entry))).size;

  function choose(next: string) {
    setChosenId(next);
    replaceSearchParams({ teacher: next });
    void load(async () => (await fetchTeacherGrid(next)).entries);
  }

  return (
    <RecordListLayout
      empty={
        teachers.length === 0 || slots === 0 ? (
          <EmptyList
            mascot={slots === 0 ? "clockwork" : "glasses"}
            title={slots === 0 ? "Set up the day" : `No ${lower(terms.staff.many)} yet`}
            description={
              slots === 0
                ? `The week of each ${lower(terms.staff.one)} appears once ${lower(terms.period.many)} are set and lessons given out.`
                : `Invite your team, then give them lessons in the ${lower(terms.group.one)} timetables.`
            }
          />
        ) : undefined
      }
      lead={
        <StatStrip
          stats={[
            { label: "Lessons a week", value: String(entries.length) },
            {
              label: `Free ${lower(terms.period.many)}`,
              value: String(Math.max(0, slots - entries.length)),
            },
            { label: terms.subject.many, value: String(subjects) },
            { label: terms.group.many, value: String(classes) },
          ]}
        />
      }
      viewBar={{
        "aria-label": `${terms.staff.one} timetable view`,
        start: <ViewName name={terms.staff.many} count={teachers.length} />,
        end: chosen ? (
          <ViewBarPicker
            label={chosen.name}
            title={terms.staff.one}
            icon={<IconUser size="var(--t-icon-size-md)" />}
            options={teachers.map((item) => ({
              id: item.id,
              label: `${item.name} · ${item.lessons === 1 ? "1 lesson" : `${item.lessons} lessons`}`,
            }))}
            value={chosen.id}
            onValueChange={choose}
          />
        ) : undefined,
      }}
      panel={{ open: false, label: "Lesson", content: null }}
    >
      {error ? (
        <ListMessage tone="danger">{error}</ListMessage>
      ) : (
        <TimetableGrid
          label={chosen ? `Timetable of ${chosen.name}` : "Timetable"}
          days={setup.days}
          periods={setup.periods}
          cellAt={(day, period) => {
            const entry = byCell.get(cellKey(day, period.id));
            if (!entry) return null;
            return {
              primary: entry.subject.name,
              secondary: [placeName(entry), entry.room].filter(Boolean).join(" · "),
            };
          }}
        />
      )}
    </RecordListLayout>
  );
}
