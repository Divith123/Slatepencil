import { EmptyList } from "@/routes/_components/lists/states/empty-list";
import {
  NewRecordButton,
  RecordListLayout,
  ViewName,
} from "@/routes/_components/records/layout/record-list-layout";
import { useRemoval } from "@/routes/_components/records/use-removal";
import { useRecordPanel, useRecords } from "@/lib/lists/record-list";
import { removePeriod } from "../../_lib/timetable-api";
import type { Period } from "../../_lib/types";
import type { DayPlanStart } from "@/lib/time/day-plan";
import { DayPlanPanel } from "./day-plan-panel";
import { NewPeriodPanel } from "./new-period-panel";
import { PeriodPanel } from "./period-panel";
import { PeriodsTable } from "./periods-table";
import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";

type Panel = { kind: "record"; id: string } | { kind: "new" } | { kind: "plan" };

const byStart = (a: Period, b: Period) => a.startTime.localeCompare(b.startTime);

export function PeriodsView({
  initial,
  day,
  canEdit,
  canDelete,
}: {
  initial: Period[];
  /** Where "Set up the day" starts from. */
  day: DayPlanStart;
  canEdit: boolean;
  canDelete: boolean;
}) {
  const terms = useTerms();
  const records = useRecords(initial);
  const periods = records.items;
  const { panel, setPanel, shown, closePanel } = useRecordPanel<Panel>();
  const removal = useRemoval<Period>({
    remove: (item) => removePeriod(item.id),
    onRemoved: (item) => {
      records.drop(item.id);
      if (panel?.kind === "record" && panel.id === item.id) setPanel(null);
    },
  });

  const sorted = periods.toSorted(byStart);
  const open = shown?.kind === "record" ? periods.find((item) => item.id === shown.id) : undefined;

  return (
    <RecordListLayout
      actions={
        canEdit ? (
          <NewRecordButton
            label={`New ${lower(terms.period.one)}`}
            onClick={() => setPanel({ kind: "new" })}
          />
        ) : undefined
      }
      empty={
        periods.length === 0 ? (
          <EmptyList
            mascot="clockwork"
            title={`No ${lower(terms.period.many)} yet`}
            description={
              canEdit
                ? `Lay out the day in one go, or add ${lower(terms.period.many)} and breaks one by one.`
                : "The day appears here once it has been set up."
            }
            actions={[
              canEdit && { label: "Set up the day", onClick: () => setPanel({ kind: "plan" }) },
              canEdit && { label: "Add one", onClick: () => setPanel({ kind: "new" }) },
            ]}
          />
        ) : undefined
      }
      viewBar={{
        "aria-label": `${terms.period.many} view`,
        start: <ViewName name="The day" count={periods.length} />,
      }}
      panel={{
        open: panel !== null,
        label:
          shown?.kind === "plan"
            ? "Set up the day"
            : shown?.kind === "new"
              ? `New ${lower(terms.period.one)}`
              : terms.period.one,
        content:
          shown?.kind === "plan" ? (
            <DayPlanPanel
              initial={day}
              onClose={closePanel}
              onCreated={(created) => {
                records.setItems(created);
                setPanel(null);
              }}
            />
          ) : shown?.kind === "new" ? (
            <NewPeriodPanel
              onClose={closePanel}
              onCreated={(created) => {
                records.add([created]);
                setPanel({ kind: "record", id: created.id });
              }}
            />
          ) : open ? (
            <PeriodPanel
              key={open.id}
              period={open}
              canEdit={canEdit}
              canDelete={canDelete}
              onChanged={records.replace}
              onDelete={() => removal.ask(open)}
              onClose={closePanel}
            />
          ) : null,
      }}
      confirm={removal.dialog(
        `Remove ${lower(terms.period.one)}`,
        (item) =>
          `${item.name} will be removed from the day.${
            item.lessons > 0
              ? ` The ${item.lessons} ${item.lessons === 1 ? "lesson" : "lessons"} set in it will be removed too.`
              : ""
          }`,
      )}
    >
      <PeriodsTable
        periods={sorted}
        openId={panel?.kind === "record" ? panel.id : null}
        onOpen={(id) => setPanel({ kind: "record", id })}
        onAdd={canEdit ? () => setPanel({ kind: "new" }) : undefined}
      />
    </RecordListLayout>
  );
}
