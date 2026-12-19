import type { ReactNode } from "react";
import { IconCalendar, IconFilter, SearchInput, Tag, ViewBarPicker } from "@repo/ui";

import { lower } from "@/lib/institution/terms";
import { ViewName } from "../../records/layout/record-list-layout";
import { PERIODS, type PeriodId } from "@/lib/time/periods";
import { useTerms } from "@/lib/institution/terms-context";
import type { SchoolClass } from "@/lib/directory/classes";

/** The search box at the end of a view bar. */
export function RecordSearch({
  label,
  value,
  onChange,
}: {
  /** Names the field: "Search students". */
  label: string;
  value: string;
  onChange: (next: string) => void;
}) {
  return (
    <div className={"slatepencil-w_144px mdDown:slatepencil-w_112px"}>
      <SearchInput
        aria-label={label}
        placeholder="Search…"
        size="sm"
        value={value}
        onValueChange={onChange}
      />
    </div>
  );
}

/** Narrows a list to one class (or programme, or batch), to the records with none, or to all. */
export function ClassFilterButton({
  classes,
  value,
  allLabel,
  noneLabel,
  onChange,
}: {
  classes: SchoolClass[];
  value: string;
  /** The entry that clears the filter; "All classes" unless the list says otherwise, such as "All students". */
  allLabel?: string;
  /** The entry for records with no class. */
  noneLabel?: string;
  onChange: (next: string) => void;
}) {
  const terms = useTerms();
  return (
    <ViewBarPicker
      label="Filter"
      title={terms.group.one}
      icon={<IconFilter size="var(--t-icon-size-md)" />}
      options={[
        { id: "", label: allLabel ?? `All ${lower(terms.group.many)}` },
        { id: "none", label: noneLabel ?? `No ${lower(terms.group.one)}` },
        ...classes.map((item) => ({ id: item.id, label: item.name })),
      ]}
      value={value}
      active={value !== ""}
      onValueChange={onChange}
    />
  );
}

/** Narrows a list to a stretch of time counted back from today. `allTime` adds the unbounded choice. */
export function PeriodButton({
  value,
  allTime = false,
  onChange,
}: {
  value: PeriodId;
  allTime?: boolean;
  onChange: (next: PeriodId) => void;
}) {
  return (
    <ViewBarPicker
      label="Date"
      title="Date"
      icon={<IconCalendar size="var(--t-icon-size-md)" />}
      options={allTime ? PERIODS : PERIODS.filter((period) => period.id !== "")}
      value={value}
      active={allTime ? value !== "" : value !== "month"}
      onValueChange={(next) => onChange(next as PeriodId)}
    />
  );
}

/** The chip that says a filter is on, with a way to take it off. */
export function FilterChip({
  name,
  label,
  onClear,
}: {
  name: string;
  label: string;
  onClear: () => void;
}) {
  return (
    <Tag color="pink" weight="medium" variant="soft" nativeButton onClick={onClear}>
      {`${name}: ${label} ×`}
    </Tag>
  );
}

/** The name of a list of people and how many it holds, for the start of its view bar. */
export function PeopleName({ total }: { total: number }) {
  const terms = useTerms();
  return (
    <ViewName name={`All ${lower(terms.person.many)}`} count={total.toLocaleString("en-US")} />
  );
}

/** The search box of a list of people. */
export function PeopleSearch({
  value,
  onChange,
}: {
  value: string;
  onChange: (next: string) => void;
}) {
  const terms = useTerms();
  return (
    <RecordSearch label={`Search ${lower(terms.person.many)}`} value={value} onChange={onChange} />
  );
}

/** The chip that says a list is narrowed to one class (or programme, or batch). */
export function ClassChip({ label, onClear }: { label: string; onClear: () => void }) {
  const terms = useTerms();
  return <FilterChip name={terms.group.one} label={label} onClear={onClear} />;
}

interface ChoiceOption {
  id: string;
  label: string;
}

/** A view-bar picker that narrows a list to one choice; the first option, with an empty id, clears it. */
export function ChoiceFilter({
  name,
  icon,
  options,
  value,
  onChange,
}: {
  name: string;
  icon: ReactNode;
  options: readonly ChoiceOption[];
  value: string;
  onChange: (next: string) => void;
}) {
  return (
    <ViewBarPicker
      label={name}
      title={name}
      icon={icon}
      options={options}
      value={value}
      active={value !== ""}
      onValueChange={(next) => onChange(String(next))}
    />
  );
}

/** The chip that says a choice is in force and takes it off. Nothing shows while nothing is chosen. */
export function ChoiceChip({
  name,
  options,
  value,
  onClear,
}: {
  name: string;
  options: readonly ChoiceOption[];
  value: string;
  onClear: () => void;
}) {
  if (value === "") return null;
  return (
    <FilterChip
      name={name}
      label={options.find((one) => one.id === value)?.label ?? value}
      onClear={onClear}
    />
  );
}
