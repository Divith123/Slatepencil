import { useCallback, useRef, useState } from "react";

import { InlineBanner } from "@repo/ui";

import { ListMessage } from "@/routes/_components/lists/states/list-message";
import { EmptyList } from "@/routes/_components/lists/states/empty-list";
import { RecordListLayout, ViewName } from "@/routes/_components/records/layout/record-list-layout";
import { replaceSearchParams } from "@/lib/browser/search-params";
import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import { fetchPeriods } from "../../_lib/attendance-api";
import type { Periods, PeriodSlot } from "../../_lib/types";
import { useUnsavedPanel } from "../use-unsaved-panel";
import { PeriodRegisterPanel } from "./period-panel";
import { PeriodsTable } from "./periods-table";
import { formatLongDate } from "@/lib/time/dates";
import { DayControls } from "@/routes/_components/lists/controls/day-controls";

/** The lessons of a day, each with its own register to take. */
export function PeriodsView({ initial, canEdit }: { initial: Periods; canEdit: boolean }) {
  const terms = useTerms();
  const [periods, setPeriods] = useState(initial);
  const [error, setError] = useState<string | null>(null);
  const { open, setOpen, shown, setDirty, guarded, closePanel, confirm } =
    useUnsavedPanel<PeriodSlot>();
  const latest = useRef(0);

  const { slots, date, today } = periods;

  const load = useCallback(async (next: string) => {
    const ticket = ++latest.current;
    try {
      const loaded = await fetchPeriods(next);
      if (ticket !== latest.current) return;
      setPeriods(loaded);
      setError(null);
    } catch (failure) {
      if (ticket === latest.current) {
        setError(failure instanceof Error ? failure.message : "The lessons could not be loaded.");
      }
    }
  }, []);

  function goTo(next: string) {
    guarded(() => {
      setOpen(null);
      // The address follows the day, so a reload or a shared link opens the same one.
      replaceSearchParams({ date: next === today ? null : next });
      void load(next);
    });
  }

  return (
    <RecordListLayout
      empty={
        slots.length === 0 ? (
          <EmptyList
            mascot="penguin"
            title="No lessons this day"
            description={`The timetable holds no lessons on ${formatLongDate(date)}. Lessons appear here once the timetable has them.`}
            actions={[{ label: "Open the timetable", href: "/timetable" }]}
          />
        ) : undefined
      }
      lead={
        <>
          {!periods.workingDay ? (
            <div className={"slatepencil-px_3 slatepencil-pt_2"}>
              <InlineBanner placement="embedded" status="warning">
                {`${formatLongDate(date)} is not a working day for your ${lower(terms.institution.one)}.`}
              </InlineBanner>
            </div>
          ) : null}
        </>
      }
      viewBar={{
        "aria-label": "Lessons view",
        start: <ViewName name="Lessons" count={slots.length} />,
        end: <DayControls date={date} today={today} onChange={goTo} />,
      }}
      panel={{
        open: open !== null,
        label: "Lesson register",
        content: shown ? (
          <PeriodRegisterPanel
            key={`${shown.entryId}@${date}`}
            entryId={shown.entryId}
            date={date}
            canEdit={canEdit}
            onSaved={() => void load(date)}
            onDirtyChange={setDirty}
            onClose={closePanel}
          />
        ) : null,
      }}
      confirm={confirm}
    >
      {error ? (
        <ListMessage tone="danger">{error}</ListMessage>
      ) : (
        <PeriodsTable
          slots={slots}
          openId={open?.entryId ?? null}
          onOpen={(slot) => guarded(() => setOpen(slot))}
        />
      )}
    </RecordListLayout>
  );
}
