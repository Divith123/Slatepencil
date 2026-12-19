import { useMemo } from "react";

import type { QuestionDto } from "@/lib/domain/questions";
import {
  IconFile,
  IconNumber9,
  IconPercent,
  IconQuestion,
  IconTag,
  IconTarget,
  OverflowingTextWithTooltip,
  Tag,
  Text,
} from "@repo/ui";

import type { GridColumn } from "@/routes/_components/data-grid/grid-types";
import { useTerms } from "@/lib/institution/terms-context";
import { DIFFICULTY_COLORS, DIFFICULTY_LABELS, VERSION_STATUS, oneLine } from "../../_lib/format";
import { plural } from "@/lib/format/plural";
import { changedColumn, subjectColumn } from "../grid-columns";

/** Where a question stands: retired, or the state of its newest version and which one is in force. */
function State({ row }: { row: QuestionDto }) {
  if (row.status === "retired") {
    return (
      <Tag color="gray" weight="medium">
        Retired
      </Tag>
    );
  }
  const state = VERSION_STATUS[row.latest.status];
  const inForce = row.approvedVersion !== null && row.latest.status !== "approved";
  return (
    <span className={"slatepencil-d_inline-flex slatepencil-ai_center slatepencil-gap_2"}>
      <Tag color={state.color} weight="medium">
        {state.label}
      </Tag>
      {inForce ? <Text color="tertiary">{`Version ${row.approvedVersion} in use`}</Text> : null}
    </span>
  );
}

export function useQuestionColumns(): GridColumn<QuestionDto>[] {
  const terms = useTerms();
  return useMemo(
    () => [
      {
        id: "question",
        label: "Question",
        icon: <IconQuestion />,
        width: 380,
        primary: true,
        render: (row) => (
          <OverflowingTextWithTooltip text={oneLine(row.latest.stem) || "Not written yet"} />
        ),
      },
      subjectColumn(terms.subject.one),
      {
        id: "level",
        label: "Level",
        icon: <IconTarget />,
        width: 110,
        render: (row) => (
          <Tag color={DIFFICULTY_COLORS[row.difficulty]} weight="medium">
            {DIFFICULTY_LABELS[row.difficulty]}
          </Tag>
        ),
      },
      {
        id: "state",
        label: "State",
        icon: <IconPercent />,
        width: 240,
        render: (row) => <State row={row} />,
      },
      {
        id: "marks",
        label: "Marks",
        icon: <IconNumber9 />,
        width: 90,
        tone: "secondary",
        render: (row) => String(row.marks),
      },
      {
        id: "tags",
        label: "Tags",
        icon: <IconTag />,
        width: 200,
        tone: "secondary",
        render: (row) => <OverflowingTextWithTooltip text={row.tags.join(", ")} />,
      },
      {
        id: "used",
        label: "Used in",
        icon: <IconFile />,
        width: 120,
        tone: "secondary",
        render: (row) => (row.uses === 0 ? "No paper yet" : plural(row.uses, "paper")),
      },
      changedColumn(),
    ],
    [terms],
  );
}
