import { IconPencilRuler, IconSchool, Text, VisuallyHidden } from "@repo/ui";

import type { GridColumn } from "@/routes/_components/data-grid/grid-types";

import { markText } from "../../_lib/format";
import type { Mark, Paper } from "../../_lib/types";

/** What a student has in one subject: the marks, red when below the pass mark, or A for an absence. */
function MarkCell({ mark, passMarks }: { mark: Mark | undefined; passMarks: number }) {
  const text = markText(mark);
  if (text === "") return null;
  const failed = mark !== undefined && (mark.absent || (mark.marks ?? 0) < passMarks);
  return (
    <Text render={<span />} color={failed ? "danger" : "primary"}>
      {text}
      {/* Red is not the only sign: assistive technology is told as well. */}
      {failed ? (
        <VisuallyHidden>{mark?.absent ? " (absent)" : " (below the pass mark)"}</VisuallyHidden>
      ) : null}
    </Text>
  );
}

/** The column that says which section a student is in, which both sheets of students end with. */
export function sectionColumn<Row extends { sectionName: string | null }>(
  label: string,
): GridColumn<Row> {
  return {
    id: "section",
    label,
    icon: <IconSchool />,
    width: 110,
    tone: "secondary",
    render: (row) => row.sectionName ?? "",
  };
}

/** The column for one subject: the marks each student has in it, red below the pass mark. */
export function paperColumn<Row extends { marks: Record<string, Mark> }>(
  paper: Paper,
): GridColumn<Row> {
  return {
    id: `paper-${paper.id}`,
    label: `${paper.subjectName}, out of ${paper.maxMarks}`,
    icon: <IconPencilRuler />,
    width: 150,
    render: (row) => <MarkCell mark={row.marks[paper.id]} passMarks={paper.passMarks} />,
  };
}
