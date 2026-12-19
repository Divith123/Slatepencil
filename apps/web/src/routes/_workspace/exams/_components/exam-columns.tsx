import { useMemo } from "react";

import {
  IconAlignLeft,
  IconCalendar,
  IconFileCheck,
  IconFolder,
  IconSchool,
  IconTag,
  IconTask,
} from "@repo/ui";

import type { GridColumn } from "@/routes/_components/data-grid/grid-types";
import { useTerms } from "@/lib/institution/terms-context";
import { useFormatDate } from "@/lib/time/date-format-context";
import { updateExam } from "../_lib/exams-api";
import { SCALE_LABELS, progressText } from "../_lib/format";
import type { Exam } from "../_lib/types";
import { ExamStatusTag } from "./exam-tag";

/**
 * The columns of the exams table. The name and dates can be changed in place while the results
 * are a draft; the server refuses once they are published, and says so.
 */
export function useExamColumns(
  canEdit: boolean,
  onChanged: (exam: Exam) => void,
): GridColumn<Exam>[] {
  const formatDate = useFormatDate();
  const terms = useTerms();

  return useMemo(() => {
    const date = (id: "startDate" | "endDate", label: string): GridColumn<Exam> => ({
      id,
      label,
      icon: <IconCalendar />,
      width: 130,
      tone: "secondary",
      sortKey: id === "startDate" ? "start" : undefined,
      render: (row) => formatDate(row[id]),
      editor: canEdit
        ? {
            kind: "date",
            label,
            value: (row) => row[id],
            clearable: true,
            save: async (row, next) => onChanged(await updateExam(row.id, { [id]: next })),
          }
        : undefined,
    });

    return [
      {
        id: "name",
        label: terms.exam.one,
        icon: <IconAlignLeft />,
        width: 260,
        primary: true,
        sortKey: "name",
        render: (row) => row.name,
        editor: canEdit
          ? {
              kind: "text",
              label: `${terms.exam.one} name`,
              value: (row) => row.name,
              save: async (row, next) => onChanged(await updateExam(row.id, { name: next })),
            }
          : undefined,
      },
      {
        id: "class",
        label: terms.group.one,
        icon: <IconSchool />,
        width: 170,
        sortKey: "class",
        render: (row) => row.className,
      },
      {
        id: "year",
        label: terms.academicYear.one,
        icon: <IconFolder />,
        width: 120,
        tone: "secondary",
        render: (row) => row.yearName,
      },
      {
        id: "status",
        label: "Results",
        icon: <IconFileCheck />,
        width: 120,
        sortKey: "status",
        render: (row) => <ExamStatusTag status={row.status} />,
      },
      {
        id: "progress",
        label: "Marking",
        icon: <IconTask />,
        width: 160,
        tone: "secondary",
        render: (row) => progressText(row.progress),
      },
      date("startDate", "Starts"),
      date("endDate", "Ends"),
      {
        id: "scale",
        label: "Grading",
        icon: <IconTag />,
        width: 190,
        tone: "secondary",
        render: (row) => SCALE_LABELS[row.gradeScale],
      },
    ];
  }, [canEdit, onChanged, terms, formatDate]);
}
