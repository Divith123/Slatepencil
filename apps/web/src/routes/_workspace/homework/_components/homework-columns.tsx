import { useMemo } from "react";

import { IconAlignLeft, IconCalendar, IconContacts, IconSchool, IconTag, IconTask } from "@repo/ui";

import type { GridColumn } from "@/routes/_components/data-grid/grid-types";
import { useTerms } from "@/lib/institution/terms-context";
import { useFormatDate } from "@/lib/time/date-format-context";
import { updateHomework } from "../_lib/homework-api";
import { progressText } from "../_lib/format";
import type { Homework } from "../_lib/types";

/**
 * The columns of the assignments table. The title and the day it is due can be changed in place;
 * the server re-derives what is late and missing from the day, so a corrected day is honest at
 * once. Whether the viewer may change these is theirs and the server's to agree on.
 */
export function useHomeworkColumns(
  canEdit: boolean,
  onChanged: (homework: Homework) => void,
): GridColumn<Homework>[] {
  const formatDate = useFormatDate();
  const terms = useTerms();

  return useMemo(
    () => [
      {
        id: "title",
        label: "Assignment",
        icon: <IconAlignLeft />,
        width: 260,
        primary: true,
        render: (row) => row.title,
        editor: canEdit
          ? {
              kind: "text",
              label: "Assignment title",
              value: (row) => row.title,
              save: async (row, next) => onChanged(await updateHomework(row.id, { title: next })),
            }
          : undefined,
      },
      {
        id: "place",
        label: `${terms.group.one} and ${terms.subject.one}`,
        icon: <IconSchool />,
        width: 210,
        render: (row) => (row.section ? `${row.class.name} ${row.section.name}` : row.class.name),
      },
      {
        id: "subject",
        label: terms.subject.one,
        icon: <IconTag />,
        width: 140,
        tone: "secondary",
        render: (row) => row.subject.name,
      },
      {
        id: "dueOn",
        label: "Due",
        icon: <IconCalendar />,
        width: 130,
        render: (row) => formatDate(row.dueOn),
        editor: canEdit
          ? {
              kind: "date",
              label: "Due on",
              value: (row) => row.dueOn,
              // The day cannot be taken away; the server says if a new one is wrong.
              save: async (row, next) => {
                if (next) onChanged(await updateHomework(row.id, { dueOn: next }));
              },
            }
          : undefined,
      },
      {
        id: "progress",
        label: "Handed in",
        icon: <IconTask />,
        width: 220,
        tone: "secondary",
        render: (row) => progressText(row.progress),
      },
      {
        id: "assignedBy",
        label: "Set by",
        icon: <IconContacts />,
        width: 160,
        tone: "secondary",
        render: (row) => row.assignedByName,
      },
    ],
    [canEdit, onChanged, formatDate, terms],
  );
}
