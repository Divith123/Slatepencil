import { useMemo, useState } from "react";

import { Button, IconAlignLeft, IconCalendar, IconPlus, IconTag, ViewBar } from "@repo/ui";

import { ConfirmDialog } from "@/routes/_components/dialogs/confirm-dialog";
import { DataGrid } from "@/routes/_components/data-grid/data-grid";
import type { GridColumn } from "@/routes/_components/data-grid/grid-types";
import { ListMessage } from "@/routes/_components/lists/states/list-message";
import { ViewName } from "@/routes/_components/records/layout/record-list-layout";
import { SelectionBar } from "@/routes/_components/lists/controls/selection-bar";
import { useFailureToast } from "@/lib/ui/failure-toast";
import { useSelection } from "@/lib/lists/record-list";
import { useFormatDate } from "@/lib/time/date-format-context";
import { TERM_LABELS, TERM_OPTIONS } from "../../_lib/format";
import { nextTerm } from "../../_lib/terms";
import { isLocked, type Term, type TermStatus } from "../../_lib/types";
import type { YearRecord } from "../../_lib/use-year";
import { useBusy } from "@/lib/ui/busy";
import { lower } from "@/lib/institution/terms";
import { usePhrase, useTerms } from "@/lib/institution/terms-context";

/**
 * The terms (or semesters) the year is divided into. Adding one offers the stretch that follows
 * the last, about three months long; the name and dates are then changed in place. Nothing can
 * change once the year is closed.
 */
export function TermsSheet({ record }: { record: YearRecord }) {
  const formatDate = useFormatDate();
  const { year } = record;
  const fail = useFailureToast();
  const terms = useTerms();
  const say = usePhrase();
  const selection = useSelection();
  const [asking, setAsking] = useState<string[] | null>(null);
  const [busy, runBusy] = useBusy();
  const editable = !isLocked(year) && year.status !== "archived";

  const columns = useMemo<GridColumn<Term>[]>(() => {
    const date = (id: "startDate" | "endDate", label: string): GridColumn<Term> => ({
      id,
      label,
      icon: <IconCalendar />,
      width: 140,
      tone: "secondary",
      render: (row) => formatDate(row[id]),
      editor: editable
        ? {
            kind: "date",
            label,
            value: (row) => row[id],
            save: async (row, next) => {
              if (next) await record.changeTerm(row.id, { [id]: next });
            },
          }
        : undefined,
    });
    return [
      {
        id: "name",
        label: "Term",
        icon: <IconAlignLeft />,
        width: 220,
        primary: true,
        render: (row) => row.name,
        editor: editable
          ? {
              kind: "text",
              label: `${terms.term.one} name`,
              value: (row) => row.name,
              save: (row, next) => record.changeTerm(row.id, { name: next }),
            }
          : undefined,
      },
      date("startDate", "Starts"),
      date("endDate", "Ends"),
      {
        id: "status",
        label: "Status",
        icon: <IconTag />,
        width: 140,
        render: (row) => TERM_LABELS[row.status],
        editor: editable
          ? {
              kind: "select",
              label: `${terms.term.one} status`,
              value: (row) => row.status,
              options: () => TERM_OPTIONS,
              save: async (row, next) => {
                if (next) await record.changeTerm(row.id, { status: next as TermStatus });
              },
            }
          : undefined,
      },
    ];
  }, [editable, record, terms, formatDate]);

  async function add() {
    const draft = nextTerm(year, year.periods, terms.term.one);
    if (!draft)
      return fail(
        new Error(say("The year is already full of {term.many}. Shorten one to make room.")),
      );
    try {
      await record.addTerm(draft);
    } catch (failure) {
      fail(failure);
    }
  }

  async function remove() {
    if (!asking) return;
    await runBusy(async () => {
      try {
        await record.removeTerms(asking);
        selection.remove(asking);
        setAsking(null);
      } catch (failure) {
        fail(failure);
      }
    });
  }

  const picked = selection.of(year.periods.map((term) => term.id));
  return (
    <>
      <ViewBar
        aria-label="Terms of this year"
        start={<ViewName name="Terms" count={year.periods.length} />}
        end={
          editable ? (
            <Button
              size="sm"
              startIcon={<IconPlus size="var(--t-icon-size-sm)" />}
              onClick={() => void add()}
            >
              {say("Add {a term}")}
            </Button>
          ) : undefined
        }
      />
      {year.periods.length === 0 ? (
        <ListMessage>
          {say(
            "No {term.many} yet. {Term.many} are optional; with them, {a reportCard} can be made for one {term} at a time.",
          )}
        </ListMessage>
      ) : (
        <DataGrid
          label={`${year.name} ${lower(terms.term.many)}`}
          storageKey="academic-terms"
          columns={columns}
          rows={year.periods}
          rowName={(row) => row.name}
          selection={editable ? picked : undefined}
          selectLabel={`Select all ${lower(terms.term.many)}`}
          total={year.periods.length}
          noun={lower(year.periods.length === 1 ? terms.term.one : terms.term.many)}
        />
      )}
      <SelectionBar
        count={picked.chosen.length}
        label={`Selected ${lower(terms.term.many)}`}
        onDelete={editable ? () => setAsking(picked.chosen) : undefined}
        onClear={selection.clear}
      />
      <ConfirmDialog
        open={asking !== null}
        title={say(asking?.length === 1 ? "Delete this {term}?" : "Delete these {term.many}?")}
        body={say(
          "{ReportCard.many} already made for {a term} are kept in the year, but can no longer be picked by {term}.",
        )}
        confirmLabel="Delete"
        tone="danger"
        busy={busy}
        onCancel={() => setAsking(null)}
        onConfirm={() => void remove()}
      />
    </>
  );
}
