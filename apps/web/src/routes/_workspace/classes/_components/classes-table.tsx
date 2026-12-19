import { useCallback, useMemo } from "react";

import {
  IconLayers,
  IconMortarboard,
  IconTag,
  IconUsers,
  OverflowingTextWithTooltip,
  Tag,
} from "@repo/ui";

import { DataGrid } from "@/routes/_components/data-grid/data-grid";
import { namedColumn } from "@/routes/_components/data-grid/columns/student-columns";
import type { GridColumn } from "@/routes/_components/data-grid/grid-types";
import { lower } from "@/lib/institution/terms";
import type { RowSelection } from "@/lib/lists/record-list";
import { useTerms } from "@/lib/institution/terms-context";
import { findStage, type Stage } from "../_lib/stages";
import type { SchoolClass } from "@/lib/directory/classes";

const MAX_SECTION_TAGS = 8;

export interface ClassGroup {
  key: string;
  stage: Stage | null;
  items: SchoolClass[];
}

function teacherNames(item: SchoolClass): string {
  const names = new Set<string>();
  for (const section of item.sections) {
    if (section.classTeacher) names.add(section.classTeacher.name);
  }
  return [...names].join(", ");
}

export function ClassesTable({
  showStage,
  groups,
  grouped,
  selection,
  openId,
  collapsed,
  onOpen,
  onAdd,
  onCollapsedChange,
}: {
  /** Whether classes have a stage of schooling to show. */
  showStage: boolean;
  groups: ClassGroup[];
  grouped: boolean;
  selection: RowSelection;
  openId: string | null;
  collapsed: ReadonlySet<string>;
  onOpen: (id: string) => void;
  onAdd?: () => void;
  onCollapsedChange: (key: string, collapsed: boolean) => void;
}) {
  const terms = useTerms();
  const rows = useMemo(() => groups.flatMap((group) => group.items), [groups]);
  const groupByClass = useMemo(
    () => new Map(groups.flatMap((group) => group.items.map((item) => [item.id, group] as const))),
    [groups],
  );

  const columns = useMemo<GridColumn<SchoolClass>[]>(
    () => [
      namedColumn<SchoolClass>(300),
      ...(showStage
        ? [
            {
              id: "stage",
              label: "Stage",
              icon: <IconTag />,
              width: 160,
              render: (item: SchoolClass) => {
                const stage = findStage(item.stage, terms);
                return stage ? (
                  <Tag color={stage.color} weight="medium" overflow="keep">
                    {stage.label}
                  </Tag>
                ) : null;
              },
            },
          ]
        : []),
      {
        id: "sections",
        label: terms.section.many,
        icon: <IconLayers />,
        width: 280,
        render: (item) => {
          const shown = item.sections.slice(0, MAX_SECTION_TAGS);
          return (
            <span className={"slatepencil-d_flex slatepencil-ai_center slatepencil-gap_1"}>
              {shown.map((section) => (
                <Tag key={section.id} color="gray" weight="medium" overflow="keep">
                  {section.name}
                </Tag>
              ))}
              {item.sections.length > shown.length ? (
                <Tag color="gray" variant="ghost" overflow="keep">
                  {`+${item.sections.length - shown.length}`}
                </Tag>
              ) : null}
            </span>
          );
        },
      },
      {
        id: "people",
        label: terms.person.many,
        icon: <IconMortarboard />,
        width: 120,
        tone: "secondary",
        render: (item) => (item.studentCount > 0 ? item.studentCount : ""),
      },
      {
        id: "leads",
        label: `${terms.lead.one}s`,
        icon: <IconUsers />,
        width: 220,
        tone: "secondary",
        render: (item) => <OverflowingTextWithTooltip text={teacherNames(item)} />,
      },
    ],
    [showStage, terms],
  );

  const groupOf = useCallback(
    (item: SchoolClass) => {
      const group = groupByClass.get(item.id);
      return {
        key: group?.key ?? "none",
        label: group?.stage ? (
          <Tag color={group.stage.color} weight="medium">
            {group.stage.label}
          </Tag>
        ) : (
          <Tag color="gray" weight="medium">
            No stage
          </Tag>
        ),
      };
    },
    [groupByClass],
  );

  return (
    <DataGrid
      label={terms.group.many}
      storageKey="classes"
      columns={columns}
      rows={rows}
      rowName={(item) => item.name}
      selection={selection}
      selectLabel={`Select all ${lower(terms.group.many)}`}
      openId={openId}
      onOpen={onOpen}
      total={rows.length}
      noun={lower(terms.group.many)}
      groupOf={grouped ? groupOf : undefined}
      collapsed={collapsed}
      onCollapsedChange={onCollapsedChange}
      onAdd={onAdd}
    />
  );
}
