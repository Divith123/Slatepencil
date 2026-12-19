import { useMemo } from "react";

import type { BlueprintDto } from "@/lib/domain/questions";
import {
  IconFile,
  IconLayers,
  IconListCheck,
  IconPercent,
  OverflowingTextWithTooltip,
  Tag,
} from "@repo/ui";

import type { GridColumn } from "@/routes/_components/data-grid/grid-types";
import { useTerms } from "@/lib/institution/terms-context";
import { BLUEPRINT_STATUS } from "../../_lib/format";
import { plural } from "@/lib/format/plural";
import { changedColumn, subjectColumn } from "../grid-columns";

/** Whether a blueprint is in use or being written but its rules cannot all be met by the bank. */
export const cannotBeDrawn = (blueprint: BlueprintDto): boolean =>
  blueprint.status !== "retired" && blueprint.rules.length > 0 && !blueprint.drawable;

export function useBlueprintColumns(): GridColumn<BlueprintDto>[] {
  const terms = useTerms();
  return useMemo(
    () => [
      {
        id: "name",
        label: "Blueprint",
        icon: <IconLayers />,
        width: 280,
        primary: true,
        render: (row) => <OverflowingTextWithTooltip text={row.name} />,
      },
      subjectColumn(terms.subject.one),
      {
        id: "rules",
        label: "Rules",
        icon: <IconListCheck />,
        width: 220,
        tone: "secondary",
        render: (row) =>
          row.rules.length === 0
            ? "No rules yet"
            : `${plural(row.rules.length, "rule")}, ${plural(row.questions, "question")}`,
      },
      {
        id: "state",
        label: "State",
        icon: <IconPercent />,
        width: 240,
        render: (row) => {
          const status = BLUEPRINT_STATUS[row.status];
          return (
            <span className={"slatepencil-d_inline-flex slatepencil-ai_center slatepencil-gap_2"}>
              <Tag color={status.color} weight="medium">
                {status.label}
              </Tag>
              {cannotBeDrawn(row) ? (
                <Tag color="amber" weight="medium">
                  Short of questions
                </Tag>
              ) : null}
            </span>
          );
        },
      },
      {
        id: "papers",
        label: "Papers drawn",
        icon: <IconFile />,
        width: 130,
        tone: "secondary",
        render: (row) => (row.draws === 0 ? "None yet" : String(row.draws)),
      },
      changedColumn(),
    ],
    [terms],
  );
}
