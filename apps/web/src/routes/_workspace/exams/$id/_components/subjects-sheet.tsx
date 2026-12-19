import { useEffect, useMemo, useState } from "react";
import { Link } from "@/lib/nav";

import {
  Button,
  Dropdown,
  IconAlignLeft,
  IconCalendar,
  IconPlus,
  IconTask,
  IconTag,
  ViewBar,
} from "@repo/ui";

import { ConfirmDialog } from "@/routes/_components/dialogs/confirm-dialog";
import { DataGrid } from "@/routes/_components/data-grid/data-grid";
import type { GridColumn } from "@/routes/_components/data-grid/grid-types";
import { ListMessage } from "@/routes/_components/lists/states/list-message";
import { ViewName } from "@/routes/_components/records/layout/record-list-layout";
import { SelectionBar } from "@/routes/_components/lists/controls/selection-bar";
import { useFailureToast } from "@/lib/ui/failure-toast";
import { lower } from "@/lib/institution/terms";
import { useSelection } from "@/lib/lists/record-list";
import { useTerms } from "@/lib/institution/terms-context";
import { useFormatDate } from "@/lib/time/date-format-context";
import { fetchSubjects } from "../../_lib/exams-api";
import type { ExamRecord } from "../../_lib/use-exam";
import type { ExamDetail, Paper, SubjectChoice } from "../../_lib/types";
import { useBusy } from "@/lib/ui/busy";

/** A whole number typed into a cell, or why it is not one. */
function wholeNumber(text: string, what: string): number {
  const count = Number(text);
  if (!Number.isInteger(count)) throw new Error(`${what} is a whole number.`);
  return count;
}

/**
 * What was examined: a row for each subject, with the marks it is out of, the mark that passes it
 * and the day it was sat. Changes are made in place, and only while the results are a draft.
 */
export function SubjectsSheetView({
  exam,
  record,
  editable,
}: {
  exam: ExamDetail;
  record: ExamRecord;
  editable: boolean;
}) {
  const formatDate = useFormatDate();
  const terms = useTerms();
  const fail = useFailureToast();
  const selection = useSelection();
  const [choices, setChoices] = useState<SubjectChoice[] | null>(null);
  const [asking, setAsking] = useState<string[] | null>(null);
  const [busy, runBusy] = useBusy();
  const subject = lower(terms.subject.one);
  const subjects = lower(terms.subject.many);

  useEffect(() => {
    if (!editable) return;
    let current = true;
    fetchSubjects()
      .then((loaded) => {
        if (current) setChoices(loaded);
      })
      .catch(() => undefined);
    return () => {
      current = false;
    };
  }, [editable]);

  const columns = useMemo<GridColumn<Paper>[]>(() => {
    const number = (
      id: "maxMarks" | "passMarks",
      label: string,
      what: string,
    ): GridColumn<Paper> => ({
      id,
      label,
      icon: <IconTask />,
      width: 150,
      render: (row) => row[id],
      editor: editable
        ? {
            kind: "text",
            label,
            value: (row) => String(row[id]),
            save: (row, next) => record.changePaper(row.id, { [id]: wholeNumber(next, what) }),
          }
        : undefined,
    });
    return [
      {
        id: "subject",
        label: terms.subject.one,
        icon: <IconAlignLeft />,
        width: 260,
        primary: true,
        render: (row) => row.subjectName,
      },
      {
        id: "code",
        label: "Code",
        icon: <IconTag />,
        width: 110,
        tone: "secondary",
        render: (row) => row.subjectCode,
      },
      number("maxMarks", "Marks available", "The marks available"),
      number("passMarks", "Pass mark", "The pass mark"),
      {
        id: "date",
        label: "Date",
        icon: <IconCalendar />,
        width: 130,
        tone: "secondary",
        render: (row) => formatDate(row.examDate),
        editor: editable
          ? {
              kind: "date",
              label: "Date",
              value: (row) => row.examDate,
              clearable: true,
              save: (row, next) => record.changePaper(row.id, { examDate: next }),
            }
          : undefined,
      },
    ];
  }, [editable, record, terms.subject.one, formatDate]);

  const taken = new Set(exam.papers.map((paper) => paper.subjectId));
  const remaining = (choices ?? []).filter((choice) => !taken.has(choice.id));
  const picked = selection.of(exam.papers.map((paper) => paper.id));

  async function add(choice: SubjectChoice) {
    try {
      await record.addPaper({ subjectId: choice.id });
    } catch (failure) {
      fail(failure);
    }
  }

  async function remove() {
    if (!asking) return;
    await runBusy(async () => {
      try {
        await record.removePapers(asking);
        selection.remove(asking);
        setAsking(null);
      } catch (failure) {
        fail(failure);
      }
    });
  }

  return (
    <>
      <ViewBar
        aria-label={`${terms.subject.many} in this ${lower(terms.exam.one)}`}
        start={<ViewName name={terms.subject.many} count={exam.papers.length} />}
        end={
          editable ? (
            <Dropdown.Root type="menu">
              <Dropdown.Trigger
                render={
                  <Button size="sm" startIcon={<IconPlus size="var(--t-icon-size-sm)" />}>
                    Add a {subject}
                  </Button>
                }
              />
              <Dropdown.Content align="end">
                <Dropdown.Section overflow="scroll">
                  {remaining.map((choice) => (
                    <Dropdown.ActionItem key={choice.id} onClick={() => void add(choice)}>
                      {choice.name}
                    </Dropdown.ActionItem>
                  ))}
                </Dropdown.Section>
                {remaining.length === 0 ? (
                  <Dropdown.Empty>
                    {choices === null
                      ? "Loading"
                      : choices.length === 0
                        ? `No ${subjects} are set up yet`
                        : `Every ${subject} is already here`}
                  </Dropdown.Empty>
                ) : null}
              </Dropdown.Content>
            </Dropdown.Root>
          ) : undefined
        }
      />
      {exam.papers.length === 0 ? (
        <ListMessage>
          No {subjects} yet. {editable ? `Add the ${subjects} that were examined.` : ""}
          {editable && choices?.length === 0 ? (
            <>
              {" "}
              <Link href="/timetable">Set up your {subjects}</Link> first.
            </>
          ) : null}
        </ListMessage>
      ) : (
        <DataGrid
          label={`${exam.name} ${subjects}`}
          storageKey="exam-subjects"
          columns={columns}
          rows={exam.papers}
          rowName={(row) => row.subjectName}
          selection={editable ? picked : undefined}
          selectLabel={`Select all ${subjects}`}
          total={exam.papers.length}
          noun={exam.papers.length === 1 ? subject : subjects}
        />
      )}
      <SelectionBar
        count={picked.chosen.length}
        label={`Selected ${subjects}`}
        onDelete={editable ? () => setAsking(picked.chosen) : undefined}
        onClear={selection.clear}
      />
      <ConfirmDialog
        open={asking !== null}
        title={`Remove ${asking?.length === 1 ? `this ${subject}` : `these ${subjects}`}?`}
        body={`Every mark entered for ${asking?.length === 1 ? "it" : "them"} in this ${lower(terms.exam.one)} will be deleted too.`}
        confirmLabel="Remove"
        tone="danger"
        busy={busy}
        onCancel={() => setAsking(null)}
        onConfirm={() => void remove()}
      />
    </>
  );
}
