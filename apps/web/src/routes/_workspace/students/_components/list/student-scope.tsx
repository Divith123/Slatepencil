import { IconFilter, ViewBarPicker } from "@repo/ui";

import { FilterChip } from "@/routes/_components/lists/controls/view-filters";
import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";

/** Chooses between the students who are here now and those who have graduated or left. */
export function StudentScopeButton({
  value,
  onChange,
}: {
  value: string;
  onChange: (next: string) => void;
}) {
  const terms = useTerms();

  return (
    <ViewBarPicker
      label="Show"
      title="Show"
      icon={<IconFilter size="var(--t-icon-size-md)" />}
      options={[
        { id: "", label: `Current ${lower(terms.person.many)}` },
        { id: "former", label: `Former ${lower(terms.person.many)}` },
      ]}
      value={value}
      active={value !== ""}
      onValueChange={onChange}
    />
  );
}

/** Says the list is of former students, and takes the choice off. */
export function StudentScopeChip({ onClear }: { onClear: () => void }) {
  const terms = useTerms();

  return <FilterChip name="Show" label={`Former ${lower(terms.person.many)}`} onClear={onClear} />;
}
