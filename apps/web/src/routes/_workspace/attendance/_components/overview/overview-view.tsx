import { useCallback, useRef, useState } from "react";

import { InlineBanner } from "@repo/ui";

import { ListMessage } from "@/routes/_components/lists/states/list-message";
import { EmptyList } from "@/routes/_components/lists/states/empty-list";
import { RecordListLayout, ViewName } from "@/routes/_components/records/layout/record-list-layout";
import { StatStrip } from "@/routes/_components/lists/controls/stat-strip";
import { replaceSearchParams } from "@/lib/browser/search-params";
import { counted, lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import { fetchOverview, fetchPosting } from "../../_lib/attendance-api";
import type { Overview, OverviewRow, Posting } from "../../_lib/types";
import { useUnsavedPanel } from "../use-unsaved-panel";
import { OverviewTable } from "./overview-table";
import { RegisterPanel } from "../register/register-panel";
import { formatLongDate } from "@/lib/time/dates";
import { DayControls } from "@/routes/_components/lists/controls/day-controls";

export function OverviewView({
  initial,
  posting: initialPosting,
  canEdit,
}: {
  initial: Overview;
  posting: Posting | null;
  canEdit: boolean;
}) {
  const terms = useTerms();
  const [overview, setOverview] = useState(initial);
  const [posting, setPosting] = useState(initialPosting);
  const [error, setError] = useState<string | null>(null);
  const { open, setOpen, shown, setDirty, guarded, closePanel, confirm } =
    useUnsavedPanel<OverviewRow>();
  const latest = useRef(0);

  const { rows, date, today } = overview;

  const load = useCallback(async (next: string) => {
    const ticket = ++latest.current;
    try {
      // The posting window moves whenever a register is taken, so both are refetched together.
      const [loaded, freshPosting] = await Promise.all([fetchOverview(next), fetchPosting()]);
      if (ticket !== latest.current) return;
      setOverview(loaded);
      setPosting(freshPosting);
      setError(null);
    } catch (failure) {
      if (ticket === latest.current) {
        setError(failure instanceof Error ? failure.message : "The registers could not be loaded.");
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

  const totals = rows.reduce(
    (sum, row) => ({
      students: sum.students + row.students,
      marked: sum.marked + row.marked,
      present: sum.present + row.present,
      late: sum.late + row.late,
      absent: sum.absent + row.absent,
      leave: sum.leave + row.leave,
    }),
    { students: 0, marked: 0, present: 0, late: 0, absent: 0, leave: 0 },
  );

  return (
    <RecordListLayout
      empty={
        rows.length === 0 ? (
          <EmptyList
            mascot="penguin"
            title="No registers yet"
            description={`Add ${lower(terms.group.many)} and ${lower(terms.person.many)} first. Each ${lower(terms.section.one)} gets its own register.`}
            actions={[{ label: `Go to ${lower(terms.group.many)}`, href: "/classes" }]}
          />
        ) : undefined
      }
      lead={
        <>
          <StatStrip
            stats={[
              {
                label: "Present",
                value: String(totals.present + totals.late),
                hint: totals.late > 0 ? `${totals.late} of them late` : "None late",
              },
              { label: "Absent", value: String(totals.absent) },
              { label: "On leave", value: String(totals.leave) },
              {
                label: "Not marked",
                value: String(totals.students - totals.marked),
                hint: `of ${counted(totals.students, terms.person)}`,
              },
            ]}
          />
          {!overview.workingDay ? (
            <div className={"slatepencil-px_3 slatepencil-pt_2"}>
              <InlineBanner placement="embedded" status="warning">
                {`${formatLongDate(date)} is not a working day for your ${lower(terms.institution.one)}.`}
              </InlineBanner>
            </div>
          ) : null}
          {posting && posting.missingTotal > 0 ? (
            <div className={"slatepencil-px_3 slatepencil-pt_2"}>
              <InlineBanner placement="embedded" status="warning">
                {`${posting.missingTotal} ${posting.missingTotal === 1 ? "register is" : "registers are"} still missing from the last ${posting.days} working days, the oldest on ${formatLongDate(posting.missing.at(-1)?.date ?? posting.from ?? posting.today)}.`}
              </InlineBanner>
            </div>
          ) : null}
          {posting && posting.partialTotal > 0 ? (
            <div className={"slatepencil-px_3 slatepencil-pt_2"}>
              <InlineBanner placement="embedded" status="warning">
                {`${posting.partialTotal} ${posting.partialTotal === 1 ? "register was" : "registers were"} taken but left ${lower(terms.person.many)} unmarked, the oldest on ${formatLongDate(posting.partial.at(-1)?.date ?? posting.from ?? posting.today)}.`}
              </InlineBanner>
            </div>
          ) : null}
        </>
      }
      viewBar={{
        "aria-label": "Registers view",
        start: <ViewName name="All registers" count={rows.length} />,
        end: <DayControls date={date} today={today} onChange={goTo} />,
      }}
      panel={{
        open: open !== null,
        label: "Register",
        content: shown ? (
          <RegisterPanel
            key={`${shown.key}@${date}`}
            place={{ classId: shown.classId, sectionId: shown.sectionId, date }}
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
        <OverviewTable
          rows={rows}
          openKey={open?.key ?? null}
          onOpen={(row) => guarded(() => setOpen(row))}
        />
      )}
    </RecordListLayout>
  );
}
