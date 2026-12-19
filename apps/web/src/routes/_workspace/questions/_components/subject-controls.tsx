import { useState } from "react";

import { IconBook, ViewBarPicker } from "@repo/ui";

import { OptionSelect } from "@/routes/_components/forms/fields/option-select";
import { FilterChip } from "@/routes/_components/lists/controls/view-filters";
import { lower } from "@/lib/institution/terms";
import { usePhrase, useTerms } from "@/lib/institution/terms-context";
import type { SubjectChoice } from "../_lib/types";

/** The subject a form opens on: the one asked for if it exists, the only one there is, or none. */
export function useChosenSubject(subjects: readonly SubjectChoice[], initialId?: string) {
  return useState<string | null>(
    initialId && subjects.some((one) => one.id === initialId)
      ? initialId
      : subjects.length === 1
        ? (subjects[0]?.id ?? null)
        : null,
  );
}

/** Where a new question or blueprint belongs. */
export function SubjectSelect({
  subjects,
  value,
  onChange,
}: {
  subjects: readonly SubjectChoice[];
  value: string | null;
  onChange: (next: string | null) => void;
}) {
  const say = usePhrase();
  return (
    <OptionSelect
      label={say("{Subject}")}
      value={value}
      placeholder={say("Choose {a subject}")}
      options={subjects.map((one) => ({ value: one.id, label: one.name }))}
      onChange={onChange}
    />
  );
}

/** Narrows a list to one subject; there is nothing to pick while there is only one. */
export function SubjectPicker({
  subjects,
  value,
  onChange,
}: {
  subjects: readonly SubjectChoice[];
  value: string;
  onChange: (next: string) => void;
}) {
  const terms = useTerms();
  if (subjects.length < 2) return null;
  return (
    <ViewBarPicker
      label={terms.subject.one}
      title={terms.subject.one}
      icon={<IconBook size="var(--t-icon-size-md)" />}
      options={[
        { id: "", label: `All ${lower(terms.subject.many)}` },
        ...subjects.map((one) => ({ id: one.id, label: one.name })),
      ]}
      value={value}
      active={value !== ""}
      onValueChange={(next) => onChange(String(next))}
    />
  );
}

/** The chip that says a list is narrowed to one subject, with a way to take it off. */
export function SubjectChip({
  subjects,
  value,
  onClear,
}: {
  subjects: readonly SubjectChoice[];
  value: string;
  onClear: () => void;
}) {
  const terms = useTerms();
  return (
    <FilterChip
      name={terms.subject.one}
      label={subjects.find((one) => one.id === value)?.name ?? ""}
      onClear={onClear}
    />
  );
}
