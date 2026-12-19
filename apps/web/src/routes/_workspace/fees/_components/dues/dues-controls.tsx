import { IconFilter, IconSort, ViewBarPicker } from "@repo/ui";

import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import type { DueSort, DueStatus } from "../../_lib/types";

const STATUS_WORDS: Record<Exclude<DueStatus, "">, string> = {
  due: "Owing",
  overdue: "Overdue",
  paid: "Paid up",
};

/** How each status of the dues list reads; `""` is everyone, in the institution's own word for them. */
export function statusLabels(people: string): Record<DueStatus, string> {
  return { "": `All ${lower(people)}`, ...STATUS_WORDS };
}

const SORT_OPTIONS: { id: DueSort; label: string }[] = [
  { id: "balance", label: "Largest balance" },
  { id: "due", label: "Next due date" },
  { id: "name", label: "Name, A to Z" },
];

export function StatusFilterButton({
  value,
  onChange,
}: {
  value: DueStatus;
  onChange: (next: DueStatus) => void;
}) {
  const terms = useTerms();
  const labels = statusLabels(terms.person.many);
  return (
    <ViewBarPicker
      label="Status"
      title="Status"
      icon={<IconFilter size="var(--t-icon-size-md)" />}
      options={(Object.keys(labels) as DueStatus[]).map((id) => ({ id, label: labels[id] }))}
      value={value}
      active={value !== ""}
      onValueChange={(next) => onChange(next as DueStatus)}
    />
  );
}

export function DueSortButton({
  value,
  onChange,
}: {
  value: DueSort;
  onChange: (next: DueSort) => void;
}) {
  return (
    <ViewBarPicker
      label="Sort"
      title="Sort"
      icon={<IconSort size="var(--t-icon-size-md)" />}
      options={SORT_OPTIONS}
      value={value}
      active={value !== "balance"}
      onValueChange={(next) => onChange(next as DueSort)}
    />
  );
}
