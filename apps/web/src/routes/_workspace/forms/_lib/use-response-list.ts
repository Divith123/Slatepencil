import type { FormQuestion } from "@/lib/domain/forms";

import { usePagedList } from "@/lib/lists/paged-list";
import { fetchResponses } from "./forms-api";
import type { ResponseFilters } from "./types";

const NONE: FormQuestion[] = [];

/** The responses to a form, newest first, a page at a time, asked for as soon as the tab opens. */
export function useResponseList(formId: string) {
  const list = usePagedList({
    initial: { items: [], total: 0, meta: NONE },
    defaultFilters: { formId } satisfies ResponseFilters,
    fetchPage: fetchResponses,
    failure: "The responses could not be loaded.",
    loadOnMount: true,
  });
  return { ...list, responses: list.items, questions: list.meta ?? NONE };
}
