import { useMemo } from "react";

import type { PaperDrawSummaryDto } from "@/lib/domain/questions";
import {
  IconCalendar,
  IconFile,
  IconLayers,
  IconNumber9,
  IconUser,
  OverflowingTextWithTooltip,
  Tag,
} from "@repo/ui";

import type { GridColumn } from "@/routes/_components/data-grid/grid-types";
import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import { relativeTime } from "@/lib/time/dates";
import { marksDiffer } from "../../_lib/format";
import { plural } from "@/lib/format/plural";
import { subjectColumn } from "../grid-columns";

export function usePaperColumns(): GridColumn<PaperDrawSummaryDto>[] {
  const terms = useTerms();
  return useMemo(
    () => [
      {
        id: "name",
        label: "Paper",
        icon: <IconFile />,
        width: 260,
        primary: true,
        render: (row) => <OverflowingTextWithTooltip text={row.name} />,
      },
      subjectColumn(terms.subject.one),
      {
        id: "blueprint",
        label: "Blueprint",
        icon: <IconLayers />,
        width: 200,
        tone: "secondary",
        render: (row) => <OverflowingTextWithTooltip text={row.blueprintName} />,
      },
      {
        id: "size",
        label: "Questions",
        icon: <IconNumber9 />,
        width: 150,
        tone: "secondary",
        render: (row) =>
          `${plural(row.questionCount, "question")}, ${plural(row.totalMarks, "mark")}`,
      },
      {
        id: "exam",
        label: `For ${lower(terms.exam.one)}`,
        icon: <IconCalendar />,
        width: 260,
        render: (row) =>
          row.exam === null ? (
            <Tag color="gray">Not linked</Tag>
          ) : (
            <span className={"slatepencil-d_inline-flex slatepencil-ai_center slatepencil-gap_2"}>
              {`${row.exam.examName}, ${row.exam.className}`}
              {marksDiffer(row) ? (
                <Tag color="amber" weight="medium">
                  Marks differ
                </Tag>
              ) : null}
            </span>
          ),
      },
      {
        id: "drawn",
        label: "Drawn",
        icon: <IconUser />,
        width: 200,
        tone: "secondary",
        render: (row) => `${relativeTime(row.createdAt)} by ${row.createdByName}`,
      },
    ],
    [terms],
  );
}
