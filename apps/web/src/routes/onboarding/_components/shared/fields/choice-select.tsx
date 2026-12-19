import { useEffect, useState } from "react";

import type { Choice } from "../../../_lib/institution/options";
import { choiceLabel } from "../../../_lib/institution/options";
import type { ErrorMap } from "../../../_lib/institution/validation";
import { AuthField } from "../../../../_auth/_components/fields/auth-field";
import { SearchableSelect } from "@repo/ui";

interface ChoiceSelectProps {
  id: string;
  label: string;
  value: string;
  onChange: (value: string) => void;
  placeholder: string;
  errors: ErrorMap;
  required?: boolean;
  /** Static list. Use this or `loadOptions`, not both. */
  options?: Choice[];
  /** Async source, for lists served by a package or an API route. */
  loadOptions?: (query: string) => Promise<Choice[]>;
  /** Label for the current value when it is not in the loaded list. */
  selectedLabel?: string;
}

/** A field with a dropdown for a long list: a button that opens a searchable list. */
export function ChoiceSelect({
  id,
  label,
  value,
  onChange,
  placeholder,
  errors,
  required,
  options,
  loadOptions,
  selectedLabel,
}: ChoiceSelectProps) {
  const [query, setQuery] = useState("");
  const [loaded, setLoaded] = useState<Choice[]>(options ?? []);

  useEffect(() => {
    if (!loadOptions) return;
    let cancelled = false;
    loadOptions(query)
      .then((list) => {
        if (!cancelled) setLoaded(list);
      })
      .catch(() => {
        if (!cancelled) setLoaded([]);
      });
    return () => {
      cancelled = true;
    };
  }, [loadOptions, query]);

  const source = loadOptions ? loaded : (options ?? []);
  const error = errors[id];

  return (
    <AuthField id={id} label={label} error={error} required={required}>
      <SearchableSelect
        id={id}
        placeholder={placeholder}
        options={source}
        value={value}
        selectedLabel={selectedLabel ?? choiceLabel(source, value) ?? undefined}
        onValueChange={onChange}
        onSearchChange={loadOptions ? setQuery : undefined}
        aria-invalid={error ? true : undefined}
        aria-describedby={error ? `${id}-error` : undefined}
      />
    </AuthField>
  );
}
