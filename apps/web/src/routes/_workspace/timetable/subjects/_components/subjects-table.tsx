import { useMemo } from "react";

import { Icon123, IconSchedule } from "@repo/ui";

import { DataGrid } from "@/routes/_components/data-grid/data-grid";
import { namedColumn } from "@/routes/_components/data-grid/columns/student-columns";
import type { GridColumn } from "@/routes/_components/data-grid/grid-types";
import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import type { Subject } from "../../_lib/types";

/** What is taught: each subject (or course, or module), its short code and how many lessons give it. */
export function SubjectsTable({
  subjects,
  openId,
  onOpen,
  onAdd,
}: {
  subjects: Subject[];
  openId: string | null;
  onOpen: (id: string) => void;
  onAdd?: () => void;
}) {
  const terms = useTerms();
  const columns = useMemo<GridColumn<Subject>[]>(
    () => [
      namedColumn<Subject>(280),
      {
        id: "code",
        label: "Code",
        icon: <Icon123 />,
        width: 130,
        tone: "secondary",
        render: (item) => item.code,
      },
      {
        id: "lessons",
        label: "Lessons",
        icon: <IconSchedule />,
        width: 130,
        tone: "secondary",
        render: (item) => (item.lessons > 0 ? item.lessons : ""),
      },
    ],
    [],
  );

  return (
    <DataGrid
      label={terms.subject.many}
      storageKey="timetable-subjects"
      columns={columns}
      rows={subjects}
      rowName={(item) => item.name}
      openId={openId}
      onOpen={onOpen}
      total={subjects.length}
      noun={lower(terms.subject.many)}
      onAdd={onAdd}
    />
  );
}
