import { IconFilter, IconSort, ViewBarPicker } from "@repo/ui";

import type { ReportSort } from "../../_lib/types";

/** The attendance rates a report can be cut at: the empty entry is everyone. */
const LEVELS = [
  { id: "", label: "Any attendance" },
  { id: "90", label: "Below 90%" },
  { id: "75", label: "Below 75%" },
  { id: "50", label: "Below 50%" },
] as const;

export const LEVEL_LABELS: Record<string, string> = Object.fromEntries(
  LEVELS.map((level) => [level.id, level.label]),
);

const SORTS: { id: ReportSort; label: string }[] = [
  { id: "attendance", label: "Lowest attendance" },
  { id: "absences", label: "Most days away" },
  { id: "name", label: "Name, A to Z" },
];

export function LevelButton({
  value,
  onChange,
}: {
  value: string;
  onChange: (next: string) => void;
}) {
  return (
    <ViewBarPicker
      label="Attendance"
      title="Attendance"
      icon={<IconFilter size="var(--t-icon-size-md)" />}
      options={LEVELS}
      value={value}
      active={value !== ""}
      onValueChange={onChange}
    />
  );
}

export function ReportSortButton({
  value,
  onChange,
}: {
  value: ReportSort;
  onChange: (next: ReportSort) => void;
}) {
  return (
    <ViewBarPicker
      label="Sort"
      title="Sort"
      icon={<IconSort size="var(--t-icon-size-md)" />}
      options={SORTS}
      value={value}
      active={value !== "attendance"}
      onValueChange={(next) => onChange(next as ReportSort)}
    />
  );
}
