import {
  IconFilter,
  IconLayers,
  IconSettings,
  IconSort,
  Tag,
  ViewBarMenu,
  ViewBarPicker,
} from "@repo/ui";

import { findStage, stageChoices } from "../_lib/stages";
import { useTerms } from "@/lib/institution/terms-context";
import { lower } from "@/lib/institution/terms";
import { importMenuItems } from "@/routes/_components/import/import-options-button";

export type SortMode = "order" | "name-asc" | "name-desc";

const SORT_OPTIONS: { id: SortMode; label: string }[] = [
  { id: "order", label: "Order added" },
  { id: "name-asc", label: "Name, A to Z" },
  { id: "name-desc", label: "Name, Z to A" },
];

export function FilterButton({
  stages,
  onChange,
}: {
  stages: string[];
  onChange: (next: string[]) => void;
}) {
  const terms = useTerms();
  return (
    <ViewBarPicker
      multiple
      label="Filter"
      title="Stage"
      icon={<IconFilter size="var(--t-icon-size-md)" />}
      options={stageChoices(terms).map((stage) => ({ id: stage.id, label: stage.label }))}
      value={stages}
      active={stages.length > 0}
      onValueChange={onChange}
    />
  );
}

export function SortButton({
  value,
  onChange,
}: {
  value: SortMode;
  onChange: (next: SortMode) => void;
}) {
  return (
    <ViewBarPicker
      label="Sort"
      title="Sort"
      icon={<IconSort size="var(--t-icon-size-md)" />}
      options={SORT_OPTIONS}
      value={value}
      active={value !== "order"}
      onValueChange={(next) => onChange(next as SortMode)}
    />
  );
}

export function OptionsButton({
  grouped,
  onGroupedChange,
  onSetup,
  onImport,
  onTemplate,
}: {
  /** Whether classes are grouped by stage; `null` where stages mean nothing and there is no grouping. */
  grouped: boolean | null;
  onGroupedChange: (next: boolean) => void;
  onSetup?: () => void;
  onImport?: () => void;
  onTemplate: (format: "xlsx" | "csv") => void;
}) {
  const terms = useTerms();
  return (
    <ViewBarMenu
      label="Options"
      icon={<IconSettings size="var(--t-icon-size-md)" />}
      items={[
        ...(grouped === null
          ? []
          : [
              {
                id: "group",
                label: grouped ? "Ungroup" : "Group by stage",
                icon: <IconLayers size="var(--t-icon-size-md)" />,
                onSelect: () => onGroupedChange(!grouped),
              },
            ]),
        ...(onSetup
          ? [
              {
                id: "setup",
                label: `Set up ${lower(terms.group.many)}…`,
                icon: <IconSettings size="var(--t-icon-size-md)" />,
                onSelect: onSetup,
              },
            ]
          : []),
        ...importMenuItems({ many: lower(terms.group.many), onImport, onTemplate }),
      ]}
    />
  );
}

/** The chip that says a filter is on, with a way to take it off. */
export function FilterChip({ stages, onClear }: { stages: string[]; onClear: () => void }) {
  const terms = useTerms();
  return (
    <Tag color="pink" weight="medium" variant="soft" nativeButton onClick={onClear}>
      {`Stage: ${stages.map((id) => findStage(id, terms)?.label ?? id).join(", ")} ×`}
    </Tag>
  );
}
