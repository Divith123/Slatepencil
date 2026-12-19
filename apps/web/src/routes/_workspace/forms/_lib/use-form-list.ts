import type { FormListDto } from "@/lib/domain/forms";

import { usePagedList } from "@/lib/lists/paged-list";
import { fetchForms } from "./forms-api";
import type { FormFilters } from "./types";

const NO_FILTERS = { status: "", kind: "" } satisfies FormFilters;

/** The forms on screen, searched and narrowed, a page at a time. */
export function useFormList(initial: FormListDto) {
  const list = usePagedList({
    initial: { items: initial.forms, total: initial.total, meta: initial.counts },
    defaultFilters: NO_FILTERS,
    fetchPage: fetchForms,
    failure: "The forms could not be loaded.",
  });
  return { ...list, forms: list.items, counts: list.meta ?? initial.counts };
}
