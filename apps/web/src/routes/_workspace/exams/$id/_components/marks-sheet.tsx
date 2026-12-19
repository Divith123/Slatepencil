import { useMemo } from "react";

import { IconAlignLeft, IconTag } from "@repo/ui";

import { DataGrid } from "@/routes/_components/data-grid/data-grid";
import type { GridColumn } from "@/routes/_components/data-grid/grid-types";
import { ListMessage } from "@/routes/_components/lists/states/list-message";
import { PersonName } from "@/routes/_components/records/record-table-parts";
import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import { fetchMarks, saveMark } from "../../_lib/exams-api";
import { markText } from "../../_lib/format";
import type { ExamDetail, Mark, Paper, SheetStudent } from "../../_lib/types";
import { useSheet } from "../../_lib/use-sheet";
import { paperColumn, sectionColumn } from "./mark-cell";
import { FilteredSheet, SheetPending } from "./sheet-bar";

/** What was typed into a cell, as the record will hold it once the server has accepted it. */
function markFrom(text: string): Mark | undefined {
  const value = text.trim();
  if (value === "") return undefined;
  return /^(a|ab|abs|absent)$/i.test(value)
    ? { marks: null, absent: true }
    : { marks: Number(value.replace(",", ".")), absent: false };
}

const average = (rows: readonly SheetStudent[], paperId: string): string => {
  const given = rows.flatMap((row) => {
    const mark = row.marks[paperId];
    return mark && !mark.absent && mark.marks !== null ? [mark.marks] : [];
  });
  return given.length === 0
    ? ""
    : `Average ${Number((given.reduce((a, b) => a + b, 0) / given.length).toFixed(1))}`;
};

/**
 * The marks sheet: a student on each row and a subject in each column. Type a number, or A for an
 * absence, and press Enter to go down the column or Tab to go across; each mark is saved as it is
 * entered, and the server says at once if one is not allowed. Once the results are published the
 * sheet can be read but not changed.
 */
export function MarksSheetView({
  exam,
  editable,
  onChanged,
}: {
  exam: ExamDetail;
  editable: boolean;
  onChanged: () => void;
}) {
  const terms = useTerms();
  const {
    sheet,
    set: setSheet,
    error,
  } = useSheet(fetchMarks, exam.id, "The marks could not be loaded.");

  const students = useMemo(() => sheet?.students ?? [], [sheet]);

  const columns = useMemo<GridColumn<SheetStudent>[]>(() => {
    function record(studentId: string, paperId: string, mark: Mark | undefined) {
      setSheet((previous) =>
        previous
          ? {
              ...previous,
              students: previous.students.map((student) => {
                if (student.id !== studentId) return student;
                const others = Object.entries(student.marks).filter(([id]) => id !== paperId);
                return {
                  ...student,
                  marks: Object.fromEntries(mark ? [...others, [paperId, mark]] : others),
                };
              }),
            }
          : previous,
      );
    }
    const subject = (paper: Paper): GridColumn<SheetStudent> => ({
      ...paperColumn<SheetStudent>(paper),
      total: (rows) => average(rows, paper.id),
      editor: editable
        ? {
            kind: "text",
            label: `${paper.subjectName} marks`,
            clearable: true,
            value: (row) => markText(row.marks[paper.id]),
            save: async (row, next) => {
              await saveMark(exam.id, row.id, paper.id, next);
              record(row.id, paper.id, markFrom(next));
              onChanged();
            },
          }
        : undefined,
    });

    return [
      {
        id: "name",
        label: terms.person.one,
        icon: <IconAlignLeft />,
        width: 200,
        primary: true,
        render: (row) => <PersonName id={row.id} name={row.name} />,
      },
      // The marks come straight after the name: on a phone they are what the sheet is for.
      ...(sheet?.papers ?? []).map(subject),
      {
        id: "number",
        label: terms.idNumber,
        icon: <IconTag />,
        width: 130,
        tone: "secondary",
        render: (row) => row.admissionNumber ?? "",
      },
      sectionColumn(terms.section.one),
    ];
  }, [editable, exam.id, onChanged, setSheet, sheet?.papers, terms]);

  if (!sheet) return <SheetPending error={error} />;
  if (sheet.papers.length === 0) {
    return (
      <ListMessage>
        Add the {lower(terms.subject.many)} that were examined, on the {terms.subject.many} tab,
        then enter the marks here.
      </ListMessage>
    );
  }
  if (students.length === 0) {
    return <ListMessage>There are no {lower(terms.person.many)} in this group yet.</ListMessage>;
  }

  return (
    <FilteredSheet rows={students}>
      {(shown) => (
        <DataGrid
          label={`${exam.name} marks`}
          storageKey={`exam-marks-${exam.id}`}
          columns={columns}
          rows={shown}
          rowName={(row) => row.name}
          total={shown.length}
          noun={lower(shown.length === 1 ? terms.person.one : terms.person.many)}
        />
      )}
    </FilteredSheet>
  );
}
