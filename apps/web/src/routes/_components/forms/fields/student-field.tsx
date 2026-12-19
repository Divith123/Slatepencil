import { useState } from "react";
import { Field, Input } from "@repo/ui";

import { OptionSelect } from "@/routes/_components/forms/fields/option-select";
import { lower } from "@/lib/institution/terms";
import { usePhrase, useTerms } from "@/lib/institution/terms-context";
import { fetchStudents, type StudentSummary } from "@/lib/directory/students";
import { fullName } from "@/routes/_components/data-grid/columns/person-name";
import { useLookup } from "@/lib/lists/lookup";

const NONE: StudentSummary[] = [];

const findStudents = (q: string, signal: AbortSignal) =>
  fetchStudents({ q, classId: "", status: "", sort: "" }, 0, signal).then((page) =>
    page.items.slice(0, 50),
  );

const nameOf = (one: StudentSummary) => [fullName(one), one.className].filter(Boolean).join(", ");

/**
 * Finds a student by name or number and chooses one: a search box, and the matches as a choice
 * under it. The student chosen stays a choice while a new search shows other names. With
 * `optional`, the choice can also be "not about one".
 */
export function StudentField({
  id,
  value,
  optional = false,
  onChange,
}: {
  id: string;
  value: StudentSummary | null;
  optional?: boolean;
  onChange: (student: StudentSummary | null) => void;
}) {
  const terms = useTerms();
  const say = usePhrase();
  const person = terms.person;
  const [search, setSearch] = useState("");
  const students = useLookup(search, findStudents, NONE);

  const shown =
    value && !students.some((one) => one.id === value.id) ? [value, ...students] : students;

  return (
    <>
      <Field.Root>
        <Field.Label htmlFor={id}>
          {optional ? `${person.one} (if it is about one)` : person.one}
        </Field.Label>
        <Input
          id={id}
          placeholder={`Find by name or ${lower(terms.idNumber)}`}
          value={search}
          onValueChange={setSearch}
          maxLength={80}
        />
      </Field.Root>
      <OptionSelect
        label={`Choose the ${lower(person.one)}`}
        value={value?.id ?? null}
        placeholder={say("Choose {a person}")}
        noneLabel={optional ? `Not about one ${lower(person.one)}` : undefined}
        options={shown.map((one) => ({ value: one.id, label: nameOf(one) }))}
        onChange={(next) => onChange(shown.find((one) => one.id === next) ?? null)}
      />
    </>
  );
}
