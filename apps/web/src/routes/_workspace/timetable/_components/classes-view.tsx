import { useState } from "react";

import { IconSchool, InlineBanner, ViewBarPicker } from "@repo/ui";

import { ListMessage } from "@/routes/_components/lists/states/list-message";
import { EmptyList } from "@/routes/_components/lists/states/empty-list";
import { RecordListLayout, ViewName } from "@/routes/_components/records/layout/record-list-layout";
import { replaceSearchParams } from "@/lib/browser/search-params";
import { useLoadedList } from "@/lib/lists/loaded-list";
import { useRecordPanel } from "@/lib/lists/record-list";
import { fetchClassGrid } from "../_lib/timetable-api";
import { registerKey, type Register } from "../_lib/registers";
import {
  cellKey,
  DAY_LABELS,
  type DayId,
  type Entry,
  type RoomClash,
  type Setup,
} from "../_lib/types";
import { SlotPanel } from "./slot-panel";
import { TimetableGrid } from "./timetable-grid";
import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import type { Member } from "@/lib/directory/members";

interface Panel {
  day: DayId;
  periodId: string;
}

export function ClassesView({
  setup,
  registers,
  members,
  clashes,
  initialKey,
  initialEntries,
  canEdit,
}: {
  setup: Setup;
  registers: Register[];
  members: Member[];
  /** Rooms booked for two lessons at once, from before rooms were checked. */
  clashes: RoomClash[];
  initialKey: string | null;
  initialEntries: Entry[];
  canEdit: boolean;
}) {
  const terms = useTerms();
  const [chosenKey, setChosenKey] = useState(initialKey);
  const {
    items: entries,
    setItems: setEntries,
    error,
    load,
  } = useLoadedList(initialEntries, "The timetable could not be loaded.");
  const { panel, setPanel, shown, closePanel } = useRecordPanel<Panel>();

  const chosen = registers.find((item) => item.key === chosenKey) ?? null;
  const byCell = new Map(entries.map((entry) => [cellKey(entry.day, entry.periodId), entry]));
  const lessonPeriods = setup.periods.filter((item) => !item.isBreak).length;

  function choose(next: string) {
    const register = registers.find((item) => item.key === next);
    if (!register) return;
    setChosenKey(next);
    setPanel(null);
    replaceSearchParams({ class: register.classId, section: register.sectionId });
    void load(async () => (await fetchClassGrid(register)).entries);
  }

  const open = shown ? setup.periods.find((item) => item.id === shown.periodId) : undefined;
  const openEntry = shown ? byCell.get(cellKey(shown.day, shown.periodId)) : undefined;

  function put(entry: Entry) {
    setEntries((current) => [
      ...current.filter((item) => !(item.day === entry.day && item.periodId === entry.periodId)),
      entry,
    ]);
  }

  const empty =
    registers.length === 0 ? (
      <EmptyList
        mascot="crt"
        title={`No ${lower(terms.group.many)} yet`}
        description={`Add ${lower(terms.group.many)} first; each ${lower(terms.section.one)} gets a timetable of its own.`}
        actions={[{ label: `Go to ${lower(terms.group.many)}`, href: "/classes" }]}
      />
    ) : lessonPeriods === 0 ? (
      <EmptyList
        mascot="clockwork"
        title="Set up the day"
        description={
          canEdit
            ? `Say when the ${lower(terms.period.many)} and breaks fall, then build the week of each ${lower(terms.group.one)}.`
            : "The timetable appears here once the day has been set up."
        }
        actions={[
          canEdit && { label: `Set up ${lower(terms.period.many)}`, href: "/timetable/periods" },
        ]}
      />
    ) : undefined;

  return (
    <RecordListLayout
      empty={empty}
      lead={
        clashes.length > 0 ? (
          <div className={"slatepencil-px_3 slatepencil-pt_3"}>
            <InlineBanner status="warning" layout="compact">
              {`${clashes.length === 1 ? "A room is" : `${clashes.length} rooms are`} booked twice: ${clashes
                .map(
                  (clash) =>
                    `${clash.room} on ${DAY_LABELS[clash.day]}, ${clash.periodName} (${clash.places.join(", ")})`,
                )
                .join("; ")}. Change the room of one lesson to free it.`}
            </InlineBanner>
          </div>
        ) : undefined
      }
      viewBar={{
        "aria-label": "Timetable view",
        start: (
          <ViewName
            name="Timetable"
            count={`${entries.length} of ${lessonPeriods * setup.days.length} lessons set`}
          />
        ),
        end: chosen ? (
          <ViewBarPicker
            label={chosen.label}
            title={terms.group.one}
            icon={<IconSchool size="var(--t-icon-size-md)" />}
            options={registers.map((item) => ({ id: item.key, label: item.label }))}
            value={chosen.key}
            onValueChange={choose}
          />
        ) : undefined,
      }}
      panel={{
        open: panel !== null,
        label: "Lesson",
        content:
          chosen && shown && open ? (
            <SlotPanel
              key={`${registerKey(chosen)}:${cellKey(shown.day, shown.periodId)}`}
              place={chosen}
              label={chosen.label}
              day={shown.day}
              period={open}
              subjects={setup.subjects}
              members={members}
              entry={openEntry}
              canEdit={canEdit}
              onSaved={(entry) => {
                put(entry);
                setPanel(null);
              }}
              onCleared={() => {
                setEntries((current) =>
                  current.filter(
                    (item) => !(item.day === shown.day && item.periodId === shown.periodId),
                  ),
                );
                setPanel(null);
              }}
              onClose={closePanel}
            />
          ) : null,
      }}
    >
      {error ? (
        <ListMessage tone="danger">{error}</ListMessage>
      ) : (
        <TimetableGrid
          label={chosen ? `Timetable of ${chosen.label}` : "Timetable"}
          days={setup.days}
          periods={setup.periods}
          cellAt={(day, period) => {
            const entry = byCell.get(cellKey(day, period.id));
            if (!entry) return null;
            const detail = [entry.teacher?.name, entry.room].filter(Boolean).join(" · ");
            return { primary: entry.subject.name, secondary: detail || undefined };
          }}
          activeKey={panel ? cellKey(panel.day, panel.periodId) : null}
          onSelect={(day, period) => setPanel({ day, periodId: period.id })}
        />
      )}
    </RecordListLayout>
  );
}
