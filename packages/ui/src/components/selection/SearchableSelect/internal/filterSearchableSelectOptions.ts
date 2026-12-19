import { type SearchableSelectOption } from "../types/SearchableSelectOption";

/** Keeps the options whose label or search words contain every word of the query. */
export const filterSearchableSelectOptions = (
  options: readonly SearchableSelectOption[],
  query: string,
): readonly SearchableSelectOption[] => {
  const words = query.toLowerCase().split(/\s+/).filter(Boolean);
  if (words.length === 0) {
    return options;
  }

  return options.filter((option) => {
    const haystack = `${option.label} ${option.search ?? ""}`.toLowerCase();
    return words.every((word) => haystack.includes(word));
  });
};
